#![windows_subsystem = "windows"]
mod lang;
mod paint;
#[cfg(test)]
mod ui_tests;
use lang::Lang;
use monitor_core::{Source::*, *};
use std::{
    cell::RefCell,
    mem::size_of,
    ptr::{null, null_mut},
    sync::mpsc,
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

const TBM_GETPOS: u32 = WM_USER;
const DE: usize = 10;
const EN: usize = 11;
const TRAY: usize = 12;
const SINGLE: usize = 13;
const READ: usize = 14;
const DP: usize = 15;
const HDMI: usize = 16;
const SWITCH: usize = 17;
const LEVEL: usize = 20;
const GROUP_DP: usize = 23;
const GROUP_HDMI: usize = 24;
const SKIP: usize = 25;
const SCENARIO: usize = 26;
const DETAILS: usize = 27;
const OPEN: usize = 31;
const EXIT: usize = 32;
const NORMAL: usize = 40;
const LABEL: usize = 50;
const STATUS: usize = 53;
const REPLY: u32 = WM_APP + 1;
const ICON: u32 = WM_APP + 2;
const IDS: &[usize] = &[
    1, 2, 3, 4, DP, HDMI, SWITCH, LABEL, LEVEL, 51, 21, 52, 22, GROUP_DP, GROUP_HDMI, SKIP,
    SCENARIO, DETAILS, SINGLE, READ, DE, EN, TRAY, STATUS,
];

struct State {
    ui: Overview,
    lang: Lang,
    status: (&'static str, u8),
    detail: Option<&'static str>,
    hover: usize,
    tx: mpsc::Sender<Request>,
    rx: mpsc::Receiver<Snapshot>,
    tray: bool,
    icon: HICON,
    taskbar: u32,
}

impl State {
    fn status_text(&self) -> String {
        self.lang
            .t(self.status.0)
            .replace("{n}", &self.status.1.to_string())
    }
    fn label(&self, id: usize) -> String {
        let l = self.lang;
        let d = self.ui.current();
        let k = match id {
            1..=4 => {
                let device = self
                    .ui
                    .devices
                    .iter()
                    .find(|m| m.id.0 as usize == id)
                    .unwrap();
                return format!(
                    "{} {id} · {} · {} · {} {} × {} · {} {}",
                    l.t("monitor"),
                    l.t(&format!("pos{id}")),
                    l.t(device.model_key),
                    if device.id == d.id {
                        l.t("selected")
                    } else {
                        ""
                    },
                    device.bounds.width,
                    device.bounds.height,
                    l.source(device.source),
                    if device.status == Scenario::Offline {
                        l.t("inactive")
                    } else {
                        l.t("connected")
                    }
                );
            }
            50..=52 => return l.t(&format!("level{}", id - LABEL)).to_string(),
            STATUS => return self.status_text(),
            DE => "german",
            EN => "english",
            TRAY => "tray",
            SINGLE => {
                if self.ui.single {
                    "all"
                } else {
                    "one"
                }
            }
            READ => "read",
            DP | HDMI => {
                return format!(
                    "{} · {} {}",
                    l.t("source"),
                    l.t(if id == DP { "dp" } else { "hdmi" }),
                    if (id == DP) == (self.ui.pending == DisplayPort) {
                        l.t("selected")
                    } else {
                        ""
                    }
                );
            }
            SWITCH => "apply",
            20..=22 => {
                return format!(
                    "{} · {} %",
                    l.t(&format!("level{}", id - LEVEL)),
                    d.levels[id - LEVEL]
                );
            }
            GROUP_DP => {
                if self.ui.skip_four {
                    "dp"
                } else {
                    "profile_dp"
                }
            }
            GROUP_HDMI => {
                if self.ui.skip_four {
                    "hdmi"
                } else {
                    "profile_hdmi"
                }
            }
            SKIP => {
                return format!(
                    "{} {}",
                    l.t("skip"),
                    if self.ui.skip_four {
                        l.t("selected")
                    } else {
                        ""
                    }
                );
            }
            SCENARIO => "scenario",
            DETAILS => "details",
            OPEN => "open",
            EXIT => "exit",
            40 => "normal",
            41 => "temp",
            42 => "down",
            43 => "partial",
            _ => return String::new(),
        };
        l.t(k).to_string()
    }
    fn action(&mut self, id: usize) {
        let selected = self.ui.selected;
        let request = match id {
            1..=4 => {
                self.ui.select(Id(id as u8));
                None
            }
            DE | EN => {
                self.lang = if id == DE { Lang::De } else { Lang::En };
                None
            }
            SINGLE => {
                self.ui.single = !self.ui.single;
                None
            }
            DP | HDMI => {
                self.ui.pending = if id == DP { DisplayPort } else { Hdmi };
                None
            }
            SWITCH => self.ui.switch(),
            GROUP_DP | GROUP_HDMI => {
                Some(
                    self.ui
                        .profile(if id == GROUP_DP { DisplayPort } else { Hdmi }),
                )
            }
            SKIP => {
                self.ui.skip_four = !self.ui.skip_four;
                None
            }
            READ => Some(Request::Read(selected, None)),
            40..=43 => Some(Request::Read(
                selected,
                Some(
                    [
                        Scenario::Normal,
                        Scenario::Temporary,
                        Scenario::Offline,
                        Scenario::Partial,
                    ][id - NORMAL],
                ),
            )),
            _ => None,
        };
        if let Some(req) = request {
            if matches!(req, Request::Read(..)) {
                self.status = ("reading", 0);
                self.detail = None;
            }
            let _ = self.tx.send(req);
        }
    }
    fn receive(&mut self) {
        while let Ok(update) = self.rx.try_recv() {
            let prev = self.ui.current().source;
            self.ui.devices = update.devices;
            let targeted_profile = matches!(update.outcome, Outcome::Changed(n) if n>1)
                && !(self.ui.skip_four && self.ui.selected == Id(4));
            if self.ui.current().source != prev || targeted_profile {
                self.ui.pending = self.ui.current().source;
            }
            self.detail = None;
            self.status = match update.outcome {
                Outcome::Failed(id, Fault::Unreachable) => {
                    self.detail = Some("hint_down");
                    ("blocked", id.0)
                }
                Outcome::Failed(id, _) => ("invalid", id.0),
                Outcome::Read(id) => {
                    let d = self.ui.devices.iter().find(|d| d.id == id).unwrap();
                    let key = match d.status {
                        Scenario::Temporary => {
                            self.detail = Some("hint_retry");
                            "retry"
                        }
                        Scenario::Offline => {
                            self.detail = Some("hint_down");
                            "failed"
                        }
                        Scenario::Partial => {
                            self.detail = Some("hint_partial");
                            "incomplete"
                        }
                        Scenario::Normal => "read_ok",
                    };
                    (key, id.0)
                }
                Outcome::Adjusted => ("ready", 0),
                Outcome::Changed(1) => ("ok", 1),
                Outcome::Changed(n) => ("group", n as u8),
            };
        }
    }
}

// Keep Win32 callbacks on the GUI thread. Drop mutable borrows before any
// synchronous window calls that can re-enter the message loop.
thread_local! {static STATE: RefCell<Option<State>>=const{RefCell::new(None)};}
fn inspect<R>(f: impl FnOnce(&State) -> R) -> R {
    STATE.with_borrow(|slot| f(slot.as_ref().unwrap()))
}
fn mutate(f: impl FnOnce(&mut State)) {
    STATE.with_borrow_mut(|slot| f(slot.as_mut().unwrap()))
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn px(v: i32, dpi: i32) -> i32 {
    (v * dpi + 48) / 96
}
fn child(hwnd: HWND, id: usize) -> HWND {
    unsafe { GetDlgItem(hwnd, id as i32) }
}

fn sync(window: HWND) {
    unsafe {
        let (lang, levels, offline, can, labels) = inspect(|s| {
            (
                s.lang,
                s.ui.current().levels,
                s.ui.current().status == Scenario::Offline,
                s.ui.switch().is_some(),
                IDS.iter().map(|&id| (id, s.label(id))).collect::<Vec<_>>(),
            )
        });
        SetWindowTextW(window, wide(lang.t("title")).as_ptr());
        for (id, label) in labels {
            let h = child(window, id);
            SetWindowTextW(h, wide(&label).as_ptr());
            let enabled = match id {
                SWITCH => can,
                DP | HDMI | 20..=22 => !offline,
                _ => true,
            };
            if !enabled && GetFocus() == h {
                let current = inspect(|s| s.ui.selected.0 as usize);
                SetFocus(child(window, current));
            }
            EnableWindow(h, enabled as i32);
            if (20..=22).contains(&id) {
                SendMessageW(h, TBM_SETPOS, 1, levels[id - LEVEL] as isize);
            }
        }
        paint::layout(window);
        RedrawWindow(window, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
    }
}

fn tray_icon(hwnd: HWND, op: u32) -> bool {
    let (icon, title) = inspect(|s| (s.icon, s.lang.t("title")));
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_TIP | NIF_ICON,
        uCallbackMessage: ICON,
        hIcon: icon,
        ..Default::default()
    };
    for (out, ch) in data.szTip.iter_mut().zip(title.encode_utf16()) {
        *out = ch;
    }
    unsafe { Shell_NotifyIconW(op, &data) != 0 }
}

fn popup(hwnd: HWND, menu_ids: &[usize], anchor: Option<usize>) {
    unsafe {
        let menu = CreatePopupMenu();
        for &id in menu_ids {
            AppendMenuW(
                menu,
                MF_STRING,
                id,
                wide(&inspect(|s| s.label(id))).as_ptr(),
            );
        }
        let mut p = POINT::default();
        if let Some(id) = anchor {
            let mut r = RECT::default();
            GetWindowRect(child(hwnd, id), &mut r);
            p.x = r.right;
            p.y = r.top;
        } else {
            GetCursorPos(&mut p);
        }
        SetForegroundWindow(hwnd);
        let picked = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            hwnd,
            null(),
        );
        DestroyMenu(menu);
        PostMessageW(hwnd, WM_NULL, 0, 0);
        if picked != 0 {
            command(hwnd, picked as usize);
        }
    }
}

fn command(hwnd: HWND, id: usize) {
    unsafe {
        match id {
            TRAY => {
                if inspect(|s| s.tray) && tray_icon(hwnd, NIM_MODIFY) {
                    ShowWindow(hwnd, SW_HIDE);
                } else {
                    mutate(|s| {
                        s.status = ("tray_err", 0);
                        s.detail = None;
                    });
                    sync(hwnd);
                }
            }
            OPEN => {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
            }
            EXIT => {
                DestroyWindow(hwnd);
            }
            SCENARIO => popup(hwnd, &[40, 41, 42, 43], Some(SCENARIO)),
            DETAILS => {
                let (title, details) =
                    inspect(|s| (s.status_text(), s.lang.t(s.detail.unwrap_or("ready"))));
                MessageBoxW(
                    hwnd,
                    wide(details).as_ptr(),
                    wide(&title).as_ptr(),
                    MB_OK | MB_ICONINFORMATION,
                );
            }
            _ => {
                mutate(|s| s.action(id));
                if matches!(id, DE | EN) {
                    tray_icon(hwnd, NIM_MODIFY);
                }
                sync(hwnd);
            }
        }
    }
}

unsafe extern "system" fn control(
    hwnd: HWND,
    msg: u32,
    wp: usize,
    lp: isize,
    id: usize,
    _: usize,
) -> isize {
    unsafe {
        match msg {
            WM_PAINT => {
                paint::render(hwnd, id);
                return 0;
            }
            WM_ERASEBKGND => return 1,
            WM_SETCURSOR if id < LABEL && !(20..=22).contains(&id) => {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                return 1;
            }
            WM_MOUSEMOVE if inspect(|s| s.hover != id) => {
                mutate(|s| s.hover = id);
                let mut event = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut event);
                InvalidateRect(hwnd, null(), 0);
            }
            WM_MOUSELEAVE => {
                mutate(|s| {
                    if s.hover == id {
                        s.hover = 0;
                    }
                });
                InvalidateRect(hwnd, null(), 0);
            }
            WM_SETFOCUS | WM_KILLFOCUS | WM_ENABLE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
                InvalidateRect(hwnd, null(), 0);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wp, lp)
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        if matches!(msg, WM_PAINT | WM_SIZE | WM_DESTROY) && STATE.with_borrow(Option::is_none) {
            return DefWindowProcW(hwnd, msg, wp, lp);
        }
        match msg {
            WM_CREATE => {
                for &id in IDS {
                    let slider = (20..=22).contains(&id);
                    let class = if id >= LABEL {
                        w!("STATIC")
                    } else if slider {
                        TRACKBAR_CLASSW
                    } else {
                        w!("BUTTON")
                    };
                    let style = if id >= LABEL {
                        0
                    } else if slider {
                        TBS_NOTICKS
                    } else {
                        BS_OWNERDRAW as u32
                    };
                    let h = CreateWindowExW(
                        0,
                        class,
                        null(),
                        WS_CHILD | (if id < LABEL { WS_TABSTOP } else { 0 }) | style,
                        0,
                        0,
                        1,
                        1,
                        hwnd,
                        id as HMENU,
                        GetModuleHandleW(null()),
                        null(),
                    );
                    if h.is_null() || SetWindowSubclass(h, Some(control), id, 0) == 0 {
                        return -1;
                    }
                    if slider {
                        SendMessageW(h, TBM_SETRANGE, 0, 100 << 16);
                    }
                }
                return 0;
            }
            WM_GETMINMAXINFO => {
                let m = &mut *(lp as *mut MINMAXINFO);
                let dpi = GetDpiForWindow(hwnd) as i32;
                m.ptMinTrackSize = POINT {
                    x: px(774, dpi),
                    y: px(640, dpi),
                };
                return 0;
            }
            WM_DPICHANGED => {
                let r = &*(lp as *const RECT);
                SetWindowPos(
                    hwnd,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                return 0;
            }
            WM_SIZE if wp != SIZE_MINIMIZED as usize => {
                paint::layout(hwnd);
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            WM_PAINT => {
                paint::render(hwnd, 0);
                return 0;
            }
            WM_ERASEBKGND => return 1,
            WM_DRAWITEM => {
                let item = &*(lp as *const DRAWITEMSTRUCT);
                InvalidateRect(item.hwndItem, null(), 0);
                return 1;
            }
            WM_COMMAND if wp >> 16 == 0 => {
                command(hwnd, wp & 0xffff);
                return 0;
            }
            WM_HSCROLL if lp != 0 => {
                let h = lp as HWND;
                let id = GetDlgCtrlID(h) as usize;
                if (LEVEL..=22).contains(&id) {
                    let value = SendMessageW(h, TBM_GETPOS, 0, 0) as u8;
                    mutate(|s| {
                        let d = s.ui.current();
                        if d.status != Scenario::Offline && d.levels[id - LEVEL] != value {
                            let _ = s.tx.send(Request::Change(vec![(
                                d.id,
                                Setting::Level(id - LEVEL, value),
                            )]));
                        }
                    });
                }
                return 0;
            }
            REPLY => {
                mutate(State::receive);
                sync(hwnd);
                return 0;
            }
            ICON => {
                match lp as u32 {
                    WM_LBUTTONUP => command(hwnd, OPEN),
                    WM_RBUTTONUP => popup(hwnd, &[OPEN, EXIT], None),
                    _ => {}
                }
                return 0;
            }
            WM_DESTROY => {
                tray_icon(hwnd, NIM_DELETE);
                PostQuitMessage(0);
                return 0;
            }
            _ => {}
        }
        if msg >= 0xc000 && STATE.with_borrow(|v| v.as_ref().is_some_and(|s| msg == s.taskbar)) {
            let added = tray_icon(hwnd, NIM_ADD);
            mutate(|s| s.tray = added);
            if !added {
                ShowWindow(hwnd, SW_SHOW);
            }
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}

fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES,
        });
        let instance = GetModuleHandleW(null());
        let icon = paint::icon(instance);
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            hInstance: instance,
            hIcon: icon,
            lpfnWndProc: Some(procedure),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: w!("DDCFlow.RustPreview.Simulator"),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return;
        }
        let dpi = GetDpiForSystem() as i32;
        let mut area = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0);
        let width = px(1080, dpi).min(area.right - area.left);
        let height = px(782, dpi).min(area.bottom - area.top);
        let hwnd = CreateWindowExW(
            0,
            class.lpszClassName,
            wide(Lang::De.t("title")).as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            area.left + (area.right - area.left - width) / 2,
            area.top + (area.bottom - area.top - height) / 2,
            width,
            height,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return;
        }
        let wake = hwnd as usize;
        let ui = Overview::default();
        let (tx, rx) = worker(
            Simulator::new(ui.devices.clone()),
            ui.devices.clone(),
            Simulator::simulate,
            move || {
                PostMessageW(wake as HWND, REPLY, 0, 0);
            },
        );
        let taskbar = RegisterWindowMessageW(w!("TaskbarCreated"));
        STATE.with_borrow_mut(|v| {
            *v = Some(State {
                ui,
                lang: Lang::De,
                status: ("ready", 0),
                detail: None,
                hover: 0,
                tx,
                rx,
                tray: false,
                icon,
                taskbar,
            })
        });
        let dark = 1i32;
        DwmSetWindowAttribute(hwnd, 20, (&dark as *const i32).cast(), 4);
        let added = tray_icon(hwnd, NIM_ADD);
        mutate(|s| s.tray = added);
        sync(hwnd);
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_KEYDOWN && (msg.hwnd == hwnd || IsChild(hwnd, msg.hwnd) != 0) {
                match msg.wParam as u16 {
                    VK_TAB => {
                        let next = GetNextDlgTabItem(
                            hwnd,
                            if msg.hwnd == hwnd {
                                null_mut()
                            } else {
                                msg.hwnd
                            },
                            (GetKeyState(VK_SHIFT as i32) < 0) as i32,
                        );
                        SetFocus(next);
                        continue;
                    }
                    VK_RETURN => {
                        if msg.lParam & (1 << 30) == 0 {
                            SendMessageW(msg.hwnd, BM_CLICK, 0, 0);
                        }
                        continue;
                    }
                    49..=52 if !inspect(|s| s.ui.single) => {
                        let id = msg.wParam - 48;
                        SetFocus(child(hwnd, id));
                        command(hwnd, id);
                        continue;
                    }
                    _ => {}
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        DestroyIcon(icon);
    }
}
