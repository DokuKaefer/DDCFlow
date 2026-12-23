// Copyright DokuKaefer
// SPDX-License-Identifier: GPL-3.0-only
//! Small, click-through Windows overlays. Only the UI thread owns windows and GDI resources.
use serde::Deserialize;
use std::{
    cell::RefCell,
    collections::HashMap,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
};

#[derive(Deserialize)]
pub struct Overlay {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub title: String,
    pub label: String,
    pub value: u8,
    pub dark: bool,
    pub position: u8,
    pub duration: u32,
}

thread_local! {
    static VISIBLE: RefCell<HashMap<isize,Overlay>> = RefCell::new(HashMap::new());
}

fn offset(total: i32, size: i32, anchor: u8) -> i32 {
    let space = (total - size).max(0);
    let margin = (size / 6).clamp(20, 48).min(space / 2);
    match anchor {
        0 => margin,
        1 => space / 2,
        _ => space - margin,
    }
}

fn paint(hwnd: HWND, item: &Overlay) {
    // SAFETY: called only during WM_PAINT for a live overlay. Restore objects before deleting them.
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(hwnd, &mut ps);
        let mut rect = RECT::default();
        GetClientRect(hwnd, &mut rect);
        let s = |v: i32| v * rect.right / 316;
        // Win32 COLORREF stores blue in the high byte.
        let (bg, ink, muted, track, key) = if item.dark {
            (0x2b2420, 0xfbf5f1, 0xc8b7ab, 0x51453d, 0xc6d766)
        } else {
            (0xffffff, 0x332519, 0x746152, 0xe9e2dc, 0x686d02)
        };
        let brush = GetStockObject(DC_BRUSH);
        let old = SelectObject(dc, brush);
        let pen = SelectObject(dc, GetStockObject(NULL_PEN));
        SetDCBrushColor(dc, bg);
        FillRect(dc, &rect, brush);
        SetBkMode(dc, TRANSPARENT as i32);
        let text = |value: &str, bounds: [i32; 4], size, weight, color, align| {
            let text = value.encode_utf16().take(512).collect::<Vec<_>>();
            let [left, top, right, bottom] = bounds.map(s);
            let mut r = RECT {
                left,
                top,
                right,
                bottom,
            };
            let font = CreateFontW(
                -s(size),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET.into(),
                0,
                0,
                CLEARTYPE_QUALITY.into(),
                0,
                windows_sys::w!("Segoe UI"),
            );
            let prior = SelectObject(dc, font);
            SetTextColor(dc, color);
            DrawTextW(
                dc,
                text.as_ptr(),
                text.len() as i32,
                &mut r,
                DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX | align,
            );
            SelectObject(dc, prior);
            DeleteObject(font);
        };
        text(&item.title, [20, 10, 224, 40], 16, 600, ink, DT_LEFT);
        text(
            &format!("{} %", item.value),
            [225, 10, 296, 40],
            17,
            600,
            key,
            DT_RIGHT,
        );
        text(&item.label, [20, 56, 296, 84], 13, 400, muted, DT_LEFT);
        SetDCBrushColor(dc, track);
        RoundRect(dc, s(20), s(45), s(296), s(51), s(6), s(6));
        if item.value > 0 {
            SetDCBrushColor(dc, key);
            RoundRect(
                dc,
                s(20),
                s(45),
                s(20 + 276 * i32::from(item.value) / 100),
                s(51),
                s(6),
                s(6),
            );
        }
        SelectObject(dc, pen);
        SelectObject(dc, old);
        EndPaint(hwnd, &ps);
    }
}

unsafe extern "system" fn popup(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    // SAFETY: Windows calls this procedure on the owner thread. The timer belongs to this HWND.
    unsafe {
        match msg {
            WM_PAINT => {
                if VISIBLE
                    .with_borrow(|items| items.get(&(hwnd as isize)).map(|item| paint(hwnd, item)))
                    .is_some()
                {
                    return 0;
                }
            }
            WM_TIMER if wp == 1 => {
                KillTimer(hwnd, 1);
                DestroyWindow(hwnd);
                return 0;
            }
            WM_DESTROY => {
                VISIBLE.with_borrow_mut(|items| items.remove(&(hwnd as isize)));
                return 0;
            }
            _ => {}
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}

pub fn display(item: Overlay) {
    if !(1..=65536).contains(&item.width) || !(1..=65536).contains(&item.height) || item.value > 100
    {
        return;
    }
    let prior = VISIBLE.with_borrow(|items| {
        items
            .iter()
            .find(|(_, o)| o.x == item.x && o.y == item.y)
            .map(|(h, _)| *h)
    });
    // SAFETY: all windows use this module's class. Reuse an existing overlay on the same display.
    unsafe {
        let hwnd = if let Some(h) = prior {
            h as HWND
        } else {
            let class = windows_sys::w!("DDCFlow.WheelOSD");
            let instance = GetModuleHandleW(null());
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(popup),
                hInstance: instance,
                lpszClassName: class,
                ..Default::default()
            });
            CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE,
                class,
                null(),
                WS_POPUP,
                item.x,
                item.y,
                1,
                1,
                null_mut(),
                null_mut(),
                instance,
                null(),
            )
        };
        if hwnd.is_null() {
            return;
        }
        let dpi = GetDpiForWindow(hwnd).clamp(96, 384) as i32;
        let w = (316 * dpi / 96).min(item.width);
        let h = (94 * w / 316).min(item.height);
        let x = item
            .x
            .saturating_add(offset(item.width, w, item.position % 3));
        let y = item
            .y
            .saturating_add(offset(item.height, h, item.position / 3));
        let ms = item.duration.clamp(500, 5000);
        VISIBLE.with_borrow_mut(|items| items.insert(hwnd as isize, item));
        let corner = 24 * dpi / 96;
        let rgn = CreateRoundRectRgn(0, 0, w + 1, h + 1, corner, corner);
        if SetWindowRgn(hwnd, rgn, 0) == 0 {
            DeleteObject(rgn);
        }
        SetLayeredWindowAttributes(hwnd, 0, 248, LWA_ALPHA);
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        InvalidateRect(hwnd, null(), 0);
        UpdateWindow(hwnd);
        if SetTimer(hwnd, 1, ms, None) == 0 {
            DestroyWindow(hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_overlay_reuses_its_window_and_expires_without_activation() {
        use std::time::{Duration, Instant};
        let overlay = |value| Overlay {
            x: -30000,
            y: -30000,
            width: 1600,
            height: 1000,
            title: "Test".into(),
            label: "Demo".into(),
            value,
            dark: true,
            position: 7,
            duration: 500,
        };
        display(overlay(30));
        let key = VISIBLE.with_borrow(|items| *items.keys().next().unwrap());
        display(overlay(35));
        VISIBLE.with_borrow(|items| {
            assert_eq!(items.len(), 1);
            assert_eq!(items[&key].value, 35);
        });
        // SAFETY: this test owns the off-screen popup and pumps only its thread's queue.
        unsafe {
            let hwnd = key as HWND;
            assert_ne!(GetForegroundWindow(), hwnd);
            let style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            let expected = WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_LAYERED;
            assert_eq!(style & expected, expected);
            let mut rect = RECT::default();
            assert_ne!(GetWindowRect(hwnd, &mut rect), 0);
            assert!(rect.right - rect.left >= 316 && rect.bottom - rect.top >= 94);
            let mut msg = MSG::default();
            let start = Instant::now();
            while IsWindow(hwnd) != 0 && start.elapsed() < Duration::from_secs(3) {
                if PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                } else {
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
            assert_eq!(IsWindow(hwnd), 0);
        }
        assert!(VISIBLE.with_borrow(HashMap::is_empty));
    }

    #[test]
    fn edges_stay_inside_the_target_display() {
        assert_eq!(offset(1920, 316, 1), 802);
        assert!(offset(1080, 94, 0) > 0);
        assert!(offset(1080, 94, 2) + 94 < 1080);
        assert_eq!(offset(320, 316, 2), 2);
        assert_eq!(-1920 + offset(1920, 316, 1), -1118);
    }
}
