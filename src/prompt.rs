//! Modal question using the same palette, focus ring and controls as the editor.
use super::*;
use commands::Update;
use view::{Colors, Style::*};
thread_local! {
    static WINDOW:Cell<HWND>=const{Cell::new(null_mut())};
    static ANSWER:Cell<Option<usize>>=const{Cell::new(None)};
    pub static VIEW:RefCell<Scene>=RefCell::new(Scene::default());
}
pub fn is(h: HWND) -> bool {
    !h.is_null() && WINDOW.get() == h
}
pub fn scene(a: &App, title: &str, text: &str) -> Scene {
    let mut c = Colors::new(a.dark());
    c.bg = c.panel;
    let lines = text
        .lines()
        .map(|line| line.chars().count().max(1).div_ceil(53))
        .sum::<usize>();
    let h = 160 + lines.clamp(2, 12) as i32 * 21;
    let mut s = Scene {
        w: 490,
        h,
        colors: c,
        ..Default::default()
    };
    s.panel((0, 0, s.w, h));
    s.words((25, 16, 437, 45), title, 19, 650, c.ink);
    s.text((25, 65, 440, h - 142), text);
    s.button(
        (212, h - 60, 117, 36),
        a.t("cancel"),
        "",
        Plain,
        Act::Cancel,
    );
    s.button(
        (339, h - 60, 126, 36),
        a.t("proceed"),
        "check",
        Primary,
        Act::Save,
    );
    for n in &mut s.nodes {
        n.surface = c.panel
    }
    s
}
const DIRECT: usize = usize::MAX;
const PER_PAGE: usize = 6;

impl App {
    pub fn switch_rows(&self, ops: &[Update]) -> Vec<(String, String)> {
        let mut rows = Vec::new();
        for j in self.order() {
            for op in ops.iter().filter(|v| v.id == self.panels[j].id) {
                for (i, v) in op.levels.iter().enumerate() {
                    if let Some(value) = v {
                        rows.push((self.name(j), format!("{} {value} %", self.t(LEVELS[i]))));
                    }
                }
                if let Some(port) = op.input {
                    rows.push((self.name(j), self.describe(j, port, false)));
                }
            }
        }
        rows
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SwitchReason {
    Manual,
    Schedule,
    Login,
    External,
}
pub fn confirmation_label(a: &App, name: &str, rows: &[(String, String)]) -> String {
    let details = rows
        .iter()
        .map(|(target, value)| format!("{target} · {value}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{} · {name} · {details}", a.t("apply"))
}
pub fn switch_scene(
    a: &App,
    name: &str,
    rows: &[(String, String)],
    reason: SwitchReason,
    page: usize,
    direct: bool,
    has_input: bool,
) -> Scene {
    let mut c = Colors::new(a.dark());
    c.bg = c.panel;
    let t = |k: &str| a.t(k);
    let count = rows.len().div_ceil(PER_PAGE).max(1);
    let first = page * PER_PAGE;
    let mut y = if name.is_empty() { 65 } else { 98 };
    let mut s = Scene {
        w: 500,
        colors: c,
        ..Default::default()
    };
    s.words((25, 16, 450, 38), t("confirm"), 19, 650, c.ink);
    if !name.is_empty() {
        s.words((25, 57, 450, 30), name, 15, 600, c.ink);
    }
    let h = rows.len().min(PER_PAGE) as i32 * 34 + 12;
    s.shapes
        .push(view::Shape::Panel((25, y, 450, h), c.side, c.edge, 9));
    for (i, (left, right)) in rows.iter().skip(first).take(PER_PAGE).enumerate() {
        let top = y + 6 + i as i32 * 34;
        s.glyph((35, top, 24, 32), "monitor", c.muted);
        s.words((67, top, 144, 32), left, 14, 500, c.ink);
        s.glyph((212, top, 26, 32), "arrow-right", c.muted);
        s.words((249, top, 216, 32), right, 14, 600, c.key);
    }
    y += h + 12;
    let pager = y;
    if count > 1 {
        y += 42
    }
    let warning = t(if has_input {
        "warn"
    } else {
        "profileOnlyValues"
    });
    let height = (paint::lines(warning, 398).len() as i32 * 20 + 20).max(62);
    s.shapes.push(view::Shape::Panel(
        (25, y, 450, height),
        paint::blend(c.panel, c.warn, 0.07),
        paint::blend(c.panel, c.warn, 0.27),
        8,
    ));
    s.glyph((35, y + 9, 24, 27), "triangle-alert", c.warn);
    s.words((66, y + 10, 398, height - 15), warning, 14, 400, c.warn);
    y += height + 11;
    let option = y;
    if reason == SwitchReason::External {
        s.hint((25, y, 450, 43), t("apiConfirm").replace("{name}", name));
        y += 52;
    } else if reason != SwitchReason::Manual {
        s.hint(
            (25, y, 450, 43),
            t(if reason == SwitchReason::Login {
                "loginConfirm"
            } else {
                "scheduledConfirm"
            }),
        );
        y += 52;
    } else {
        y += 46;
    }
    s.button((235, y, 108, 36), t("cancel"), "", Plain, Act::Cancel);
    s.button((352, y, 123, 36), t("apply"), "check", Primary, Act::Save)
        .name = confirmation_label(a, name, rows);
    if reason == SwitchReason::Manual {
        s.button(
            (25, option, 450, 32),
            t("dontask"),
            "",
            CheckBox(direct),
            Act::Toggle("dontask"),
        );
    }
    if count > 1 {
        s.button(
            (174, pager, 32, 31),
            "",
            "chevron-left",
            Icon,
            Act::Toggle("previousPage"),
        )
        .name = t("previousPage").into();
        s.hint((222, pager, 67, 31), format!("{} / {}", page + 1, count));
        s.button(
            (288, pager, 32, 31),
            "",
            "chevron-right",
            Icon,
            Act::Toggle("nextPage"),
        )
        .name = t("nextPage").into();
    }
    s.h = y + 60;
    s.shapes
        .insert(0, view::Shape::Panel((0, 0, s.w, s.h), c.panel, c.edge, 14));
    for n in &mut s.nodes {
        n.surface = c.panel
    }
    s
}
fn answer(h: HWND, id: usize) {
    if ANSWER.get().is_none() {
        ANSWER.set(Some(id));
        // GetMessage can dispatch a synchronous notification without returning
        // a queued message. Wake the modal loop even if no repaint follows.
        unsafe {
            PostMessageW(h, WM_NULL, 0, 0);
        }
    }
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        match msg {
            WM_NCDESTROY => {
                scale::forget(h);
                return DefWindowProcW(h, msg, wp, lp);
            }
            WM_DPICHANGED if lp != 0 && is(h) => {
                let r = *(lp as *const RECT);
                if let Some(area) = scale::work(MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST)) {
                    let (width, height, nodes) = VIEW.with_borrow(|s| (s.w, s.h, s.nodes.clone()));
                    let dpi = scale::fit(width, height, (wp & 0xffff) as i32, area, 0);
                    let (w, height) = (px(width, dpi), px(height, dpi));
                    scale::remember(h, dpi);
                    let radius = px(26, dpi);
                    let region = CreateRoundRectRgn(0, 0, w + 1, height + 1, radius, radius);
                    if SetWindowRgn(h, region, 0) == 0 {
                        DeleteObject(region);
                    }
                    SetWindowPos(
                        h,
                        null_mut(),
                        r.left.min(area.right - w).max(area.left),
                        r.top.min(area.bottom - height).max(area.top),
                        w,
                        height,
                        SWP_NOACTIVATE | SWP_NOZORDER,
                    );
                    install(h, dpi, &Scene::default(), &nodes, null_mut());
                    InvalidateRect(h, null(), 0);
                }
            }
            WM_CLOSE | WM_TIMER => answer(h, 1),
            WM_COMMAND if (wp >> 16) == BN_CLICKED as usize && lp != 0 => answer(h, wp & 0xffff),
            WM_PAINT => paint::render(h, 0),
            WM_ERASEBKGND => return 1,
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
    }
    0
}
type SwitchDetails<'a> = (&'a str, &'a [(String, String)], SwitchReason, bool);
impl App {
    pub fn confirm(&self, title: &str, text: &str) -> bool {
        self.ask(title, scene(self, title, text)) == 2
    }
    pub fn storage_choice(
        &self,
        folder: &std::path::Path,
        conflict: bool,
        can_load: bool,
    ) -> Option<bool> {
        let title = self.t(if self.store.portable {
            "switchUser"
        } else {
            "switchPortable"
        });
        let mut text = format!(
            "{}\n{}\n\n{}",
            self.t("storageDestination"),
            folder.display(),
            self.t(if conflict {
                "storageConflict"
            } else {
                "storageTransfer"
            })
        );
        if conflict {
            text.push_str("\n\n");
            text.push_str(self.t("storageBackup"));
        }
        let mut s = scene(self, title, &text);
        s.nodes[0].rect.0 = 20;
        s.nodes[0].rect.2 = 100;
        s.nodes[1].rect = (285, s.h - 60, 185, 36);
        s.nodes[1].value = self.t("takeCurrent").into();
        s.nodes[1].name = self.t("takeCurrent").into();
        if can_load {
            s.button(
                (128, s.h - 60, 149, 36),
                self.t("useExisting"),
                "",
                Plain,
                Act::Open,
            );
            s.nodes.swap(1, 2);
        }
        match (can_load, self.ask(title, s)) {
            (true, 2) => Some(true),
            (true, 3) | (false, 2) => Some(false),
            _ => None,
        }
    }
    pub fn confirm_inputs(&self, name: &str, ops: &[Update], reason: SwitchReason) -> Check<bool> {
        let rows = self.switch_rows(ops);
        if rows.is_empty() {
            return Err("monitorMissing");
        }
        let has_input = ops.iter().any(|op| op.input.is_some());
        let s = switch_scene(self, name, &rows, reason, 0, false, has_input);
        match self.ask_inner(self.t("confirm"), s, Some((name, &rows, reason, has_input))) {
            2 => Ok(false),
            DIRECT if reason == SwitchReason::Manual => Ok(true),
            _ => Err("declined"),
        }
    }
    fn ask(&self, title: &str, s: Scene) -> usize {
        self.ask_inner(title, s, None)
    }
    fn ask_inner(&self, title: &str, s: Scene, details: Option<SwitchDetails>) -> usize {
        if self.hwnd.is_null() || !WINDOW.get().is_null() {
            return 1;
        }
        unsafe {
            let parent = self.hwnd;
            let instance = GetModuleHandleW(null());
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                lpszClassName: w!("DDCFlow.RustPreview.Confirm"),
                ..Default::default()
            };
            RegisterClassW(&class);
            let mut r = RECT::default();
            GetWindowRect(parent, &mut r);
            let mut monitor = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(
                MonitorFromWindow(parent, MONITOR_DEFAULTTONEAREST),
                &mut monitor,
            ) == 0
            {
                return 1;
            }
            let area = monitor.rcWork;
            if IsIconic(parent) != 0 || IsWindowVisible(parent) == 0 {
                r = area
            }
            let dpi = scale::fit(s.w, s.h, scale::window(parent), area, 0);
            let (w, h) = (px(s.w, dpi), px(s.h, dpi));
            let x = ((r.left + r.right - w) / 2)
                .min(area.right - w)
                .max(area.left);
            let y = ((r.top + r.bottom - h) / 2)
                .min(area.bottom - h)
                .max(area.top);
            let win = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class.lpszClassName,
                wide(title).as_ptr(),
                WS_POPUP | WS_CLIPCHILDREN,
                x,
                y,
                w,
                h,
                parent,
                null_mut(),
                instance,
                null(),
            );
            if win.is_null() {
                return 1;
            }
            let prev = GetFocus();
            scale::remember(win, dpi);
            WINDOW.set(win);
            ANSWER.set(None);
            let mut nodes = s.nodes.clone();
            VIEW.set(s);
            let mut page = 0;
            let mut direct = false;
            if let Some((_, _, reason, _)) = details
                && matches!(reason, SwitchReason::Schedule | SwitchReason::Login)
            {
                let mut d = SYSTEMTIME::default();
                windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut d);
                let remaining =
                    60000 - (d.wSecond as u32 * 1000 + d.wMilliseconds as u32).min(59999);
                if SetTimer(
                    win,
                    1,
                    if reason == SwitchReason::Login {
                        60_000
                    } else {
                        remaining
                    },
                    None,
                ) == 0
                {
                    DestroyWindow(win);
                    WINDOW.set(null_mut());
                    VIEW.set(Scene::default());
                    return 1;
                }
            }
            let corner = px(26, dpi);
            let region = CreateRoundRectRgn(0, 0, w + 1, h + 1, corner, corner);
            if SetWindowRgn(win, region, 0) == 0 {
                DeleteObject(region);
            }
            install(win, dpi, &Scene::default(), &nodes, FONT.get().0);
            EnableWindow(parent, 0);
            ShowWindow(win, SW_SHOW);
            SetForegroundWindow(win);
            SetFocus(child(win, 1));
            let mut msg = MSG::default();
            while ANSWER.get().is_none() {
                match GetMessageW(&mut msg, win, 0, 0) {
                    -1 => break,
                    0 => {
                        PostQuitMessage(msg.wParam as i32);
                        break;
                    }
                    _ => {}
                }
                if msg.message == WM_KEYDOWN {
                    match msg.wParam as u16 {
                        VK_ESCAPE => break,
                        VK_TAB | VK_LEFT | VK_RIGHT => {
                            let back = msg.wParam as u16 == VK_LEFT
                                || (msg.wParam as u16 == VK_TAB
                                    && GetKeyState(VK_SHIFT as i32) < 0);
                            let delta = if back { nodes.len() - 1 } else { 1 };
                            let pos = nodes
                                .iter()
                                .enumerate()
                                .position(|(i, _)| GetFocus() == child(win, i + 1))
                                .unwrap_or(0);
                            SetFocus(child(win, (pos + delta) % nodes.len() + 1));
                            continue;
                        }
                        VK_RETURN => {
                            if msg.lParam & (1 << 30) == 0 {
                                SendMessageW(GetFocus(), BM_CLICK, 0, 0);
                            }
                            msg.message = WM_NULL;
                        }
                        _ => {}
                    }
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
                if let Some(id) = ANSWER.get()
                    && let Some((name, rows, reason, has_input)) = details
                {
                    let count = rows.len().div_ceil(PER_PAGE);
                    match nodes.get(id.wrapping_sub(1)).map(|n| n.action) {
                        Some(Act::Toggle("dontask")) => direct = !direct,
                        Some(Act::Toggle("previousPage")) => page = (page + count - 1) % count,
                        Some(Act::Toggle("nextPage")) => page = (page + 1) % count,
                        Some(Act::Save) if direct => {
                            ANSWER.set(Some(DIRECT));
                            break;
                        }
                        _ => break,
                    }
                    ANSWER.set(None);
                    let scene = switch_scene(self, name, rows, reason, page, direct, has_input);
                    nodes = scene.nodes.clone();
                    let previous = VIEW.replace(scene);
                    install(win, scale::window(win), &previous, &nodes, FONT.get().0);
                    InvalidateRect(win, null(), 0);
                }
            }
            EnableWindow(parent, 1);
            DestroyWindow(win);
            WINDOW.set(null_mut());
            VIEW.set(Scene::default());
            HOVER.set(0);
            if IsWindowVisible(parent) != 0 {
                SetActiveWindow(parent);
                SetFocus(prev);
            }
            ANSWER.take().unwrap_or(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_synchronous_button_click_wakes_an_idle_prompt() {
        // A synchronous button notification may arrive inside GetMessage.
        // No focus change, paint, mouse movement or second click should be needed.
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: GetModuleHandleW(null()),
                lpszClassName: w!("DDCFlow.LocalHiddenPrompt"),
                ..Default::default()
            };
            assert_ne!(RegisterClassW(&class), 0);
            let win = CreateWindowExW(
                0,
                class.lpszClassName,
                null(),
                WS_POPUP,
                0,
                0,
                300,
                100,
                null_mut(),
                null_mut(),
                class.hInstance,
                null(),
            );
            assert!(!win.is_null());
            for id in 1..=2 {
                let button = CreateWindowExW(
                    0,
                    w!("BUTTON"),
                    null(),
                    WS_CHILD | BS_OWNERDRAW as u32,
                    0,
                    0,
                    100,
                    34,
                    win,
                    id as HMENU,
                    class.hInstance,
                    null(),
                );
                assert!(!button.is_null());
            }
            for id in [2usize, 1] {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, win, 0, 0, PM_REMOVE) != 0 {
                    DispatchMessageW(&msg);
                }
                ANSWER.set(None);
                assert_ne!(SetTimer(win, 1, 1500, None), 0);
                let handle = child(win, id) as usize;
                let sender = std::thread::spawn(move || {
                    assert_ne!(
                        SendMessageTimeoutW(
                            handle as HWND,
                            BM_CLICK,
                            0,
                            0,
                            SMTO_ABORTIFHUNG,
                            3000,
                            null_mut(),
                        ),
                        0
                    );
                });
                assert!(GetMessageW(&mut msg, win, 0, 0) > 0);
                KillTimer(win, 1);
                sender.join().unwrap();
                // Another notification before dispatch cannot alter the decision.
                SendMessageW(child(win, 3 - id), BM_CLICK, 0, 0);
                assert_eq!(
                    ANSWER.take(),
                    Some(id),
                    "native button did not notify its parent"
                );
                assert_ne!(
                    msg.message, WM_TIMER,
                    "the prompt needed a second event to finish"
                );
            }
            DestroyWindow(win);
            UnregisterClassW(class.lpszClassName, class.hInstance);
        }
    }
}
