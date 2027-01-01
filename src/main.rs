#![windows_subsystem = "windows"]
mod actions;
mod activity;
mod api_client;
mod api_protocol;
mod assignments;
mod automation;
mod batch;
mod calendar;
mod commands_ui;
mod controls;
mod datepick;
mod ddc;
mod deck;
mod dialogs;
mod dropdown;
mod edit;
mod engine;
mod forms;
mod http;
mod import;
mod lang;
mod model;
mod osd;
mod pages;
mod paint;
mod pipe;
mod placement;
mod planner;
mod popup;
mod power;
mod program_list;
mod programs;
mod prompt;
mod scale;
mod scroll;
mod update_ui;
mod vcp_report;
use scale::px;
mod shortcut;
mod startup;
mod store;
mod tester;
mod timeline;
mod tray;
#[cfg(test)]
mod ui_tests;
mod vector;
mod view;
mod writes;
use model::*;
use monitor_core::{
    Bounds, Scenario, commands, workspace,
    workspace::{Check, Config},
};
use std::{
    cell::{Cell, RefCell},
    mem::size_of,
    ptr::{null, null_mut},
};
use view::{Act, Dialog, LEVELS, Page, Scene, Style};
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
const SHOWN: u32 = WM_APP + 16;
const PROBE: u32 = WM_APP + 15;
const DATE_FOCUS: u32 = WM_APP + 17;
const FILTER: u32 = WM_APP + 14;
const REPLY: u32 = WM_APP + 1;
const ICON: u32 = WM_APP + 2;
const CLICK: u32 = WM_APP + 3;
const FINISH: u32 = WM_APP + 4;
const WHEEL: u32 = WM_APP + 5;
thread_local! {
 static CURRENT:RefCell<Scene>=RefCell::new(Scene::default());
 static APP:RefCell<Option<App>>=const{RefCell::new(None)};
 static HOVER:Cell<usize>=const{Cell::new(0)};
 static FONT:Cell<(HFONT,i32)>=const{Cell::new((null_mut(),0))};
 static TASKBAR:Cell<u32>=const{Cell::new(0)};
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn child(hwnd: HWND, id: usize) -> HWND {
    unsafe { GetDlgItem(hwnd, id as i32) }
}
fn menu(hwnd: HWND, labels: &[String]) -> Option<usize> {
    dropdown::pick(hwnd, labels, &[])
}
fn kind(s: Style) -> u8 {
    match s {
        Style::Edit => 1,
        Style::Static | Style::ReleaseNote => 2,
        Style::Slider(_) => 3,
        _ => 0,
    }
}
fn node(id: usize) -> Option<view::Node> {
    CURRENT.with_borrow(|s| s.nodes.get(id.checked_sub(1)?).cloned())
}
fn content(h: HWND) -> String {
    unsafe {
        let mut b = vec![0u16; GetWindowTextLengthW(h).clamp(0, 4096) as usize + 1];
        let n = GetWindowTextW(h, b.as_mut_ptr(), b.len() as i32);
        String::from_utf16_lossy(&b[..n as usize])
    }
}
fn collect_fields(a: &mut App) {
    CURRENT.with_borrow(|s| {
        for (i, n) in s.nodes.iter().enumerate() {
            if let Act::Field(index) = n.action {
                let v = content(child(a.hwnd, i + 1));
                if a.field(index) != v {
                    a.put(index, v);
                    if index == program_list::SEARCH && a.program_list.is_some() {
                        continue;
                    }
                    if a.date_field(index)
                        && a.draft_date(index).is_some()
                        && (index != 2 || a.calendar.is_some())
                    {
                        a.focus_date(index);
                    }
                    a.nav_dirty = true;
                }
            }
        }
    });
}
fn sync(a: &mut App) {
    unsafe {
        let hwnd = a.hwnd;
        let mut r = RECT::default();
        GetClientRect(hwnd, &mut r);
        if r.right <= 0 || r.bottom <= 0 {
            return;
        }
        let dpi = scale::layout(hwnd, r);
        let (w, h) = (scale::logical(r.right, dpi), scale::logical(r.bottom, dpi));
        let mut scene = Scene::compose(a, w, h);
        a.scroll = a.scroll.clamp(0, scene.limit());
        if a.power_jump.take().is_some()
            && let Some(top) = scene.power_top
        {
            let next = top.clamp(0, scene.limit());
            scene.translate(a.scroll - next, next);
            a.scroll = next;
        }
        if CURRENT
            .with_borrow(|old| (old.h, old.w, old.limit()) != (scene.h, scene.w, scene.limit()))
        {
            a.stop_scroll();
        }
        let colors = scene.colors;
        let dark = colors.dark as i32;
        let nodes = scene.nodes.clone();
        let old = CURRENT.replace(scene);
        if old.colors.dark as i32 != dark || old.nodes.is_empty() {
            frame_color(hwnd, GetActiveWindow() == hwnd);
            for (attr, value) in [
                (20, dark as u32),
                (35, paint::bgr(colors.side)),
                (36, paint::bgr(colors.ink)),
            ] {
                DwmSetWindowAttribute(hwnd, attr, (&value as *const u32).cast(), 4);
            }
        }
        let title = a.t(if a.tester.is_some() {
            "apiTool"
        } else {
            "title"
        });
        if content(hwnd) != title {
            SetWindowTextW(hwnd, wide(title).as_ptr());
        }
        let (mut font, last) = FONT.get();
        let mut obsolete = null_mut();
        if last != dpi {
            obsolete = font;
            font = CreateFontW(
                -px(14, dpi),
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                w!("Segoe UI"),
            );
            FONT.set((font, dpi));
        }
        install(hwnd, dpi, &old, &nodes, font);
        if a.dialog == Some(Dialog::Power)
            && !old.nodes.iter().any(|n| n.action == Act::ConfirmPower)
            && let Some(i) = nodes
                .iter()
                .position(|n| n.action == Act::Cancel && !n.value.is_empty())
        {
            SetFocus(child(hwnd, i + 1));
        }
        if !obsolete.is_null() {
            DeleteObject(obsolete);
        }
        InvalidateRect(hwnd, null(), 0);
        if !cfg!(test) && a.tester.is_none() {
            tray::update(a);
        }
        popup::refresh(a);
    }
}
fn install(hwnd: HWND, dpi: i32, old: &Scene, nodes: &[view::Node], font: HFONT) {
    unsafe {
        // A queued CLICK carries the native button handle. Don't recycle it
        // across a confirmation or when update actions appear, change or disappear.
        let confirmation = |items: &[view::Node]| {
            items.iter().map(|n| n.action).find(|act| {
                matches!(
                    act,
                    Act::ConfirmRestore | Act::ConfirmUpdates | Act::ConfirmPower
                )
            })
        };
        let change_dialog = confirmation(&old.nodes) != confirmation(nodes);
        for (i, n) in old.nodes.iter().enumerate() {
            if change_dialog
                || nodes.get(i).is_none_or(|m| {
                    kind(m.style) != kind(n.style)
                        || m.right_align != n.right_align
                        || ((m.action == Act::Quit || n.action == Act::Quit)
                            && (m.action != n.action || m.name != n.name))
                        || (n.action != m.action
                            && matches!(
                                (n.action, m.action),
                                (Act::Profile(_) | Act::ProfileSlider(..), _)
                                    | (_, Act::Profile(_) | Act::ProfileSlider(..))
                                    | (Act::Updates(_), _)
                                    | (_, Act::Updates(_))
                                    | (Act::PowerPermission(..), _)
                                    | (_, Act::PowerPermission(..))
                                    | (Act::PowerMenu, _)
                                    | (_, Act::PowerMenu)
                            ))
                })
            {
                DestroyWindow(child(hwnd, i + 1));
            }
        }
        for (i, n) in nodes.iter().enumerate() {
            let id = i + 1;
            let mut h = child(hwnd, id);
            let ty = kind(n.style);
            if h.is_null() {
                let (class, style) = match ty {
                    1 => (
                        w!("EDIT"),
                        (ES_AUTOHSCROLL | if n.right_align { ES_RIGHT } else { 0 }) as u32,
                    ),
                    2 => (w!("STATIC"), 0),
                    3 => (TRACKBAR_CLASSW, TBS_NOTICKS),
                    _ => (w!("BUTTON"), BS_OWNERDRAW as u32),
                };
                h = CreateWindowExW(
                    0,
                    class,
                    null(),
                    WS_CHILD | WS_CLIPSIBLINGS | if ty == 2 { 0 } else { WS_TABSTOP } | style,
                    0,
                    0,
                    1,
                    1,
                    hwnd,
                    id as HMENU,
                    GetModuleHandleW(null()),
                    null(),
                );
                if h.is_null() {
                    continue;
                }
                if ty != 1 {
                    SetWindowSubclass(h, Some(control), id, 0);
                } else {
                    SetWindowSubclass(h, Some(input_control), id, 0);
                }
                if popup::is(hwnd) && n.action == Act::Quit {
                    popup::quit_tip(h, &n.name);
                }
                if ty == 3 {
                    SendMessageW(h, TBM_SETRANGE, 0, 100 << 16);
                }
            }
            if ty == 1 {
                if SendMessageW(h, WM_GETFONT, 0, 0) != font as isize {
                    SendMessageW(h, WM_SETFONT, font as usize, 0);
                }
                // Allow complete surrogate pairs plus one overflow character
                // for the localized limit notice. EN_CHANGE enforces the limit.
                SendMessageW(h, EM_SETLIMITTEXT, n.limit.count() * 2 + 2, 0);
            }
            let text = if ty == 1 { &n.value } else { &n.name };
            if content(h) != *text {
                SetWindowTextW(h, wide(text).as_ptr());
            }
            // The outer edit frame already includes both horizontal insets.
            // A native EDIT otherwise recalculates its margins on font changes.
            if ty == 1 && SendMessageW(h, EM_GETMARGINS, 0, 0) != 0 {
                SendMessageW(h, EM_SETMARGINS, 3, 0);
            }
            if let Style::Slider(v) = n.style
                && GetCapture() != h
            {
                SendMessageW(h, TBM_SETPOS, 0, v.unwrap_or_default() as isize);
            }
            EnableWindow(h, n.enabled as i32);
            let (x, y, w, height) = scale::bounds(n.rect, dpi);
            SetWindowPos(
                h,
                null_mut(),
                x,
                y,
                w,
                height,
                (if matches!(n.action, Act::Problem(..)) {
                    0
                } else {
                    SWP_NOZORDER
                }) | SWP_NOACTIVATE
                    | SWP_SHOWWINDOW
                    | SWP_NOREDRAW,
            );
            InvalidateRect(h, null(), 0);
        }
    }
}
fn event(f: impl FnOnce(&mut App) -> Check<bool>) {
    let Some(mut a) = APP.with_borrow_mut(Option::take) else {
        return;
    };
    let previous = (a.page, a.tab, a.dialog, a.scroll);
    collect_fields(&mut a);
    let redraw = match f(&mut a) {
        Ok(v) => v,
        Err(k) => {
            if k != "declined" {
                a.notify(k, true)
            }
            true
        }
    };
    if (a.page, a.tab, a.dialog, a.scroll) != previous {
        a.stop_scroll();
    }
    if redraw {
        sync(&mut a);
    }
    APP.set(Some(a));
}
fn dispatch(act: Act) {
    event(|a| {
        a.action(act)?;
        Ok(true)
    });
    if matches!(
        act,
        Act::RestoreValue(_) | Act::Updates(update_ui::Action::Automatic)
    ) {
        let cancel = CURRENT.with_borrow(|s| {
            s.nodes
                .iter()
                .position(|n| n.action == Act::Cancel && !n.value.is_empty())
        });
        if let Some(i) = cancel
            && let Some(hwnd) = APP.with_borrow(|app| app.as_ref().map(|a| a.hwnd))
        {
            unsafe {
                SetFocus(child(hwnd, i + 1));
            }
        }
        return;
    }
    let field = match act {
        Act::ClearHistorySearch
        | Act::Programs(
            program_list::Action::Back
            | program_list::Action::Choose(_)
            | program_list::Action::Accept,
        ) => 0,
        Act::PickProgram
        | Act::Programs(
            program_list::Action::Refresh
            | program_list::Action::Filter(_)
            | program_list::Action::Clear,
        ) => program_list::SEARCH,
        Act::Plan(planner::Action::Find) => planner::FIND,
        Act::Plan(planner::Action::Clock(_)) => 1,
        _ => return,
    };
    focus_entry(field);
}
fn focus_entry(field: usize) {
    let id = CURRENT.with_borrow(|s| s.nodes.iter().position(|n| n.action == Act::Field(field)));
    if let Some(i) = id
        && let Some(hwnd) = APP.with_borrow(|a| a.as_ref().map(|a| a.hwnd))
    {
        unsafe {
            let h = child(hwnd, i + 1);
            SetFocus(h);
            SendMessageW(h, EM_SETSEL, 0, -1);
        }
    }
}
fn calendar_key(hwnd: HWND, target: HWND, key: u16) -> bool {
    use datepick::Action;
    let Some(Act::Date(Action::Choose(day))) =
        node(unsafe { GetDlgCtrlID(target) } as usize).map(|n| n.action)
    else {
        return false;
    };
    let wanted = match key {
        VK_LEFT => day.add(-1),
        VK_RIGHT => day.add(1),
        VK_UP => day.add(-7),
        VK_DOWN => day.add(7),
        VK_PRIOR | VK_NEXT => {
            let Some(first) = day.shifted_month(if key == VK_NEXT { 1 } else { -1 }) else {
                return true;
            };
            first
                .add(i32::from(day.parts().2) - 1)
                .min(first.month_end())
        }
        _ => return false,
    };
    if calendar::Day::from(&wanted.iso()).is_none() {
        return true;
    }
    event(|a| {
        let Some(mut cur) = a.calendar else {
            return Ok(false);
        };
        if cur.field != 0
            && (wanted.iso() < today().0
                || cur.field == 1 && a.draft_date(0).is_some_and(|d| wanted < d))
        {
            return Ok(false);
        }
        cur.month = wanted.month_start();
        a.calendar = Some(cur);
        Ok(true)
    });
    let pos = CURRENT.with_borrow(|s| {
        s.nodes
            .iter()
            .position(|n| n.enabled && n.action == Act::Date(Action::Choose(wanted)))
    });
    if let Some(i) = pos {
        unsafe {
            SetFocus(child(hwnd, i + 1));
        }
    }
    true
}
fn navigate_tab(hwnd: HWND, back: bool) {
    unsafe {
        let focus = GetFocus();
        let ids = CURRENT.with_borrow(|s| {
            let days = || {
                s.nodes
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.enabled && matches!(n.style, Style::DayTile(_)))
            };
            let tab_day = days()
                .find(|(i, _)| child(hwnd, i + 1) == focus)
                .or_else(|| {
                    days().find(
                        |(_, n)| matches!(n.style,Style::DayTile(cell) if cell.edge || cell.today),
                    )
                })
                .or_else(|| days().next())
                .map(|(i, _)| i);
            s.nodes
                .iter()
                .enumerate()
                .filter(|(i, n)| {
                    n.enabled
                        && kind(n.style) != 2
                        && (!matches!(n.style, Style::DayTile(_)) || Some(*i) == tab_day)
                })
                .map(|(i, _)| i + 1)
                .collect::<Vec<_>>()
        });
        if ids.is_empty() {
            return;
        }
        let pos = ids.iter().position(|&i| child(hwnd, i) == focus);
        let next = if back {
            (pos.unwrap_or(0) + ids.len() - 1) % ids.len()
        } else {
            pos.map_or(0, |p| (p + 1) % ids.len())
        };
        let id = ids[next];
        let n = node(id).unwrap();
        let height = CURRENT.with_borrow(|s| s.h);
        let (_, y, _, h) = n.rect;
        if let Some(mut a) = APP.take() {
            if y < 0 || y + h > height - 1 {
                a.jump(a.scroll + y - height / 2);
            } else {
                a.stop_scroll();
            }
            APP.set(Some(a));
        }
        SetFocus(child(hwnd, id));
    }
}
// Paint placeholders after the native edit control so the value remains empty
// for selection, clipboard, accessibility and draft collection.
unsafe extern "system" fn input_control(
    hwnd: HWND,
    msg: u32,
    wp: usize,
    lp: isize,
    id: usize,
    _: usize,
) -> isize {
    unsafe {
        if msg == WM_LBUTTONDOWN {
            scroll::cancel();
        }
        let result = DefSubclassProc(hwnd, msg, wp, lp);
        if msg == WM_PAINT
            && GetWindowTextLengthW(hwnd) == 0
            && let Some(n) = node(id)
            && (GetFocus() != hwnd || n.action == Act::Field(program_list::SEARCH))
            && !n.cue.is_empty()
        {
            let dc = GetDC(hwnd);
            if !dc.is_null() {
                let old = SaveDC(dc);
                let mut r = RECT::default();
                GetClientRect(hwnd, &mut r);
                SelectObject(dc, FONT.get().0);
                SetBkMode(dc, TRANSPARENT as i32);
                SetTextColor(dc, paint::bgr(CURRENT.with_borrow(|s| s.colors.muted)));
                DrawTextW(
                    dc,
                    wide(&n.cue).as_ptr(),
                    -1,
                    &mut r,
                    DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX,
                );
                RestoreDC(dc, old);
                ReleaseDC(hwnd, dc);
            }
        } else if matches!(msg, WM_KILLFOCUS | WM_SETFOCUS) {
            InvalidateRect(hwnd, null(), 1);
        }
        result
    }
}
// Match the thumb drawn in the trackbar. Pixel positions outside the
// center-to-center interval clamp to the two endpoints while dragging.
fn slider_at(x: i32, width: i32, dpi: i32) -> u8 {
    let edge = 17.0 * dpi as f64 / 192.0;
    let track = (width as f64 - 2.0 * edge).max(1.0);
    (((x as f64 - edge) * 100.0 / track)
        .round()
        .clamp(0.0, 100.0)) as u8
}
fn wheel_at(parent: HWND, wp: usize, lp: isize) -> bool {
    if wp & 0xffff != 0 {
        return false;
    }
    let mut pt = POINT {
        x: lp as i16 as i32,
        y: (lp >> 16) as i16 as i32,
    };
    let quick = popup::is(parent);
    let surface = if quick { &popup::VIEW } else { &CURRENT };
    let dpi = scale::window(parent);
    unsafe {
        if [VK_MENU, VK_LWIN, VK_RWIN]
            .into_iter()
            .any(|key| GetKeyState(key as i32) < 0)
            || ScreenToClient(parent, &mut pt) == 0
        {
            return false;
        }
    }
    let delta = (wp >> 16) as i16 as isize;
    if delta == 0 {
        return false;
    }
    if !quick
        && CURRENT.with_borrow(|s| {
            s.calendar_area.is_some_and(|rect| {
                let (x, y, w, h) = scale::bounds(rect, dpi);
                (x..x + w).contains(&pt.x) && (y..y + h).contains(&pt.y)
            })
        })
    {
        event(|a| {
            a.stop_scroll();
            a.calendar_turn(delta as i32)
        });
        return true;
    }
    let target = surface.with_borrow(|s| {
        s.nodes.iter().find_map(|n| {
            if !n.enabled {
                return None;
            }
            let (x, y, w, h) = scale::bounds(n.rect, dpi);
            // A level row includes the icon, caption, track and number.
            let (left, right) = match n.action {
                Act::Slider(_) if quick => (114, 52),
                Act::Slider(_) => (117, 39),
                Act::PlanSlider(_) | Act::ProfileSlider(..) => (0, 62),
                Act::Programs(program_list::Action::Choose(_)) => (0, 0),
                Act::Plan(planner::Action::Clock(_)) => (0, 0),
                _ => return None,
            };
            (pt.x >= x - px(left, dpi)
                && pt.x < x + w + px(right, dpi)
                && pt.y >= y
                && pt.y < y + h)
                .then_some(n.action)
        })
    });
    if target.is_some() && !quick {
        scroll::cancel();
    }
    match target {
        Some(Act::Slider(k))
            if APP.with_borrow(|a| {
                a.as_ref()
                    .is_some_and(|a| a.cfg.wheel && a.can_write() && a.dialog.is_none())
            }) =>
        unsafe {
            PostMessageW(parent, WHEEL, k + 1, delta);
        },
        Some(Act::Programs(program_list::Action::Choose(_))) => {
            dispatch(Act::Programs(program_list::Action::Wheel(delta)))
        }
        Some(Act::ProfileSlider(j, k)) => event(|a| a.profile_wheel(j, k, delta)),
        Some(Act::PlanSlider(k)) => event(|a| a.plan_wheel(k, delta)),
        Some(Act::Plan(planner::Action::Clock(part))) => event(|a| a.plan_clock(part, delta)),
        _ => return false,
    }
    true
}
fn drag_slider(hwnd: HWND, id: usize, msg: u32, lp: isize) -> bool {
    unsafe {
        let parent = GetParent(hwnd);
        let current = if popup::is(parent) {
            popup::node_at(id)
        } else {
            node(id)
        };
        if !current.is_some_and(|n| n.enabled && matches!(n.style, Style::Slider(Some(_))))
            || IsWindowEnabled(hwnd) == 0
        {
            return false;
        }
        if msg == WM_LBUTTONDOWN {
            SetFocus(hwnd);
            SetCapture(hwnd);
        }
        if GetCapture() != hwnd {
            return true;
        }
        let mut r = RECT::default();
        GetClientRect(hwnd, &mut r);
        let pos = slider_at(lp as i16 as i32, r.right, scale::window(hwnd));
        SendMessageW(hwnd, TBM_SETPOS, 0, pos as isize);
        let end = msg == WM_LBUTTONUP;
        if end {
            ReleaseCapture();
        }
        SendMessageW(parent, WM_HSCROLL, if end { 8 } else { 5 }, hwnd as isize);
        true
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
        if msg == WM_LBUTTONDOWN {
            scroll::cancel();
        }
        match msg {
            WM_PAINT => {
                paint::render(hwnd, id);
                return 0;
            }
            WM_ERASEBKGND => return 1,
            WM_SETCURSOR => {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                return 1;
            }
            WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE
                if (msg != WM_MOUSEMOVE || GetCapture() == hwnd)
                    && drag_slider(hwnd, id, msg, lp) =>
            {
                return 0;
            }
            WM_MOUSEMOVE if HOVER.get() != id => {
                HOVER.set(id);
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut track);
                InvalidateRect(hwnd, null(), 0);
            }
            WM_MOUSELEAVE => {
                if HOVER.get() == id {
                    HOVER.set(0);
                }
                InvalidateRect(hwnd, null(), 0);
            }
            WM_SETFOCUS | WM_KILLFOCUS | WM_ENABLE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
                InvalidateRect(hwnd, null(), 0);
            }
            WM_MOUSEWHEEL => {
                // Windows may address the focused child instead of the hovered one.
                SendMessageW(GetParent(hwnd), msg, wp, lp);
                return 0;
            }
            WM_MBUTTONUP => {
                let parent = GetParent(hwnd);
                let current = if popup::is(parent) {
                    popup::node_at(id)
                } else {
                    node(id)
                };
                if let Some(n) = current
                    && n.enabled
                    && let Act::Slider(k) = n.action
                    && APP.with_borrow(|a| {
                        a.as_ref()
                            .is_some_and(|a| a.cfg.wheel && a.dialog.is_none())
                    })
                {
                    PostMessageW(parent, WHEEL, k + 1, 0);
                    return 0;
                }
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wp, lp)
    }
}
// DWM draws the native one-pixel frame independently of the caption.
// Restore the system's inactive color on focus loss.
fn frame_color(hwnd: HWND, active: bool) -> bool {
    let value = if active {
        paint::bgr(0x0078d7)
    } else {
        0xffffffff
    };
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            windows_sys::Win32::Graphics::Dwm::DWMWA_BORDER_COLOR as u32,
            (&value as *const u32).cast(),
            size_of::<u32>() as u32,
        ) >= 0
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        match msg {
            WM_CONTEXTMENU
                if lp != -1
                    && (wp as HWND == hwnd
                        || node(GetDlgCtrlID(wp as HWND) as usize)
                            .is_some_and(|n| n.style == Style::ErrorCard)) =>
            {
                let at = POINT {
                    x: lp as i16 as i32,
                    y: (lp >> 16) as i16 as i32,
                };
                let mut pt = at;
                if ScreenToClient(hwnd, &mut pt) == 0 {
                    return 0;
                }
                let dpi = scale::window(hwnd);
                let text = CURRENT.with_borrow(|s| {
                    s.copy_at(scale::logical(pt.x, dpi), scale::logical(pt.y, dpi))
                });
                if let Some(value) = text {
                    event(|a| {
                        if dropdown::decorated(
                            hwnd,
                            &[a.t("copy").into()],
                            &[],
                            None,
                            dropdown::Decoration::CopyAt(at),
                        )
                        .is_none()
                        {
                            return Ok(false);
                        }
                        commands_ui::copy(hwnd, &value).map_err(|_| "copyError")?;
                        a.notify("textCopied", false);
                        Ok(true)
                    });
                }
                return 0;
            }
            // SetWindowPos reveals the prepared window without WM_SHOWWINDOW.
            WM_WINDOWPOSCHANGED
                if lp != 0 && (*(lp as *const WINDOWPOS)).flags & SWP_SHOWWINDOW != 0 =>
            {
                PostMessageW(hwnd, SHOWN, 0, 0);
                return DefWindowProcW(hwnd, msg, wp, lp);
            }
            SHOWN => event(|a| {
                a.acknowledge_update();
                Ok(true)
            }),
            WM_DISPLAYCHANGE | PROBE => {
                if msg == WM_DISPLAYCHANGE {
                    placement::reposition(hwnd, None);
                } else {
                    event(|a| Ok(a.refresh_autostart()));
                }
                APP.with_borrow_mut(|app| {
                    if let Some(a) = app {
                        a.probe_layout = true;
                        if msg == WM_DISPLAYCHANGE && a.real {
                            a.power_generation = a.power_generation.wrapping_add(1);
                        }
                        if msg == WM_DISPLAYCHANGE && a.real && a.progress.is_some() {
                            a.stop_batch();
                        }
                    }
                });
                return 0;
            }
            WM_ACTIVATE => {
                if wp & 0xffff != WA_INACTIVE as usize {
                    PostMessageW(hwnd, PROBE, 0, 0);
                }
                let result = DefWindowProcW(hwnd, msg, wp, lp);
                frame_color(hwnd, wp & 0xffff != WA_INACTIVE as usize);
                return result;
            }
            WM_DWMCOMPOSITIONCHANGED | WM_THEMECHANGED => {
                frame_color(hwnd, GetActiveWindow() == hwnd);
                return DefWindowProcW(hwnd, msg, wp, lp);
            }
            WM_PAINT => {
                paint::render(hwnd, 0);
                return 0;
            }
            WM_ERASEBKGND => return 1,
            WM_DRAWITEM => {
                InvalidateRect(child(hwnd, wp), null(), 0);
                return 1;
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC
                if msg == WM_CTLCOLOREDIT
                    || node(GetDlgCtrlID(lp as HWND) as usize)
                        .is_some_and(|n| n.style == Style::Edit) =>
            {
                let dc = wp as HDC;
                let c = CURRENT.with_borrow(|s| s.colors);
                SetTextColor(dc, paint::bgr(c.ink));
                let bg = node(GetDlgCtrlID(lp as HWND) as usize).map_or(c.panel, |n| n.surface);
                SetBkColor(dc, paint::bgr(bg));
                SetDCBrushColor(dc, paint::bgr(bg));
                return GetStockObject(DC_BRUSH) as isize;
            }
            WM_COMMAND if lp != 0 && wp >> 16 == EN_SETFOCUS as usize => {
                if let Some(Act::Field(field)) = node(wp & 0xffff).map(|n| n.action)
                    && APP.with_borrow(|a| {
                        a.as_ref()
                            .is_some_and(|a| a.dialog == Some(Dialog::Vacation) && field < 2)
                    })
                {
                    PostMessageW(hwnd, DATE_FOCUS, field, lp);
                }
            }
            DATE_FOCUS if GetFocus() == lp as HWND => event(|a| {
                if a.dialog != Some(Dialog::Vacation) {
                    return Ok(false);
                }
                a.focus_date(wp);
                Ok(true)
            }),
            WM_COMMAND if lp != 0 && wp >> 16 == EN_CHANGE as usize => {
                edit::changed(hwnd, wp & 0xffff, lp as HWND);
            }
            FILTER => event(|a| {
                if a.dialog.is_some() || a.page == Page::Controls {
                    return Ok(true);
                }
                if a.page == Page::Inputs && a.dialog.is_none() {
                    a.source_changed();
                    return Ok(true);
                }
                if a.page == Page::Diagnostics && a.dialog.is_none() {
                    a.nav_dirty = false;
                    return Ok(true);
                }
                if a.page != Page::News || a.dialog.is_some() {
                    return Ok(false);
                }
                a.scroll = 0;
                a.nav_dirty = false;
                Ok(true)
            }),
            WM_COMMAND if lp != 0 && wp >> 16 == EN_KILLFOCUS as usize => {
                event(|a| {
                    if a.page == Page::Controls && a.dialog.is_none() && a.nav_dirty {
                        a.save_numbers()?;
                        return Ok(true);
                    }
                    Ok(false)
                });
            }
            WM_COMMAND if lp != 0 && wp >> 16 == 0 => {
                let id = wp & 0xffff;
                if node(id).is_some_and(|n| n.enabled && kind(n.style) == 0) {
                    PostMessageW(hwnd, CLICK, id, lp);
                }
            }
            CLICK if child(hwnd, wp) == lp as HWND => {
                if let Some(n) = node(wp)
                    && n.enabled
                {
                    dispatch(n.action);
                }
            }
            WM_HSCROLL if lp != 0 => {
                let h = lp as HWND;
                let id = GetDlgCtrlID(h) as usize;
                let value = SendMessageW(h, TBM_GETPOS, 0, 0).clamp(0, 100) as u8;
                let action = node(id).filter(|n| n.enabled).map(|n| n.action);
                if child(hwnd, id) != h {
                    return 0;
                }
                if let Some(Act::ProfileSlider(j, k)) = action {
                    event(|a| a.profile_level(j, k, value));
                } else if let Some(Act::PlanSlider(k)) = action {
                    event(|a| a.plan_level(k, value));
                } else if let Some(Act::Slider(k)) = action {
                    CURRENT.with_borrow_mut(|s| s.nodes[id - 1].style = Style::Slider(Some(value)));
                    InvalidateRect(h, null(), 0);
                    InvalidateRect(hwnd, null(), 0);
                    if wp & 0xffff == 8 {
                        event(|a| {
                            a.set_level(k, value)?;
                            Ok(false)
                        });
                    }
                }
            }
            WM_MOUSEWHEEL => {
                // A moving page can bring a slider under a stationary mouse.
                // Keep the rest of that gesture on the page.
                let scrolling =
                    APP.with_borrow(|app| app.as_ref().is_some_and(|a| a.motion.continues(lp)));
                if scrolling || !wheel_at(hwnd, wp, lp) {
                    scroll::wheel_at_position((wp >> 16) as i16 as i32, lp);
                }
            }
            WM_TIMER if wp == scroll::TIMER => scroll::frame(std::time::Instant::now()),
            WM_SIZE if wp == SIZE_MINIMIZED as usize => scroll::cancel(),
            WM_SHOWWINDOW if wp == 0 => scroll::cancel(),
            WM_SIZE if wp != SIZE_MINIMIZED as usize => event(|_| Ok(true)),
            WM_FONTCHANGE | WM_SETTINGCHANGE => {
                scroll::cancel();
                paint::reset_graphics();
                if wp == SPI_SETWORKAREA as usize {
                    placement::reposition(hwnd, None);
                }
                event(|_| Ok(true));
            }
            WM_NCDESTROY => {
                paint::reset_graphics();
                paint::release_icons();
                scale::forget(hwnd);
                return DefWindowProcW(hwnd, msg, wp, lp);
            }
            WM_DPICHANGED if lp != 0 => {
                scroll::cancel();
                paint::reset_graphics();
                scale::remember(hwnd, (wp & 0xffff) as i32);
                paint::window_icons(hwnd);
                placement::reposition(hwnd, Some(*(lp as *const RECT)));
                // Windows need not send WM_SIZE if only the scale changed.
                event(|_| Ok(true));
            }
            WM_GETMINMAXINFO => {
                let (mut x, mut y) = scale::outer(750, 540, scale::requested(hwnd));
                if !cfg!(test)
                    && let Some(area) =
                        scale::work(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST))
                {
                    x = x.min(area.right - area.left);
                    y = y.min(area.bottom - area.top);
                }
                (*(lp as *mut MINMAXINFO)).ptMinTrackSize = POINT { x, y };
                return 0;
            }
            writes::COMPLETE => event(|a| Ok(a.saves_ready())),
            WM_TIMER if wp == timeline::TIMER => event(|a| Ok(a.flush_values(false))),
            WM_TIMER if wp == 2 => {
                KillTimer(hwnd, 2);
                event(|a| {
                    a.identifying = false;
                    Ok(true)
                })
            }
            WM_TIMER => event(|a| a.timer()),
            REPLY => event(|a| {
                a.drain_replies();
                Ok(true)
            }),
            WM_HOTKEY => event(|a| {
                if a.can_automate() {
                    a.action(Act::Run(wp.saturating_sub(1)))?;
                }
                Ok(true)
            }),
            WHEEL => event(|a| {
                if wp >= controls::GESTURE + 8 && !a.can_automate() {
                    return Ok(false);
                }
                if a.dialog.is_none() {
                    a.wheel(wp, lp)?;
                }
                Ok(false)
            }),
            ICON => event(|a| {
                tray::callback(a, wp, lp as u32)?;
                Ok(true)
            }),
            WM_COPYDATA if APP.with_borrow(|a| a.as_ref().is_some_and(|a| a.tester.is_none())) => {
                return commands_ui::incoming(lp);
            }
            WM_CLOSE => event(|a| {
                if a.dialog.is_some_and(Dialog::is_confirmation) {
                    a.action(Act::Cancel)?;
                    return Ok(true);
                }
                if a.cfg.hide && tray::ready() {
                    a.action(Act::Hide)?;
                } else {
                    a.action(Act::Quit)?;
                }
                Ok(false)
            }),
            FINISH | WM_QUERYENDSESSION => {
                let mut ready = false;
                event(|a| {
                    a.receive();
                    if let Err(k) = a.flush_config() {
                        if IsWindowVisible(hwnd) == 0 && !cfg!(test) {
                            placement::show(hwnd);
                        }
                        return Err(k);
                    }
                    a.store.save_window(hwnd);
                    if msg == WM_QUERYENDSESSION {
                        a.shutdown();
                    }
                    ready = true;
                    Ok(false)
                });
                if msg == WM_QUERYENDSESSION {
                    return ready as isize;
                }
                if ready {
                    DestroyWindow(hwnd);
                }
            }
            WM_DESTROY => {
                KillTimer(hwnd, scroll::TIMER);
                tray::remove(hwnd);
                KillTimer(hwnd, 1);
                PostQuitMessage(0);
            }
            _ if msg != 0 && msg == TASKBAR.get() => event(|_| {
                tray::reset();
                Ok(true)
            }),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        0
    }
}
fn main() {
    let _session = vector::Session::start();
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES,
        });
        let mut args = std::env::args().skip(1).collect::<Vec<_>>();
        if args.iter().any(|a| a == "-pluginUUID") {
            deck::run(&args);
            return;
        }
        let sandbox = args.first().is_some_and(|s| s == "--sandbox");
        if sandbox {
            args.remove(0);
        }
        let read_only = args.first().is_some_and(|v| v == "--read-only");
        if read_only {
            args.remove(0);
        }
        let tester = args.first().is_some_and(|v| v == "--api-test");
        let class_name = if tester && sandbox {
            w!("DDCFlow.RustPreview.ApiDemo")
        } else if tester {
            w!("DDCFlow.RustPreview.ApiTest")
        } else if sandbox {
            w!("DDCFlow.RustPreview.Sandbox")
        } else {
            w!("DDCFlow.RustPreview.v1")
        };
        let other = FindWindowW(class_name, null());
        if !sandbox && (args == ["--check-ddc"] || args == ["--import-settings"]) {
            if !other.is_null() {
                std::process::exit(2)
            }
            std::process::exit(startup::command(&args[0]));
        }
        if !other.is_null() {
            if read_only {
                std::process::exit(2)
            }
            if tester {
                ShowWindow(other, SW_RESTORE);
                SetForegroundWindow(other);
            } else {
                commands_ui::forward(other, &args);
            }
            return;
        }
        let instance = GetModuleHandleW(null());
        let icon = paint::icon(instance);
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            hInstance: instance,
            hIcon: icon,
            lpfnWndProc: Some(procedure),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: class_name,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return;
        }
        let mut store = store::Store::new(sandbox || tester);
        if let Err(key) = store.prepare() {
            let lang = store
                .load(store.windows())
                .map(|cfg| cfg.lang)
                .unwrap_or_else(|_| lang::user_language().into());
            MessageBoxW(
                null_mut(),
                wide(lang::t(&lang, key)).as_ptr(),
                wide(lang::t(&lang, "title")).as_ptr(),
                MB_OK | MB_ICONERROR,
            );
            return;
        }
        let (rect, maximized) = placement::initial(&store);
        // Set the style while still hidden. A tray start must not show a
        // window or lose the normal restore rectangle.
        let style = WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | if maximized { WS_MAXIMIZE } else { 0 };
        let hwnd = CreateWindowExW(
            0,
            class.lpszClassName,
            wide(lang::t("de", "title")).as_ptr(),
            style,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return;
        }
        paint::window_icons(hwnd);
        TASKBAR.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        if !tester {
            tray::init(icon, hwnd);
        }
        let mut a = App::with_store(hwnd, store);
        if tester {
            if let Some(l) = args.get(1).filter(|v| lang::NAMES.contains(&v.as_str())) {
                a.cfg.lang = l.clone();
            }
            if let Some(theme) = args
                .get(2)
                .filter(|v| matches!(v.as_str(), "dark" | "light" | "system"))
            {
                a.cfg.theme = theme.clone();
            }
            a.begin_tester(sandbox);
        }
        a.read_only_start = read_only;
        if args.is_empty() || args == ["--tray"] || args == ["--login"] {
            a.allow_manual();
        }
        a.run_login = args == ["--login"] && a.autostart;
        let start_in_tray = a.run_login || args == ["--tray"];
        if !tester && !start_in_tray {
            a.start_args = args;
        }
        if !tester {
            a.start();
        }
        sync(&mut a);
        let hidden = start_in_tray && tray::ready();
        APP.set(Some(a));
        SetTimer(hwnd, 1, 1000, None);
        if !hidden {
            placement::show(hwnd);
            UpdateWindow(hwnd);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if msg.message == WM_MOUSEWHEEL {
                let root = GetAncestor(WindowFromPoint(msg.pt), GA_ROOT);
                if root == hwnd || popup::is(root) {
                    SendMessageW(root, WM_MOUSEWHEEL, msg.wParam, msg.lParam);
                    continue;
                }
            }
            if popup::key(&msg) {
                continue;
            }
            if matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN)
                && IsChild(hwnd, msg.hwnd) != 0
                && node(GetDlgCtrlID(msg.hwnd) as usize)
                    .is_some_and(|n| n.action == Act::Field(100))
                && APP.with_borrow(|a| {
                    a.as_ref()
                        .is_some_and(|a| matches!(a.dialog, Some(Dialog::Profile(_))))
                })
            {
                let vk = msg.wParam as u16;
                if vk == VK_DELETE || vk == VK_BACK {
                    SetWindowTextW(msg.hwnd, w!(""));
                    continue;
                }
                if !matches!(vk, VK_TAB | VK_ESCAPE | VK_RETURN) {
                    let mut parts = vec![];
                    if GetKeyState(VK_CONTROL as i32) < 0 {
                        parts.push("Ctrl".to_owned());
                    }
                    if GetKeyState(VK_MENU as i32) < 0 {
                        parts.push("Alt".to_owned());
                    }
                    if GetKeyState(VK_SHIFT as i32) < 0 {
                        parts.push("Shift".to_owned());
                    }
                    if !parts.is_empty() && matches!(vk,48..=57|65..=90|VK_F1..=VK_F24) {
                        parts.push(if vk >= VK_F1 {
                            format!("F{}", vk - VK_F1 + 1)
                        } else {
                            (vk as u8 as char).to_string()
                        });
                        SetWindowTextW(msg.hwnd, wide(&parts.join("+")).as_ptr());
                        continue;
                    }
                }
            }
            if msg.message == WM_KEYDOWN && (msg.hwnd == hwnd || IsChild(hwnd, msg.hwnd) != 0) {
                let editing =
                    node(GetDlgCtrlID(msg.hwnd) as usize).is_some_and(|n| n.style == Style::Edit);
                if editing
                    && msg.wParam == b'A' as usize
                    && GetKeyState(VK_CONTROL as i32) < 0
                    && GetKeyState(VK_MENU as i32) >= 0
                {
                    SendMessageW(msg.hwnd, EM_SETSEL, 0, -1);
                    continue;
                }
                let news = APP.with_borrow(|v| {
                    v.as_ref()
                        .is_some_and(|a| a.page == Page::News && a.dialog.is_none())
                });
                if news && msg.wParam == b'F' as usize && GetKeyState(VK_CONTROL as i32) < 0 {
                    event(|a| {
                        a.scroll = 0;
                        Ok(true)
                    });
                    focus_entry(0);
                    continue;
                }
                if APP.with_borrow(|app| app.as_ref().is_some_and(|a| a.program_list.is_some())) {
                    use program_list::Action::*;
                    let key = msg.wParam as u16;
                    let action = match key {
                        VK_ESCAPE => Some(Back),
                        VK_F5 => Some(Refresh),
                        VK_DOWN if editing => Some(Step(1)),
                        VK_UP if editing => Some(Step(-1)),
                        VK_NEXT => Some(Page(1)),
                        VK_PRIOR => Some(Page(-1)),
                        VK_RETURN if editing => Some(Accept),
                        _ => None,
                    };
                    if let Some(action) = action {
                        if !matches!(key, VK_ESCAPE | VK_RETURN) || msg.lParam & (1 << 30) == 0 {
                            dispatch(Act::Programs(action));
                        }
                        continue;
                    }
                }
                if calendar_key(hwnd, msg.hwnd, msg.wParam as u16) {
                    continue;
                }
                match msg.wParam as u16 {
                    VK_TAB => {
                        navigate_tab(hwnd, GetKeyState(VK_SHIFT as i32) < 0);
                        continue;
                    }
                    VK_ESCAPE => {
                        if news {
                            dispatch(Act::ClearHistorySearch);
                            continue;
                        }
                        if let Some(action) = APP.with_borrow(|v| {
                            let a = v.as_ref()?;
                            let dialog = a.dialog?;
                            if let Some(cursor) = a.calendar {
                                if cursor.overview {
                                    return Some(Act::Date(datepick::Action::MonthList));
                                }
                                if cursor.field == 2 {
                                    return Some(Act::Date(datepick::Action::Open(2)));
                                }
                            }
                            Some(match (dialog, a.field(planner::PICKER)) {
                                (Dialog::Schedule(_), "time") => {
                                    Act::Plan(planner::Action::Clock(false))
                                }
                                (Dialog::Schedule(_) | Dialog::Location, "city") => {
                                    Act::Plan(planner::Action::Find)
                                }
                                _ => Act::Cancel,
                            })
                        }) {
                            dispatch(action);
                            continue;
                        }
                    }
                    VK_RETURN
                        if editing
                            && APP.with_borrow(|app| {
                                app.as_ref().is_some_and(|a| {
                                    matches!(a.dialog, Some(Dialog::Schedule(_)))
                                        && a.field(planner::PICKER) == "time"
                                })
                            }) =>
                    {
                        if msg.lParam & (1 << 30) == 0 {
                            dispatch(Act::Plan(planner::Action::Clock(false)));
                        }
                        continue;
                    }
                    VK_RETURN
                        if editing
                            && CURRENT.with_borrow(|s| {
                                s.nodes.iter().any(|n| n.action == Act::Manual)
                            }) =>
                    {
                        if msg.lParam & (1 << 30) == 0 {
                            event(|a| {
                                let valid = commands::code(a.field(0))
                                    .is_some_and(|n| commands::restriction(n).is_none());
                                if valid && !a.busy {
                                    a.action(Act::Manual)?;
                                }
                                Ok(true)
                            });
                        }
                        continue;
                    }
                    VK_RETURN if !editing => {
                        if msg.lParam & (1 << 30) == 0 {
                            SendMessageW(msg.hwnd, BM_CLICK, 0, 0);
                        }
                        continue;
                    }
                    49..=57 if !editing => {
                        event(|a| {
                            if a.page == Page::Home
                                && a.dialog.is_none()
                                && !a.single
                                && msg.wParam - 49 < a.panels.len()
                            {
                                a.action(Act::Select(msg.wParam - 49))?;
                                return Ok(true);
                            }
                            Ok(false)
                        });
                        continue;
                    }
                    VK_NEXT | VK_PRIOR if !editing => {
                        let step = if msg.wParam as u16 == VK_NEXT { 1 } else { -1 };
                        if let Some(mut a) = APP.take() {
                            a.jump(a.scroll + step * 440);
                            APP.set(Some(a));
                        }
                        continue;
                    }
                    _ => {}
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        APP.set(None);
        DeleteObject(FONT.get().0);
        DestroyIcon(icon);
    }
}
