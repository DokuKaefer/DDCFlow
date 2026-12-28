//! Compact controls in the notification area. They share the main worker and its write lock.
use super::*;
use view::{Colors, Node, Shape, Style::*};
thread_local! {
 static WINDOW:Cell<HWND>=const{Cell::new(null_mut())};
 static EDITING:Cell<bool>=const{Cell::new(false)};
 static CONFIRM_PAGE:Cell<usize>=const{Cell::new(0)};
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
    let device = a.cfg.devices.get(&a.current().id);
    let editing = EDITING.get() && device.is_some();
    let locked = a.nav_dirty || a.dialog.is_some();
    let pending = CONFIRM.with_borrow(Clone::clone);
    let next = if pending.is_some() || editing {
        None
    } else {
        a.upcoming()
    };
    let scheduled = next.is_some();
    if let Some((i, label)) = next {
        s.shapes
            .push(Shape::Panel((16, 50, 398, 31), c.soft, c.soft, 8));
        let now = today();
        let holiday = a.cfg.on_vacation(&now.0);
        s.button(
            (16, 50, if holiday { 398 } else { 320 }, 31),
            label,
            if holiday {
                "tree-palm"
            } else {
                "calendar-clock"
            },
            ScheduleBar,
            Act::Nav(Page::Auto),
        );
        if i != usize::MAX
            && !calendar::skip_pending(&a.cfg.plans[i], a.cfg.location, (&now.0, now.1))
        {
            s.button((338, 51, 32, 28), "", "skip-forward", Muted, Act::Skip(i))
                .name = t("skipOnce").into();
        }
        if !holiday {
            s.button(
                (378, 51, 32, 28),
                "",
                if i == usize::MAX { "play" } else { "pause" },
                Muted,
                Act::Toggle("pause"),
            )
            .name = t(if i == usize::MAX {
                "resume"
            } else {
                "pauseDay"
            })
            .into();
        }
    }
    let top = if scheduled { 91 } else { 58 };
    if let Some((name, changes)) = pending {
        s.words((18, top + 32, 385, 26), &name, 14, 600, c.key);
        let rows = a.switch_rows(&changes);
        let pages = rows.len().div_ceil(4).max(1);
        s.words(
            (18, top, if pages > 1 { 231 } else { 386 }, 30),
            t("confirm"),
            17,
            600,
            c.ink,
        );
        let page = CONFIRM_PAGE.get().min(pages - 1);
        for (i, (left, right)) in rows.iter().skip(4 * page).take(4).enumerate() {
            let y = top + 62 + i as i32 * 29;
            s.words((18, y, 145, 27), left, 13, 500, c.ink);
            s.glyph((169, y, 24, 27), "arrow-right", c.muted);
            s.words((198, y, 212, 27), right, 13, 500, c.ink);
        }
        if pages > 1 {
            for (x, k, icon) in [
                (255, "previousPage", "chevron-left"),
                (381, "nextPage", "chevron-right"),
            ] {
                s.button((x, top, 31, 31), "", icon, Icon, Act::Toggle(k))
                    .name = t(k).into()
            }
            s.hint((298, top, 79, 31), format!("{} / {}", page + 1, pages));
        }
        s.glyph((18, top + 189, 21, 24), "triangle-alert", c.warn);
        s.words(
            (45, top + 187, 365, 65),
            t(if changes.iter().any(|op| op.input.is_some()) {
                "warn"
            } else {
                "profileOnlyValues"
            }),
            13,
            400,
            c.warn,
        );
        s.button((182, 319, 105, 35), t("cancel"), "", Plain, Act::Cancel);
        s.button((294, 319, 119, 35), t("apply"), "check", Primary, Act::Save)
            .name = prompt::confirmation_label(a, &name, &rows);
        s.nodes.last_mut().unwrap().enabled = !locked
            && !a.busy
            && a.can_write()
            && engine::validate_targets(&a.panels, &changes).is_ok();
    } else {
        s.w = 398;
        s.devices(a, top);
        if let Some(d) = device.filter(|_| editing) {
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
                    "",
                    Swatch(d.options[i].ink(i)),
                    Act::Symbol(i, 1),
                );
            }
            s.hint((16, top + 215, 398, 70), t("symbolHint"));
        } else {
            let step = if scheduled { 32 } else { 38 };
            for (i, key) in LEVELS.iter().enumerate() {
                let y = top + if scheduled { 43 } else { 49 } + i as i32 * step;
                let v = engine::levels(a.current())[i];
                s.glyph((14, y, 20, 32), ["sun", "contrast", "volume-2"][i], c.muted);
                s.button((40, y, 85, 32), t(key), "", Static, Act::Name);
                s.button((128, y, 234, 32), t(key), "", Slider(v), Act::Slider(i))
                    .enabled = a.can_write() && !a.current().blocked && v.is_some() && !locked;
                s.shapes.push(Shape::Level((366, y, 48, 32), i, true));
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
                        && engine::validate_targets(&a.panels, &commands::profile_plan(p)).is_ok();
                }
            }
        }
    }
    s.line(16, 372, 398);
    if !CONFIRM.with_borrow(Option::is_some) {
        s.button(
            (16, 378, 193, 35),
            t(if editing { "backToControls" } else { "symbols" }),
            if editing { "arrow-left" } else { "settings-2" },
            Link,
            Act::Toggle("symbols"),
        )
        .enabled = device.is_some();
    }
    if a.error && !a.notice.is_empty() {
        s.words((198, 378, 131, 35), &a.notice, 12, 400, c.warn);
    }
    if editing {
        s.button(
            (344, 380, 31, 31),
            "",
            "arrow-up-right",
            Icon,
            Act::Nav(Page::Controls),
        )
        .name = t("settings").into();
    } else {
        let refresh = s.button((344, 380, 31, 31), "", "refresh-cw", Icon, Act::Refresh);
        refresh.name = t("refresh").into();
        refresh.enabled = !locked && !a.busy && CONFIRM.with_borrow(Option::is_none);
    }
    let quit = s.button((382, 380, 31, 31), "", "log-out", Icon, Act::Quit);
    quit.name = t("trayQuitApp").into();
    quit.enabled = !a.busy && !locked;
    if !locked
        && !editing
        && (!a.error || a.notice.is_empty())
        && CONFIRM.with_borrow(Option::is_none)
        && let Some(entry) = a.updates.state.notice()
    {
        s.button(
            (214, 378, 122, 35),
            format!("v{}", entry.version),
            "bell",
            Link,
            Act::Nav(Page::News),
        )
        .name = format!("{} · {}", t("changelog"), a.update_label().unwrap());
    }
    if locked && !a.busy {
        s.nodes.retain(|n| n.rect.1 < 372 || n.rect.0 >= 344);
        s.words((16, 373, 322, 44), t("trayLocked"), 12, 500, c.warn);
    }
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
fn placement(area: RECT, p: POINT, requested: i32) -> (view::Rect, i32) {
    let pad = px(9, requested);
    let dpi = scale::fit(430, 418, requested, area, pad);
    let w = px(430, dpi);
    let height = px(418, dpi);
    let left = area.left + pad;
    let top = area.top + pad;
    let x = (p.x - w / 2).clamp(left, (area.right - pad - w).max(left));
    let above = p.y - height - pad;
    let y = if above >= top || p.y > (area.top + area.bottom) / 2 {
        above
    } else {
        p.y + pad
    };
    (
        (
            x,
            y.clamp(top, (area.bottom - pad - height).max(top)),
            w,
            height,
        ),
        dpi,
    )
}
fn position(h: HWND, rect: view::Rect, dpi: i32, show: bool) {
    let (x, y, w, height) = rect;
    scale::remember(h, dpi);
    // SAFETY: the window owns its region after a successful SetWindowRgn.
    unsafe {
        let round = px(22, dpi);
        let region = CreateRoundRectRgn(0, 0, w + 1, height + 1, round, round);
        if SetWindowRgn(h, region, 0) == 0 {
            DeleteObject(region);
        }
        SetWindowPos(
            h,
            HWND_TOPMOST,
            x,
            y,
            w,
            height,
            if show { SWP_SHOWWINDOW } else { SWP_NOACTIVATE },
        );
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
        let area = scale::work(monitor).ok_or("trayError")?;
        let (rect, dpi) = placement(area, p, scale::monitor(monitor, h));
        PIN.set(a.cfg.pinned);
        position(h, rect, dpi, true);
        SetForegroundWindow(h);
        refresh(a);
    }
    Ok(())
}
thread_local! {
    static QUIT_TIP: Cell<HWND> = const {Cell::new(null_mut())};
}

// V2 includes lParam and also works without a version 6 common-controls manifest.
const TOOL_SIZE: u32 = std::mem::offset_of!(TTTOOLINFOW, lpReserved) as u32;

pub fn quit_tip(button: HWND, label: &str) {
    // The popup owns one native tooltip. TTM_ADDTOOLW copies the supplied text.
    unsafe {
        let old = QUIT_TIP.take();
        if !old.is_null() {
            DestroyWindow(old);
        }
        let tip = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            TOOLTIPS_CLASSW,
            null(),
            WS_POPUP | TTS_ALWAYSTIP,
            0,
            0,
            0,
            0,
            WINDOW.get(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if tip.is_null() {
            return;
        }
        QUIT_TIP.set(tip);
        let mut text = wide(label);
        let info = TTTOOLINFOW {
            cbSize: TOOL_SIZE,
            uFlags: TTF_IDISHWND | TTF_SUBCLASS,
            hwnd: WINDOW.get(),
            uId: button as usize,
            lpszText: text.as_mut_ptr(),
            ..Default::default()
        };
        if SendMessageW(tip, TTM_ADDTOOLW, 0, (&info as *const TTTOOLINFOW) as isize) == 0 {
            DestroyWindow(tip);
            QUIT_TIP.set(null_mut());
        }
    }
}
pub fn refresh(a: &mut App) {
    let h = WINDOW.get();
    if h.is_null() || unsafe { IsWindowVisible(h) } == 0 {
        return;
    }
    let s = with_device(a, |app| scene(app));
    let dpi = scale::window(h);
    let nodes = s.nodes.clone();
    let last = VIEW.replace(s);
    unsafe {
        install(h, dpi, &last, &nodes, null_mut());
        InvalidateRect(h, null(), 0);
    }
}
fn execute(a: &mut App, act: Act) -> Check<bool> {
    if (a.nav_dirty || a.dialog.is_some()) && !matches!(act, Act::Hide | Act::Open | Act::Cancel) {
        hide();
        a.action(Act::Open)?;
        return Err("trayLocked");
    }
    match act {
        Act::Hide => hide(),
        Act::Toggle("symbols") => EDITING.set(!EDITING.get()),
        Act::Toggle(k @ ("previousPage" | "nextPage")) => CONFIRM.with_borrow(|p| {
            if let Some((_, ops)) = p {
                let pages = a.switch_rows(ops).len().div_ceil(4).max(1);
                CONFIRM_PAGE.set(
                    (CONFIRM_PAGE.get() + if k == "previousPage" { pages - 1 } else { 1 }) % pages,
                );
            }
        }),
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
            engine::validate_targets(&a.panels, &changes)?;
            if a.cfg.confirm {
                CONFIRM_PAGE.set(0);
                CONFIRM.set(Some((name, changes)));
            } else {
                a.direct_change(changes, false)?;
                a.pending = None;
            }
            Ok(())
        })?,
        Act::Save => {
            if let Some((_, ops)) = CONFIRM.take() {
                a.direct_change(ops, false)?;
                DEVICE.with_borrow_mut(|v| v.1 = None);
            }
        }
        Act::Cancel => CONFIRM.set(None),
        Act::Toggle("pin") => {
            let mut cfg = a.cfg.clone();
            cfg.pinned = !cfg.pinned;
            a.preference(cfg, false)?;
        }
        Act::Nav(page) => {
            hide();
            let device = DEVICE.with_borrow(|(id, _)| a.panels.iter().position(|m| &m.id == id));
            a.action(act)?;
            if page == Page::Controls {
                a.action(Act::Tab(2))?;
                if let Some(i) = device {
                    a.action(Act::Select(i))?;
                }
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
            WM_NCDESTROY => {
                scale::forget(h);
                WINDOW.set(null_mut());
                QUIT_TIP.set(null_mut());
                return DefWindowProcW(h, msg, wp, lp);
            }
            WM_DPICHANGED | WM_DISPLAYCHANGE | WM_SETTINGCHANGE if IsWindowVisible(h) != 0 => {
                let mut rect = RECT::default();
                if msg == WM_DPICHANGED && lp != 0 {
                    rect = *(lp as *const RECT);
                } else {
                    GetWindowRect(h, &mut rect);
                }
                let monitor = MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST);
                if let Some(area) = scale::work(monitor) {
                    let requested = if msg == WM_DPICHANGED {
                        (wp & 0xffff) as i32
                    } else {
                        scale::monitor(monitor, h)
                    };
                    let anchor = POINT {
                        x: (rect.left + rect.right) / 2,
                        y: rect.bottom + px(9, requested),
                    };
                    let (rect, dpi) = placement(area, anchor, requested);
                    position(h, rect, dpi, false);
                    event(|a| {
                        refresh(a);
                        Ok(false)
                    });
                }
            }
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
                let value = SendMessageW(track, TBM_GETPOS, 0, 0).clamp(0, 100) as u8;
                if let Some(Act::Slider(k)) = node_at(id).map(|n| n.action) {
                    VIEW.with_borrow_mut(|s| s.nodes[id - 1].style = Style::Slider(Some(value)));
                    InvalidateRect(track, null(), 0);
                    InvalidateRect(h, null(), 0);
                    if wp & 0xffff == 8 {
                        event(|a| {
                            with_device(a, |a| a.set_level(k, value))?;
                            Ok(false)
                        });
                    }
                }
            }
            WM_MOUSEWHEEL => {
                wheel_at(h, wp, lp);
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

#[test]
fn tray_fits_offset_displays_and_chooses_side_of_taskbar() {
    for dpi in [96, 120, 144, 168, 192, 216, 240, 288, 384] {
        let area = RECT {
            left: -1600,
            top: -900,
            right: 0,
            bottom: 0,
        };
        let pad = px(9, dpi);
        for at in [
            POINT {
                x: area.left + 1,
                y: area.top + 1,
            },
            POINT {
                x: area.right - 1,
                y: area.bottom - 1,
            },
        ] {
            let ((x, y, w, h), used) = placement(area, at, dpi);
            assert!(x >= area.left + pad && x + w <= area.right - pad);
            assert!(y >= area.top + pad && y + h <= area.bottom - pad);
            assert!(used <= dpi && w == px(430, used) && h == px(418, used));
            if at.y < (area.top + area.bottom) / 2 {
                assert!(y > at.y);
            } else {
                assert!(y + h < at.y);
            }
        }
    }
}

#[test]
fn native_quit_button_exposes_its_translated_tip_and_only_posts_finish() {
    // Owned, invisible controls on the test thread, never the active shell tray.
    unsafe {
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES,
        });
        let test_window = CreateWindowExW(
            0,
            w!("STATIC"),
            null(),
            WS_POPUP,
            0,
            0,
            430,
            418,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!test_window.is_null());
        WINDOW.set(test_window);
        let mut a = App::new(test_window, true);
        let mut previous = Scene::default();
        for lang in lang::NAMES {
            a.cfg.lang = lang.into();
            let next = scene(&a);
            let (index, quit) = next
                .nodes
                .iter()
                .enumerate()
                .find(|(_, n)| n.action == Act::Quit)
                .unwrap();
            install(test_window, 96, &previous, &next.nodes, null_mut());
            let h = child(test_window, index + 1);
            assert_eq!(content(h), a.t("trayQuitApp"));
            let tip = QUIT_TIP.get();
            assert!(!tip.is_null());
            assert_eq!(SendMessageW(tip, TTM_GETTOOLCOUNT, 0, 0), 1);
            let mut buf = [0u16; 128];
            let mut tool = TTTOOLINFOW {
                cbSize: TOOL_SIZE,
                hwnd: test_window,
                uId: h as usize,
                uFlags: TTF_IDISHWND,
                lpszText: buf.as_mut_ptr(),
                ..Default::default()
            };
            SendMessageW(
                tip,
                TTM_GETTEXTW,
                buf.len(),
                (&mut tool as *mut TTTOOLINFOW) as isize,
            );
            assert_eq!(
                buf[..quit.name.encode_utf16().count()],
                quit.name.encode_utf16().collect::<Vec<_>>()
            );
            execute(&mut a, quit.action).unwrap();
            let mut msg = MSG::default();
            assert_ne!(
                PeekMessageW(&mut msg, test_window, FINISH, FINISH, PM_REMOVE),
                0
            );
            assert_eq!(a.jobs, 0);
            previous = next;
        }
        DestroyWindow(test_window);
        WINDOW.set(null_mut());
        QUIT_TIP.set(null_mut());
    }
}

#[test]
fn favorite_uses_one_confirmation_for_values_and_rechecks_before_sending() {
    let mut a = App::new(null_mut(), true);
    let p = &mut a.cfg.profiles[0];
    p.inputs.clear();
    p.levels.insert("demo-2".into(), [Some(0), None, Some(20)]);
    a.cfg.confirm = true;
    execute(&mut a, Act::Run(0)).unwrap();
    assert!(
        scene(&a)
            .nodes
            .iter()
            .any(|n| n.action == Act::Save && n.enabled)
    );
    execute(&mut a, Act::Cancel).unwrap();
    assert_eq!(a.jobs, 0);
    execute(&mut a, Act::Run(0)).unwrap();
    a.panels[1].volume = None;
    assert_eq!(execute(&mut a, Act::Save), Err("cliControl"));
    assert_eq!(a.jobs, 0);
    a.panels[1].volume = Some(20);
    execute(&mut a, Act::Run(0)).unwrap();
    execute(&mut a, Act::Save).unwrap();
    assert_eq!(a.jobs, 1);
    assert!(CONFIRM.take().is_none());
}
