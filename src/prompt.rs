//! Modal question using the same palette, focus ring and controls as the editor.
use super::*;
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
            WM_CLOSE => ANSWER.set(Some(1)),
            WM_COMMAND if (wp >> 16) == BN_CLICKED as usize && lp != 0 => {
                ANSWER.set(Some(wp & 0xffff))
            }
            WM_PAINT => paint::render(h, 0),
            WM_ERASEBKGND => return 1,
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
    }
    0
}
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
    fn ask(&self, title: &str, s: Scene) -> usize {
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
            let nodes = s.nodes.clone();
            VIEW.set(s);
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
                                ANSWER.set(Some(GetDlgCtrlID(GetFocus()) as usize))
                            }
                            continue;
                        }
                        _ => {}
                    }
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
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
