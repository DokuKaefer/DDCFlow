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
fn value_icon((n, color): (u8, u32)) -> HICON {
    let digits = [
        [7, 5, 5, 5, 7],
        [2, 6, 2, 2, 7],
        [7, 1, 7, 4, 7],
        [7, 1, 7, 1, 7],
        [5, 5, 7, 1, 1],
        [7, 4, 7, 1, 7],
        [7, 4, 7, 5, 7],
        [7, 1, 2, 2, 2],
        [7, 5, 7, 5, 7],
        [7, 5, 7, 1, 7],
    ];
    let s = n.to_string();
    let d = if s.len() == 3 { 3 } else { 4 };
    let mut pixels = [0xff10131au32; 1024];
    for (i, c) in s.bytes().enumerate() {
        for (row, bits) in digits[(c - 48) as usize].iter().enumerate() {
            for col in 0..3 {
                if bits & (4 >> col) != 0 {
                    for x in 0..d {
                        for y in 0..4 {
                            let left = (32 - (4 * s.len() - 1) * d) / 2;
                            pixels[(25 - row * 4 - y) * 32 + left + i * 4 * d + col * d + x] =
                                0xff000000 | color;
                        }
                    }
                }
            }
        }
    }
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
pub fn update(a: &mut App) {
    let mut items = BTreeMap::from([(1, (a.t("title").to_string(), None))]);
    for (i, m) in a.panels.iter().enumerate() {
        if let Some(device) = a.cfg.devices.get(&m.id) {
            for (k, v) in engine::levels(m).iter().enumerate() {
                if device.symbols[k]
                    && let Some(n) = v
                {
                    items.insert(
                        4 + i * 3 + k,
                        (
                            format!("{} · {}  {n}", a.name(i), a.t(LEVELS[k])),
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
            let icon = n.map(value_icon).unwrap_or_else(|| MAIN.get());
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
    GLOBAL.set(!a.store.sandbox && a.can_write() && a.cfg.global);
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
