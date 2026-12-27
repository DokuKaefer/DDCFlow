//! Native picker, anchored to the field and clipped to the current work area.
use super::*;
use view::{Colors, Shape};
thread_local! {
 pub static VIEW:RefCell<Scene>=RefCell::new(Scene::default());
 static WINDOW:Cell<HWND>=const{Cell::new(null_mut())};
 static FIELD:Cell<HWND>=const{Cell::new(null_mut())};
}
pub fn is(h: HWND) -> bool {
    !h.is_null() && h == WINDOW.get()
}
pub fn opened(h: HWND) -> bool {
    !h.is_null() && h == FIELD.get()
}
const ROW: i32 = 34;
const INSET: i32 = 6;
#[derive(Clone, Copy)]
pub enum Decoration {
    Plain,
    CopyAt(POINT),
    Palette(&'static [u32]),
    Headings,
}
struct Choices<'a> {
    decoration: Decoration,
    items: &'a [String],
    blocked: &'a [usize],
    marked: Option<usize>,
    focus: Option<usize>,
    first: usize,
    rows: usize,
    width: i32,
    colors: Colors,
}
impl Choices<'_> {
    fn height(&self) -> i32 {
        self.rows as i32 * ROW + 2 * INSET
    }
    fn hit(&self, p: POINT, dpi: i32) -> Option<usize> {
        if p.x < 0 || p.x >= px(self.width, dpi) || p.y < px(INSET, dpi) {
            return None;
        }
        (0..self.rows)
            .find(|row| p.y < px(INSET + (*row as i32 + 1) * ROW, dpi))
            .map(|row| self.first + row)
            .filter(|i| *i < self.items.len() && !self.blocked.contains(i))
    }
    fn reveal(&mut self) {
        if let Some(i) = self.focus.or(self.marked) {
            if i < self.first {
                self.first = i;
            }
            if i >= self.first + self.rows {
                self.first = i + 1 - self.rows;
            }
        }
    }
    fn select(&mut self, step: i32) {
        let mut i = self.focus.or(self.marked).map_or(
            if step < 0 {
                self.items.len() as i32
            } else {
                -1
            },
            |n| n as i32,
        );
        for _ in 0..self.items.len() {
            i = (i + step).rem_euclid(self.items.len() as i32);
            if !self.blocked.contains(&(i as usize)) {
                self.focus = Some(i as usize);
                self.reveal();
                break;
            }
        }
    }
    fn scene(&self) -> Scene {
        let c = self.colors;
        let w = self.width;
        let h = self.height();
        let mut s = Scene {
            h,
            w,
            colors: c,
            ..Default::default()
        };
        s.shapes
            .push(Shape::Panel((0, 0, w, h), c.panel, c.edge, 11));
        for (i, text) in self
            .items
            .iter()
            .enumerate()
            .skip(self.first)
            .take(self.rows)
        {
            let y = INSET + (i - self.first) as i32 * ROW;
            if matches!(self.decoration, Decoration::Headings) && self.blocked.contains(&i) {
                s.shapes
                    .push(Shape::Panel((7, y + 1, w - 14, ROW - 2), c.side, c.side, 5));
                s.glyph(
                    (13, y, 22, ROW),
                    if self.blocked.first() == Some(&i) && self.blocked.len() > 1 {
                        "layers"
                    } else {
                        "monitor"
                    },
                    c.key,
                );
                s.words((41, y, w - 52, ROW), text, 12, 600, c.key);
                continue;
            }
            let start = match self.decoration {
                Decoration::CopyAt(_) => 43,
                Decoration::Palette(palette) => {
                    s.shapes
                        .push(Shape::ColorDot(26, y + ROW / 2, 9, palette[i]));
                    46
                }
                Decoration::Headings if self.blocked.first().is_some_and(|j| i > *j) => 26,
                _ => 16,
            };
            let checked = Some(i) == self.marked;
            let ink = if self.blocked.contains(&i) {
                c.muted
            } else if checked {
                c.key
            } else {
                c.ink
            };
            if checked || self.focus == Some(i) {
                let fill = if checked {
                    c.soft
                } else if c.dark {
                    0x29363a
                } else {
                    0xe7f4f3
                };
                s.shapes
                    .push(Shape::Panel((6, y, w - 12, ROW), fill, fill, 6));
                if let Decoration::Palette(palette) = self.decoration {
                    s.shapes
                        .push(Shape::ColorDot(26, y + ROW / 2, 9, palette[i]));
                }
            }
            if matches!(self.decoration, Decoration::CopyAt(_)) {
                s.glyph((12, y, 22, ROW), "copy", c.key);
            }
            s.words(
                (start, y, w - start - 33, ROW),
                text,
                13,
                if checked { 600 } else { 400 },
                ink,
            );
            if checked {
                s.glyph((w - 37, y, 22, ROW), "check", c.key);
            }
        }
        if self.rows < self.items.len() {
            let n = self.items.len() as i32;
            let size = ((h - 16) * self.rows as i32 / n).max(15);
            let offset = (h - 16 - size) * self.first as i32 / (n - self.rows as i32);
            s.shapes.push(Shape::Panel(
                (w - 6, 8 + offset, 3, size),
                c.muted,
                c.muted,
                2,
            ));
        }
        s
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe {
        match msg {
            WM_PAINT => {
                paint::render(h, 0);
                0
            }
            WM_NCDESTROY => {
                scale::forget(h);
                DefWindowProcW(h, msg, wp, lp)
            }
            WM_DPICHANGED | WM_DISPLAYCHANGE if is(h) => {
                if GetCapture() == h {
                    ReleaseCapture();
                }
                0
            }
            WM_ERASEBKGND => 1,
            WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
            _ => DefWindowProcW(h, msg, wp, lp),
        }
    }
}
pub fn pick(main: HWND, labels: &[String], blocked: &[usize]) -> Option<usize> {
    decorated(main, labels, blocked, None, Decoration::Plain)
}
pub fn decorated(
    main: HWND,
    labels: &[String],
    blocked: &[usize],
    marked: Option<usize>,
    decoration: Decoration,
) -> Option<usize> {
    if labels.is_empty() || main.is_null() {
        return None;
    }
    unsafe {
        let context = matches!(decoration, Decoration::CopyAt(_));
        let parent = if context {
            main
        } else {
            popup::menu_owner(main)
        };
        let mut field = GetFocus();
        let id = GetDlgCtrlID(field) as usize;
        let current = if popup::is(parent) {
            popup::node_at(id)
        } else {
            node(id)
        };
        let marked = if matches!(decoration, Decoration::Plain) {
            current.and_then(|n| labels.iter().position(|v| *v == n.value))
        } else {
            marked
        };
        let mut anchor = RECT::default();
        if let Decoration::CopyAt(p) = decoration {
            field = null_mut();
            anchor = RECT {
                left: p.x,
                top: p.y,
                right: p.x + px(158, scale::window(parent)),
                bottom: p.y,
            };
        } else if GetParent(field) != parent || GetWindowRect(field, &mut anchor) == 0 {
            field = null_mut();
            let mut p = POINT::default();
            GetCursorPos(&mut p);
            anchor = RECT {
                left: p.x,
                top: p.y,
                right: p.x + 215,
                bottom: p.y,
            };
        }
        let display = MonitorFromRect(&anchor, MONITOR_DEFAULTTONEAREST);
        let r = scale::work(display)?;
        let dpi = if MonitorFromWindow(parent, MONITOR_DEFAULTTONEAREST) == display {
            scale::window(parent)
        } else {
            scale::monitor(display, parent)
        };
        let gap = px(5, dpi);
        let rows = labels.len().min(9);
        let above = anchor.top - r.top - gap;
        let below = r.bottom - anchor.bottom - gap;
        let up = below < px(ROW * rows as i32 + 12, dpi) && above > below;
        let free = (if up { above } else { below }) * 96 / dpi;
        let rows = rows.min(((free - 12) / ROW).max(1) as usize);
        let width = scale::logical(anchor.right - anchor.left, dpi);
        let longest = labels
            .iter()
            .map(|t| {
                paint::label_width(t, 13, 400)
                    + if context || matches!(decoration, Decoration::Palette(_)) {
                        85
                    } else {
                        58
                    }
            })
            .max()
            .unwrap_or(0);
        let mut values = Choices {
            decoration,
            items: labels,
            blocked,
            marked,
            focus: context.then_some(0),
            first: 0,
            rows,
            width: width
                .max(longest.min(440))
                .min((r.right - r.left) * 96 / dpi),
            colors: CURRENT.with_borrow(|s| s.colors),
        };
        values.reveal();
        let w = px(values.width, dpi);
        let h = px(values.height(), dpi);
        let x = anchor.left.min(r.right - w).max(r.left);
        let y = if up {
            anchor.top - gap - h
        } else {
            anchor.bottom + gap
        };
        let instance = GetModuleHandleW(null());
        let cls = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            lpszClassName: w!("DDCFlow.RustPreview.Picker"),
            style: CS_DROPSHADOW,
            ..Default::default()
        };
        RegisterClassW(&cls);
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
            cls.lpszClassName,
            null(),
            WS_POPUP,
            x,
            y,
            w,
            h,
            parent,
            null_mut(),
            instance,
            null(),
        );
        if window.is_null() {
            return None;
        }
        let r = px(22, dpi);
        let region = CreateRoundRectRgn(0, 0, w + 1, h + 1, r, r);
        if SetWindowRgn(window, region, 0) == 0 {
            DeleteObject(region);
        }
        scale::remember(window, dpi);
        WINDOW.set(window);
        FIELD.set(field);
        VIEW.replace(values.scene());
        if !field.is_null() {
            InvalidateRect(field, null(), 0);
            UpdateWindow(field);
        }
        ShowWindow(window, SW_SHOWNOACTIVATE);
        UpdateWindow(window);
        SetCapture(window);
        let mut selected = None;
        let mut pressed = None;
        let mut msg = MSG::default();
        while GetCapture() == window && IsWindow(parent) != 0 {
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
                PostQuitMessage(0);
                break;
            }
            let mut point = msg.pt;
            ScreenToClient(window, &mut point);
            let hit = values.hit(point, dpi);
            match msg.message {
                WM_MOUSEMOVE => {
                    if values.focus == hit {
                        continue;
                    }
                    values.focus = hit;
                }
                WM_MOUSEWHEEL => {
                    let amount = (msg.wParam >> 16) as i16;
                    values.first = (values.first as i32 - amount.signum() as i32 * 3)
                        .clamp(0, (labels.len() - rows) as i32)
                        as usize;
                    values.focus = None;
                }
                WM_LBUTTONDOWN => {
                    if hit.is_none() {
                        break;
                    }
                    pressed = hit;
                }
                WM_LBUTTONUP => {
                    if pressed.is_some() && pressed == hit {
                        selected = hit;
                        break;
                    }
                }
                WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_SYSKEYDOWN | WM_CANCELMODE => break,
                WM_KEYDOWN => match msg.wParam as u16 {
                    VK_ESCAPE | VK_TAB => break,
                    VK_UP => values.select(-1),
                    VK_DOWN => values.select(1),
                    VK_HOME => {
                        values.focus = Some(labels.len() - 1);
                        values.select(1);
                    }
                    VK_END => {
                        values.focus = Some(0);
                        values.select(-1);
                    }
                    VK_RETURN | VK_SPACE => {
                        selected = values.focus.or(marked);
                        break;
                    }
                    _ => {
                        TranslateMessage(&msg);
                    }
                },
                WM_CHAR => {
                    if let Some(ch) = char::from_u32(msg.wParam as u32) {
                        let prefix = ch.to_lowercase().to_string();
                        if let Some(i) = labels.iter().enumerate().position(|(i, l)| {
                            !blocked.contains(&i) && l.to_lowercase().starts_with(&prefix)
                        }) {
                            values.focus = Some(i);
                            values.reveal();
                        }
                    }
                }
                WM_CLOSE | WM_DPICHANGED | WM_DISPLAYCHANGE | WM_QUERYENDSESSION => {
                    DispatchMessageW(&msg);
                    break;
                }
                _ => {
                    DispatchMessageW(&msg);
                    continue;
                }
            }
            VIEW.replace(values.scene());
            InvalidateRect(window, null(), 0);
        }
        if GetCapture() == window {
            ReleaseCapture();
        }
        DestroyWindow(window);
        WINDOW.set(null_mut());
        FIELD.set(null_mut());
        VIEW.replace(Scene::default());
        if !field.is_null() {
            InvalidateRect(field, null(), 0);
        }
        selected.filter(|i| !blocked.contains(i))
    }
}
#[test]
fn keyboard_skips_reserved_entries() {
    let items = vec![String::new(); 13];
    let mut v = Choices {
        decoration: Decoration::Plain,
        items: &items,
        marked: Some(0),
        focus: None,
        first: 0,
        rows: 4,
        width: 240,
        blocked: &[1, 2],
        colors: Colors::new(true),
    };
    v.select(1);
    assert_eq!(v.focus, Some(3));
    v.select(1);
    assert_eq!(v.first, 1);
    v.select(-1);
    v.select(-1);
    assert_eq!(v.focus, Some(0));
}

#[cfg(test)]
pub fn preview(a: &App) -> Scene {
    let labels: Vec<_> = a
        .ports(0)
        .into_iter()
        .map(|n| a.describe(0, n, true))
        .collect();
    Choices {
        decoration: Decoration::Plain,
        items: &labels,
        blocked: &[],
        marked: Some(0),
        focus: Some(1),
        first: 0,
        rows: labels.len(),
        width: 280,
        colors: Colors::new(a.dark()),
    }
    .scene()
}

#[cfg(test)]
pub fn decorated_preview(a: &App, palette: bool) -> Scene {
    let labels = if palette {
        controls::COLORS
            .map(|color| format!("#{color:06X}"))
            .to_vec()
    } else {
        vec![
            a.t("allScreens").into(),
            a.t("groups").into(),
            "Studio".into(),
            a.t("overview").into(),
            a.name(0),
            a.name(1),
        ]
    };
    let menu = Choices {
        decoration: if palette {
            Decoration::Palette(&controls::COLORS)
        } else {
            Decoration::Headings
        },
        items: &labels,
        blocked: if palette { &[] } else { &[1, 3] },
        marked: Some(if palette { 1 } else { 2 }),
        focus: Some(4),
        first: 0,
        rows: labels.len(),
        width: if palette { 164 } else { 340 },
        colors: Colors::new(a.dark()),
    };
    menu.scene()
}

#[test]
fn scaled_picker_uses_the_same_edges_for_paint_and_hit_testing() {
    let items = vec![String::new(); 9];
    let menu = Choices {
        decoration: Decoration::Plain,
        items: &items,
        blocked: &[4],
        marked: None,
        focus: None,
        first: 2,
        rows: 5,
        width: 217,
        colors: Colors::new(true),
    };
    for dpi in [96, 120, 144, 168, 192, 216, 240, 288, 384] {
        let at = |y| menu.hit(POINT { x: 12, y }, dpi);
        assert!(at(px(INSET, dpi) - 1).is_none());
        for row in 0..5 {
            let expected = if row == 2 {
                None
            } else {
                Some(2 + row as usize)
            };
            assert_eq!(at(px(INSET + row * ROW, dpi)), expected);
            assert_eq!(at(px(INSET + (row + 1) * ROW, dpi) - 1), expected);
        }
        assert!(at(px(INSET + 5 * ROW, dpi)).is_none());
    }
}

#[cfg(test)]
pub fn power_preview(a: &App, blocked: &[usize]) -> Scene {
    let labels = a.power_choices();
    let mut v = Choices {
        decoration: Decoration::Plain,
        items: &labels,
        blocked,
        marked: None,
        focus: None,
        first: 0,
        rows: labels.len(),
        width: 270,
        colors: Colors::new(a.dark()),
    };
    v.select(1);
    assert_eq!(v.focus, Some(if blocked.is_empty() { 0 } else { 3 }));
    v.select(1);
    assert_eq!(v.focus, Some(if blocked.is_empty() { 1 } else { 4 }));
    v.scene()
}

#[test]
fn keyboard_skips_locked_power_choices() {
    let mut a = App::new(null_mut(), true);
    for lang in lang::NAMES {
        a.cfg.lang = lang.into();
        for locked in [&[][..], &[0, 1, 2][..]] {
            let _ = power_preview(&a, locked);
        }
    }
    assert_eq!(a.jobs, 0);
}
