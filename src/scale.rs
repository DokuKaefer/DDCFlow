//! Windows delivers a new DPI and a suggested outer rectangle together.
//! Use the same scale for layout, child windows and the off-screen renderer.
use super::*;
use std::collections::BTreeMap;

thread_local! {
    static MAIN_LAYOUT: Cell<(HWND,i32)>=const{Cell::new((null_mut(),0))};
    static DPI: RefCell<BTreeMap<usize,i32>> = const {RefCell::new(BTreeMap::new())};
}

pub fn remember(hwnd: HWND, dpi: i32) {
    if !hwnd.is_null() && (48..=960).contains(&dpi) {
        DPI.with_borrow_mut(|values| values.insert(hwnd as usize, dpi));
    }
}
pub fn forget(hwnd: HWND) {
    if MAIN_LAYOUT.get().0 == hwnd {
        MAIN_LAYOUT.set((null_mut(), 0));
    }
    DPI.with_borrow_mut(|values| values.remove(&(hwnd as usize)));
}
pub fn window(hwnd: HWND) -> i32 {
    // SAFETY: queried on the owner thread. A control shares its top-level DPI.
    let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
    let (main, dpi) = MAIN_LAYOUT.get();
    if root == main && dpi > 0 {
        return dpi;
    }
    requested(root)
}
pub fn layout(hwnd: HWND, client: RECT) -> i32 {
    // At very high scaling the desktop may be smaller than the minimum
    // window. Only reduce the layout while the client cannot fit it.
    let dpi = fit(750, 540, requested(hwnd), client, 0);
    MAIN_LAYOUT.set((hwnd, dpi));
    dpi
}
pub fn requested(hwnd: HWND) -> i32 {
    DPI.with_borrow(|values| values.get(&(hwnd as usize)).copied())
        .unwrap_or_else(|| unsafe { GetDpiForWindow(hwnd).max(96) as i32 })
}
pub fn monitor(handle: HMONITOR, fallback: HWND) -> i32 {
    let (mut x, mut y) = (0u32, 0u32);
    // SAFETY: the two output arguments point to separate, writable values.
    if unsafe { GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut x, &mut y) } >= 0 && x > 0 {
        x as i32
    } else {
        window(fallback)
    }
}
pub fn work(handle: HMONITOR) -> Option<RECT> {
    info(handle).map(|mi| mi.rcWork)
}
pub fn info(handle: HMONITOR) -> Option<MONITORINFO> {
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: mi includes its size and is fully writable.
    (unsafe { GetMonitorInfoW(handle, &mut mi) } != 0).then_some(mi)
}
pub fn px(v: i32, dpi: i32) -> i32 {
    let n = i64::from(v) * i64::from(dpi);
    ((n + n.signum() * 48) / 96) as i32
}
pub fn logical(pixels: i32, dpi: i32) -> i32 {
    ((i64::from(pixels) * 96 + i64::from(pixels.signum() * (dpi / 2))) / i64::from(dpi)) as i32
}
// Round both edges, not the origin and the extent independently.
pub fn bounds((x, y, w, h): view::Rect, dpi: i32) -> view::Rect {
    let (left, top) = (px(x, dpi), px(y, dpi));
    (
        left,
        top,
        (px(x + w, dpi) - left).max(1),
        (px(y + h, dpi) - top).max(1),
    )
}
pub fn outer(client_width: i32, client_height: i32, dpi: i32) -> (i32, i32) {
    let mut r = RECT {
        right: px(client_width, dpi),
        bottom: px(client_height, dpi),
        ..Default::default()
    };
    // SAFETY: the styles match the main window, which has no native menu.
    unsafe {
        AdjustWindowRectExForDpi(
            &mut r,
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            0,
            0,
            dpi as u32,
        );
    }
    (r.right - r.left, r.bottom - r.top)
}

pub fn fit(width: i32, height: i32, dpi: i32, area: RECT, margin: i32) -> i32 {
    let available_x = (area.right - area.left - 2 * margin).max(1);
    let available_y = (area.bottom - area.top - 2 * margin).max(1);
    // Invert px() with the same half-pixel rounding at fractional scales.
    dpi.min((available_x * 96 + 47) / width)
        .min((available_y * 96 + 47) / height)
        .max(48)
}

#[test]
fn signed_rounding_and_shared_edges() {
    for dpi in [96, 120, 144, 168, 192, 216, 240, 288, 384] {
        for v in -500..500 {
            assert_eq!(px(-v, dpi), -px(v, dpi));
            let (x, y, w, h) = bounds((v, -v, 37, 43), dpi);
            assert_eq!(x + w, px(v + 37, dpi));
            assert_eq!(y + h, px(43 - v, dpi));
            assert_eq!(logical(px(v, dpi), dpi), v);
        }
        let (w, h) = outer(750, 540, dpi);
        assert!(w >= px(750, dpi) && h >= px(540, dpi));
    }
}
