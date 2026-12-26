use super::*;
use std::collections::BTreeMap;
thread_local! {
 static MAIN:Cell<HICON>=const{Cell::new(null_mut())};
 static WINDOW:Cell<HWND>=const{Cell::new(null_mut())};
 static LIST:RefCell<BTreeMap<usize,String>>=const{RefCell::new(BTreeMap::new())};
 static MOUSE:Cell<HHOOK>=const{Cell::new(null_mut())};
 static GLOBAL:Cell<bool>=const{Cell::new(false)};
 static MASK:Cell<[u8;2]>=const{Cell::new([0;2])};static MIDDLE:Cell<bool>=const{Cell::new(false)};
 static OVER:Cell<bool>=const{Cell::new(false)};
}
pub fn ready() -> bool {
    LIST.with_borrow(|v| v.contains_key(&1))
}
pub fn reset() {
    LIST.with_borrow_mut(|v| v.clear());
}
pub fn init(icon: HICON, hwnd: HWND) {
    MAIN.set(icon);
    WINDOW.set(hwnd);
}
fn notify(hwnd: HWND, id: usize, op: u32, icon: HICON, title: &str) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: id as u32,
        uFlags: NIF_MESSAGE | NIF_TIP | NIF_ICON,
        uCallbackMessage: ICON,
        hIcon: icon,
        ..Default::default()
    };
    for (out, ch) in data.szTip[..127].iter_mut().zip(title.encode_utf16()) {
        *out = ch;
    }
    unsafe { Shell_NotifyIconW(op, &data) != 0 }
}
pub fn remove(hwnd: HWND) {
    LIST.with_borrow_mut(|v| {
        for &id in v.keys() {
            notify(hwnd, id, NIM_DELETE, null_mut(), "");
        }
        v.clear();
    });
    unhook();
}
fn background(rgb: u32) -> u32 {
    let light = |shift: u32| {
        let c = ((rgb >> shift) & 255) as f32 / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    if light(16) * 0.2126 + light(8) * 0.7152 + light(0) * 0.0722 > 0.18 {
        0x070a0d
    } else {
        0xffffff
    }
}

// Rasterize once at four times the tile resolution. The extra width lets
// three-digit values use the same height as a single-digit value.
const SCALE: usize = 4;
const WIDTH: usize = 64 * SCALE;
const HEIGHT: usize = 32 * SCALE;
fn digits(n: Option<u8>) -> Vec<u8> {
    let mut mask = vec![0; WIDTH * HEIGHT];
    let label = wide(&n.map_or_else(|| "–".into(), |v| v.to_string()));
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: WIDTH as i32,
            biHeight: -(HEIGHT as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: the DIB belongs to this DC. Flush pending text before reading
    // its pixels, then restore both objects before freeing them.
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return mask;
        }
        let mut data = null_mut();
        let image = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut data, null_mut(), 0);
        if !data.is_null() && !image.is_null() {
            let prev = SelectObject(dc, image);
            let font = CreateFontW(
                -30 * SCALE as i32,
                0,
                0,
                0,
                700,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                ANTIALIASED_QUALITY as u32,
                0,
                w!("Segoe UI"),
            );
            let old = SelectObject(dc, font);
            let mut r = RECT {
                right: WIDTH as i32,
                bottom: HEIGHT as i32,
                ..Default::default()
            };
            PatBlt(dc, 0, 0, r.right, r.bottom, BLACKNESS);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, 0xffffff);
            DrawTextW(
                dc,
                label.as_ptr(),
                -1,
                &mut r,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            GdiFlush();
            let src = std::slice::from_raw_parts(data.cast::<u32>(), mask.len());
            for (dst, pixel) in mask.iter_mut().zip(src) {
                *dst = *pixel as u8;
            }
            SelectObject(dc, old);
            SelectObject(dc, prev);
            DeleteObject(font);
        }
        DeleteObject(image);
        DeleteDC(dc);
    }
    mask
}

fn tile(n: Option<u8>, color: u32) -> [u32; 1024] {
    let src = digits(n);
    let mut min = (WIDTH, HEIGHT);
    let mut max = (0, 0);
    for (i, &p) in src.iter().enumerate() {
        if p == 0 {
            continue;
        }
        min = (min.0.min(i % WIDTH), min.1.min(i / WIDTH));
        max = (max.0.max(i % WIDTH + 1), max.1.max(i / WIDTH + 1));
    }
    let bg = background(color);
    let w = max.0.saturating_sub(min.0);
    let h = max.1.saturating_sub(min.1);
    let scaled = w.min(30 * SCALE);
    let left = (HEIGHT - scaled) / 2;
    let top = (HEIGHT - h) / 2;
    let mut pixels = [0; 1024];
    for y in 0..32 {
        for x in 0..32 {
            let (mut opacity, mut ink) = (0u32, 0u32);
            for sy in y * SCALE..(y + 1) * SCALE {
                for sx in x * SCALE..(x + 1) * SCALE {
                    let dist = |v: usize| {
                        (6 * SCALE * 2)
                            .saturating_sub(2 * v.min(HEIGHT - 1 - v) + 1)
                            .pow(2)
                    };
                    if dist(sx) + dist(sy) > (12 * SCALE).pow(2) {
                        continue;
                    }
                    opacity += 255;
                    if (left..left + scaled).contains(&sx) && (top..top + h).contains(&sy) {
                        let j = min.0 + (sx - left) * w / scaled;
                        ink += u32::from(src[(min.1 + sy - top) * WIDTH + j]);
                    }
                }
            }
            let count = (SCALE * SCALE) as u32;
            let channel = |shift: u32| {
                let c = ((color >> shift) & 255) * ink + ((bg >> shift) & 255) * (opacity - ink);
                ((c + 127 * count) / (255 * count)) << shift
            };
            // CreateIcon reads the scan lines from the top. Premultiply BGRA.
            pixels[y * 32 + x] = ((opacity / count) << 24) | channel(16) | channel(8) | channel(0);
        }
    }
    pixels
}
fn value_icon(n: Option<u8>, color: u32) -> HICON {
    let pixels = tile(n, color);
    unsafe {
        CreateIcon(
            GetModuleHandleW(null()),
            32,
            32,
            1,
            32,
            [0; 128].as_ptr(),
            pixels.as_ptr().cast(),
        )
    }
}
pub fn preview(dc: HDC, b: view::Rect, dpi: i32, n: Option<u8>, color: u32) {
    let icon = value_icon(n, color);
    if icon.is_null() {
        return;
    }
    let (x, y, w, h) = scale::bounds(b, dpi);
    unsafe {
        let save = SaveDC(dc);
        SetMapMode(dc, MM_TEXT);
        DrawIconEx(dc, x, y, icon, w, h, 0, null_mut(), DI_NORMAL);
        RestoreDC(dc, save);
        DestroyIcon(icon);
    }
}
#[test]
fn tray_contrast_and_antialiasing() {
    for color in [0x101010, 0x62d9c6] {
        let bg = if color == 0x101010 {
            0xffffff
        } else {
            0x070a0d
        };
        assert_eq!(background(color), bg);
        for n in [None, Some(0), Some(56), Some(100)] {
            let p = tile(n, color);
            assert_eq!(p[0], 0);
            assert_eq!(p[15], 0xff000000 | bg);
            assert!(p.iter().any(|v| (1..255).contains(&(v >> 24))));
            assert!(p.iter().filter(|&&v| v == 0xff000000 | color).count() > 12);
            assert!(
                p.iter()
                    .any(|&v| v >> 24 == 255 && v & 0xffffff != bg && v & 0xffffff != color)
            );
        }
    }
}
pub fn update(a: &mut App) {
    let mut title = a.t("title").to_string();
    if let Some(label) = a.update_label() {
        title.push_str(" · ");
        title.push_str(&label);
    }
    let mut items = BTreeMap::from([(1, (title, None))]);
    for (i, m) in a.panels.iter().enumerate() {
        if let Some(device) = a.cfg.devices.get(&m.id) {
            for (k, v) in engine::levels(m).iter().enumerate() {
                if !m.blocked
                    && device.symbols[k]
                    && let Some(n) = v
                    && *n <= 100
                {
                    items.insert(
                        4 + i * 3 + k,
                        (
                            format!("{} · {} · {n} %", a.name(i), a.t(LEVELS[k])),
                            Some((*n, device.options[k].ink(k))),
                        ),
                    );
                }
            }
        }
    }
    LIST.with_borrow_mut(|v| {
        v.retain(|id, _| {
            if items.contains_key(id) {
                true
            } else {
                notify(a.hwnd, *id, NIM_DELETE, null_mut(), "");
                false
            }
        });
        for (id, (name, n)) in items {
            let key = format!("{name}{n:?}");
            if v.get(&id) == Some(&key) {
                continue;
            }
            let icon = n
                .map(|(v, c)| value_icon(Some(v), c))
                .unwrap_or_else(|| MAIN.get());
            if notify(
                a.hwnd,
                id,
                if v.contains_key(&id) {
                    NIM_MODIFY
                } else {
                    NIM_ADD
                },
                icon,
                &name,
            ) {
                v.insert(id, key);
            }
            if n.is_some() {
                unsafe {
                    DestroyIcon(icon);
                }
            }
        }
    });
    GLOBAL.set(!a.store.sandbox && a.can_automate() && a.cfg.global);
    let enabled = !a.store.sandbox && a.can_write();
    OVER.set(enabled && (a.cfg.tray_wheel || LIST.with_borrow(|v| v.len() > 1)));
    MASK.set(std::array::from_fn(|i| {
        if i == 0 && !a.cfg.tray_wheel {
            0
        } else {
            a.cfg.bindings[i]
                .iter()
                .fold(0u8, |mask, b| mask | (1 << b.mods))
        }
    }));
    MIDDLE.set(a.cfg.tray_wheel && a.cfg.middle);
    if !GLOBAL.get() && !OVER.get() {
        unhook()
    } else if MOUSE.get().is_null() {
        MOUSE.set(unsafe {
            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), GetModuleHandleW(null()), 0)
        });
        if MOUSE.get().is_null() {
            a.notify("wheelUnavailable", true);
        }
    }
}
fn unhook() {
    let hook = MOUSE.replace(null_mut());
    if !hook.is_null() {
        unsafe {
            UnhookWindowsHookEx(hook);
        }
    }
}
unsafe extern "system" fn mouse(code: i32, wp: usize, lp: isize) -> isize {
    unsafe {
        if code >= 0 && matches!(wp as u32, WM_MOUSEWHEEL | WM_MBUTTONDOWN | WM_MBUTTONUP) {
            let info = &*(lp as *const MSLLHOOKSTRUCT);
            let mods = usize::from(GetAsyncKeyState(VK_CONTROL as i32) < 0)
                + 2 * usize::from(GetAsyncKeyState(VK_SHIFT as i32) < 0)
                + 4 * usize::from(GetAsyncKeyState(VK_MENU as i32) < 0);
            let global = GLOBAL.get() && mods != 0 && MASK.get()[1] & (1 << mods) != 0;
            let over = if OVER.get() {
                LIST.try_with(|v| {
                    v.try_borrow().ok().and_then(|v| {
                        v.keys().copied().find(|&id| {
                            let ident = NOTIFYICONIDENTIFIER {
                                cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
                                hWnd: WINDOW.get(),
                                uID: id as u32,
                                ..Default::default()
                            };
                            let mut rect = RECT::default();
                            Shell_NotifyIconGetRect(&ident, &mut rect) == 0
                                && PtInRect(&rect, info.pt) != 0
                        })
                    })
                })
                .ok()
                .flatten()
            } else {
                None
            };
            let turn = wp as u32 == WM_MOUSEWHEEL;
            let target = match over {
                Some(v) if v >= 4 && mods == 0 => Some(v),
                Some(1) if turn && MASK.get()[0] & (1 << mods) != 0 => {
                    Some(controls::GESTURE + mods)
                }
                Some(1) if !turn && mods == 0 && MIDDLE.get() => Some(0),
                _ if global && turn => Some(controls::GESTURE + 8 + mods),
                _ => None,
            };
            if let Some(target) = target {
                if wp as u32 != WM_MBUTTONUP {
                    let delta = if turn {
                        (info.mouseData >> 16) as i16 as isize
                    } else {
                        0
                    };
                    PostMessageW(WINDOW.get(), WHEEL, target, delta);
                }
                return 1;
            }
        }
        CallNextHookEx(null_mut(), code, wp, lp)
    }
}
pub fn callback(a: &mut App, id: usize, msg: u32) -> Check<()> {
    if msg == WM_LBUTTONUP && id == 1 {
        return a.action(Act::Open);
    }
    if !matches!(msg, WM_LBUTTONUP | WM_RBUTTONUP) {
        return Ok(());
    }
    if a.dialog.is_some() || a.nav_dirty {
        return a.action(Act::Open);
    }
    popup::show(a, if id >= 4 { Some((id - 4) / 3) } else { None })
}
