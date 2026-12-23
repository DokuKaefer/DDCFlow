//! Compact controls in the notification area. They share the main worker and its write lock.
use super::*;
use view::{Colors, Node, Shape, Style::*};
thread_local! {
 static WINDOW:Cell<HWND>=const{Cell::new(null_mut())};
 static EDITING:Cell<bool>=const{Cell::new(false)};
 static PAGE:Cell<usize>=const{Cell::new(0)};
 static DEVICE:RefCell<(String,Option<u8>)>=const{RefCell::new((String::new(),None))};
 static CONFIRM:RefCell<Option<(String,Vec<commands::Update>)>>=const{RefCell::new(None)};
 static PIN:Cell<bool>=const{Cell::new(false)};
 pub static VIEW:RefCell<Scene>=RefCell::new(Scene::default());
}
pub fn visible() -> bool {
    let h = WINDOW.get();
    !h.is_null() && unsafe { IsWindowVisible(h) } != 0
}
pub fn editing() -> bool {
    visible() && (EDITING.get() || CONFIRM.with_borrow(Option::is_some))
}
pub fn is(h: HWND) -> bool {
    !h.is_null() && h == WINDOW.get()
}
pub fn menu_owner(main: HWND) -> HWND {
    let h = WINDOW.get();
    if !h.is_null() && unsafe { GetForegroundWindow() } == h {
        h
    } else {
        main
    }
}
pub fn node_at(id: usize) -> Option<Node> {
    VIEW.with_borrow(|s| s.nodes.get(id.checked_sub(1)?).cloned())
}
pub fn scene(a: &App) -> Scene {
    let t = |k: &str| a.t(k);
    let mut c = Colors::new(a.dark());
    c.bg = c.panel;
    let mut s = Scene {
        w: 430,
        h: 418,
        x: 16,
        colors: c,
        ..Default::default()
    };
    s.shapes
        .push(Shape::Panel((0, 0, 430, 418), c.panel, c.edge, 11));
    s.shapes.push(Shape::Mark((16, 15, 25, 25)));
    s.button((49, 9, 142, 36), t("brand"), "", Brand, Act::Open);
    s.shapes.push(Shape::Dot(261, 27, 0x15b981));
    s.words(
        (271, 10, 78, 34),
        t("connected").replace(
            "{count}",
            &if a.offline() { 0 } else { a.panels.len() }.to_string(),
        ),
        12,
        400,
        c.muted,
    );
    let pin = a.cfg.pinned;
    PIN.set(pin);
    s.button(
        (345, 12, 31, 31),
        "",
        if pin { "pin-off" } else { "pin" },
        Icon,
        Act::Toggle("pin"),
    )
    .name = t(if pin { "trayUnpin" } else { "trayPin" }).into();
    s.button((383, 12, 31, 31), "", "x", Icon, Act::Hide).name = t("close").into();
    let editing = EDITING.get();
    let locked = a.nav_dirty || a.dialog.is_some();
    let next = a.upcoming();
    let scheduled = next.is_some();
    if let Some((i, label)) = next {
        s.shapes
            .push(Shape::Panel((16, 50, 398, 31), c.soft, c.soft, 8));
        s.button(
            (16, 50, 320, 31),
            label,
            "calendar-clock",
            ScheduleBar,
            Act::Nav(Page::Auto),
        );
        if i != usize::MAX {
            s.button((338, 51, 32, 28), "", "skip-forward", Muted, Act::Skip(i))
                .name = t("skipOnce").into();
        }
        s.button(
            (378, 51, 32, 28),
            "",
            if i == usize::MAX { "play" } else { "pause" },
            Muted,
            Act::Toggle("pause"),
        )
        .name = t("pauseDay").into();
    }
    let top = if scheduled { 91 } else { 58 };
    let pending = CONFIRM.with_borrow(Clone::clone);
    if let Some((name, changes)) = pending {
        s.sub((18, top, 390, 32), name);
        s.hint((18, top + 34, 390, 52), t("warn"));
        for (i, u) in changes.iter().take(4).enumerate() {
            if let Some(j) = a.panels.iter().position(|m| m.id == u.id)
                && let Some(n) = u.input
            {
                s.text(
                    (18, top + 89 + i as i32 * 29, 390, 28),
                    format!("{}   ·   {}   →   {}", a.name(j), a.active(j), a.port(j, n)),
                );
            }
        }
        s.button((182, 319, 105, 35), t("cancel"), "", Plain, Act::Cancel);
        s.button(
            (294, 319, 119, 35),
            t("switch"),
            "check",
            Primary,
            Act::Save,
        );
    } else {
        s.w = 398;
        s.devices(a, top);
        if editing {
            let d = &a.cfg.devices[&a.current().id];
            for (i, k) in LEVELS.iter().enumerate() {
                let y = top + 52 + i as i32 * 52;
                s.button(
                    (10, y, 56, 35),
                    t(k),
                    "",
                    Toggle(d.symbols[i]),
                    Act::Symbol(i, 0),
                );
                s.glyph((73, y, 18, 35), ["sun", "contrast", "volume-2"][i], c.muted);
                s.text((101, y, 154, 35), t(k));
                s.words(
                    (259, y, 54, 35),
                    engine::levels(a.current())[i].map_or("—".into(), |v| v.to_string()),
                    17,
                    650,
                    d.options[i].ink(i),
                );
                s.button(
                    (318, y, 96, 35),
                    t("symbolColor"),
                    "palette",
                    Plain,
                    Act::Symbol(i, 1),
                );
            }
            s.button(
                (16, top + 212, 398, 34),
                t("settings"),
                "settings",
                Plain,
                Act::Nav(Page::Controls),
            );
        } else {
            let step = if scheduled { 32 } else { 38 };
            for (i, key) in LEVELS.iter().enumerate() {
                let y = top + if scheduled { 43 } else { 49 } + i as i32 * step;
                let v = engine::levels(a.current())[i];
                s.glyph((14, y, 20, 32), ["sun", "contrast", "volume-2"][i], c.muted);
                s.button((40, y, 85, 32), t(key), "", Static, Act::Name);
                s.button((128, y, 234, 32), t(key), "", Slider(v), Act::Slider(i))
                    .enabled = a.can_write() && !a.current().blocked && v.is_some() && !locked;
                s.shapes.push(Shape::Text(
                    (366, y, 48, 32),
                    v.map(|n| format!("{n} %")).unwrap_or("—".into()),
                    13,
                    500,
                    c.ink,
                    DT_RIGHT,
                ));
            }
            let y = if scheduled { 236 } else { 227 };
            s.glyph((14, y, 20, 36), "cable", c.muted);
            s.words((40, y, 84, 36), t("trayInput"), 13, 400, c.ink);
            let input = a
                .pending
                .map(|n| a.describe(a.selected, n, true))
                .unwrap_or_else(|| t("next").into());
            s.button((126, y, 248, 36), input, "", Drop, Act::Choose)
                .enabled = !a.current().blocked && !locked;
            s.button((379, y, 35, 36), "", "arrow-right-left", Plain, Act::Switch)
                .enabled = a.can_write()
                && a.pending.is_some()
                && a.pending.map(u32::from) != a.current().input
                && !locked;
            s.nodes.last_mut().unwrap().name = t("switch").into();
            s.line(16, 278, 398);
            let all = a
                .cfg
                .profiles
                .iter()
                .enumerate()
                .filter(|(_, p)| p.favorite)
                .collect::<Vec<_>>();
            let count = all.len().div_ceil(3).max(1);
            let page = PAGE.get().min(count - 1);
            let fav = all.into_iter().skip(page * 3).take(3).collect::<Vec<_>>();
            if fav.is_empty() {
                s.button(
                    (16, 303, 398, 35),
                    t("chooseFavorites"),
                    "star",
                    Plain,
                    Act::Nav(Page::Profiles),
                );
            } else {
                s.glyph((14, 281, 20, 33), "star-filled", 0xffc561);
                s.words((37, 281, 134, 33), t("favorites"), 13, 600, c.ink);
                s.button(
                    (301, 282, 113, 31),
                    t("allProfiles"),
                    "arrow-up-right",
                    Flat,
                    Act::Nav(Page::Profiles),
                );
                if count > 1 {
                    for (back, x, k, ic) in [
                        (true, 183, "previousFavorites", "chevron-left"),
                        (false, 259, "nextFavorites", "chevron-right"),
                    ] {
                        let n = s.button((x, 284, 28, 30), "", ic, Icon, Act::Toggle(k));
                        n.name = t(k).into();
                        n.enabled = if back { page > 0 } else { page + 1 < count };
                    }
                    s.hint((214, 284, 45, 30), format!("{} / {}", page + 1, count));
                }
                let width = 405 / fav.len() as i32;
                for (j, (i, p)) in fav.iter().enumerate() {
                    s.button(
                        (16 + width * j as i32, 317, width - 7, 34),
                        a.profile_name(p),
                        "layers",
                        Plain,
                        Act::Run(*i),
                    )
                    .enabled = a.can_write()
                        && !locked
                        && p.inputs.iter().all(|(id, v)| {
                            v.is_none() || a.panels.iter().any(|m| m.id == *id && !m.blocked)
                        });
                }
            }
        }
    }
    s.line(16, 372, 398);
    s.button(
        (16, 378, 193, 35),
        t(if editing { "back" } else { "symbols" }),
        if editing { "arrow-left" } else { "settings-2" },
        Link,
        Act::Toggle("symbols"),
    );
    if a.error && !a.notice.is_empty() {
        s.words((198, 378, 131, 35), &a.notice, 12, 400, c.warn);
    }
    s.button((344, 380, 31, 31), "", "refresh-cw", Icon, Act::Refresh)
        .name = t("refresh").into();
    s.button((382, 380, 31, 31), "", "power", Icon, Act::Quit)
        .name = t("appQuit").into();
    s
}
fn with_device<R>(a: &mut App, action: impl FnOnce(&mut App) -> R) -> R {
    let saved = (a.selected, a.pending);
    DEVICE.with_borrow(|(id, input)| {
        if let Some(i) = a.panels.iter().position(|m| &m.id == id) {
            a.selected = i;
            a.pending = input.or_else(|| a.current().input.and_then(|n| n.try_into().ok()));
        }
    });
    let result = action(a);
    DEVICE.set((
        a.current().id.clone(),
        a.pending.filter(|n| Some(*n as u32) != a.current().input),
    ));
    (a.selected, a.pending) = saved;
    result
}
fn hide() {
    let h = WINDOW.get();
    if !h.is_null() {
        unsafe {
            ShowWindow(h, SW_HIDE);
        }
    }
}
pub fn show(a: &mut App, index: Option<usize>) -> Check<()> {
    if a.offline() || a.monitor_mode.is_some() {
        return a.action(Act::Open);
    }
    let selected = index.unwrap_or(a.selected);
    let d = a.panels.get(selected).ok_or("monitorMissing")?;
    DEVICE.set((d.id.clone(), None));
    CONFIRM.set(None);
    EDITING.set(false);
    PAGE.set(0);
    unsafe {
        let mut h = WINDOW.get();
        if h.is_null() {
            let instance = GetModuleHandleW(null());
            let cls = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                lpszClassName: w!("DDCFlow.RustPreview.Quick"),
                ..Default::default()
            };
            RegisterClassW(&cls);
            let mut p = POINT::default();
            GetCursorPos(&mut p);
            h = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                cls.lpszClassName,
                wide(a.t("quickMenu")).as_ptr(),
                WS_POPUP | WS_CLIPCHILDREN,
                p.x,
                p.y,
                1,
                1,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if h.is_null() {
                return Err("trayError");
            }
            WINDOW.set(h);
        }
        if IsWindowVisible(h) != 0 && GetForegroundWindow() == h {
            hide();
            return Ok(());
        }
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        let monitor = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return Err("trayError");
        }
        let r = info.rcWork;
        SetWindowPos(h, HWND_TOPMOST, p.x, p.y, 1, 1, SWP_NOACTIVATE);
        let dpi = GetDpiForWindow(h) as i32;
        let s = scene(a);
        let w = px(430, dpi);
        let height = px(s.h, dpi);
        let x = (p.x - w / 2).min(r.right - w - 5).max(r.left + 5);
        let y = (p.y - height - 6).min(r.bottom - height - 5).max(r.top + 5);
        let round = px(22, dpi);
        let region = CreateRoundRectRgn(0, 0, w + 1, height + 1, round, round);
        if SetWindowRgn(h, region, 0) == 0 {
            DeleteObject(region);
        }
        SetWindowPos(h, HWND_TOPMOST, x, y, w, height, SWP_SHOWWINDOW);
        SetForegroundWindow(h);
        refresh(a);
    }
    Ok(())
}
pub fn refresh(a: &mut App) {
    let h = WINDOW.get();
    if h.is_null() || unsafe { IsWindowVisible(h) } == 0 {
        return;
    }
    let s = with_device(a, |app| scene(app));
    let dpi = unsafe { GetDpiForWindow(h) } as i32;
    let nodes = s.nodes.clone();
    let height = s.h;
    let last = VIEW.replace(s);
    unsafe {
        if last.h != height {
            let mut rect = RECT::default();
            GetWindowRect(h, &mut rect);
            SetWindowPos(
                h,
                null_mut(),
                rect.left,
                rect.bottom - px(height, dpi),
                px(430, dpi),
                px(height, dpi),
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
        }
        install(h, dpi, &last, &nodes, null_mut());
        InvalidateRect(h, null(), 0);
    }
}
fn execute(a: &mut App, act: Act) -> Check<bool> {
    if a.nav_dirty || a.dialog.is_some() {
        hide();
        a.action(Act::Open)?;
        return Err("trayLocked");
    }
    match act {
        Act::Hide => hide(),
        Act::Toggle("symbols") => EDITING.set(!EDITING.get()),
        Act::Toggle("nextFavorites") => PAGE.set(PAGE.get() + 1),
        Act::Toggle("previousFavorites") => PAGE.set(PAGE.get().saturating_sub(1)),
        Act::Select(i) => {
            if let Some(d) = a.panels.get(i) {
                DEVICE.set((d.id.clone(), None));
                CONFIRM.set(None);
            }
        }
        Act::Choose | Act::Symbol(..) => with_device(a, |a| a.action(act))?,
        Act::Run(_) | Act::Switch => with_device(a, |a| -> Check<()> {
            let (name, changes) = match act {
                Act::Run(i) => {
                    let p = a.cfg.profiles.get(i).ok_or("cliProfile")?;
                    (a.profile_name(p), commands::profile_plan(p))
                }
                _ => (
                    a.name(a.selected),
                    vec![commands::Update {
                        id: a.current().id.clone(),
                        input: Some(a.pending.ok_or("invalidChange")?),
                        ..Default::default()
                    }],
                ),
            };
            if a.cfg.confirm {
                CONFIRM.set(Some((name, changes)));
            } else {
                a.change(changes, false)?;
                a.pending = None;
            }
            Ok(())
        })?,
        Act::Save => {
            if let Some((_, ops)) = CONFIRM.take() {
                a.change(ops, false)?;
                DEVICE.with_borrow_mut(|v| v.1 = None);
            }
        }
        Act::Cancel => CONFIRM.set(None),
        Act::Toggle("pin") => {
            let mut cfg = a.cfg.clone();
            cfg.pinned = !cfg.pinned;
            a.persist(cfg)?;
        }
        Act::Nav(page) => {
            hide();
            a.action(act)?;
            if page == Page::Controls {
                a.action(Act::Tab(2))?;
            }
            a.action(Act::Open)?;
        }
        Act::Open => {
            hide();
            a.action(act)?;
        }
        _ => a.action(act)?,
    }
    Ok(true)
}
pub fn key(msg: &MSG) -> bool {
    let h = WINDOW.get();
    unsafe {
        if h.is_null() || msg.message != WM_KEYDOWN || msg.hwnd != h && IsChild(h, msg.hwnd) == 0 {
            return false;
        }
        match msg.wParam as u16 {
            VK_ESCAPE => {
                if CONFIRM.take().is_none() && !EDITING.replace(false) {
                    hide();
                } else {
                    event(|_| Ok(true));
                }
            }
            VK_TAB => {
                SetFocus(GetNextDlgTabItem(
                    h,
                    if msg.hwnd == h { null_mut() } else { msg.hwnd },
                    (GetKeyState(VK_SHIFT as i32) < 0) as i32,
                ));
            }
            VK_RETURN => {
                SendMessageW(msg.hwnd, BM_CLICK, 0, 0);
            }
            _ => return false,
        }
    }
    true
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        match msg {
            WM_PAINT => paint::render(h, 0),
            WM_ERASEBKGND => return 1,
            WM_ACTIVATE if wp & 0xffff == 0 && !PIN.get() => hide(),
            WM_DRAWITEM => {
                InvalidateRect(child(h, wp), null(), 0);
                return 1;
            }
            WM_COMMAND if lp != 0 && wp >> 16 == 0 => {
                PostMessageW(h, CLICK, wp & 0xffff, lp);
            }
            CLICK if child(h, wp) == lp as HWND => {
                if let Some(n) = node_at(wp)
                    && n.enabled
                {
                    event(|a| execute(a, n.action));
                }
            }
            WM_HSCROLL if lp != 0 => {
                let track = lp as HWND;
                let id = GetDlgCtrlID(track) as usize;
                let value = SendMessageW(track, WM_USER, 0, 0).clamp(0, 100) as u8;
                if let Some(Act::Slider(k)) = node_at(id).map(|n| n.action) {
                    VIEW.with_borrow_mut(|s| s.nodes[id - 1].style = Style::Slider(Some(value)));
                    InvalidateRect(track, null(), 0);
                    if wp & 0xffff == 8 {
                        event(|a| {
                            with_device(a, |a| a.set_level(k, value))?;
                            Ok(false)
                        });
                    }
                }
            }
            WHEEL => event(|a| {
                with_device(a, |a| a.wheel(wp, lp))?;
                Ok(false)
            }),
            WM_CLOSE => hide(),
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
        0
    }
}
#[test]
fn preview_has_no_effect() {
    let a = App::new(null_mut(), true);
    let s = scene(&a);
    assert_eq!(s.h, 418);
    assert_eq!(
        s.nodes
            .iter()
            .filter(|n| matches!(n.action, Act::Slider(_)))
            .count(),
        3
    );
    assert_eq!(a.jobs, 0);
}
