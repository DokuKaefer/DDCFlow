use super::*;
use view::*;
type Box2 = Rect;
use std::collections::HashMap;

// All layout measurements are in logical pixels at 96 DPI. Include the
// actual text (including translations), typeface metrics and wrap width.
type TextKey = (String, i32, i32, i32);
thread_local! {
    static WIDTHS: RefCell<HashMap<TextKey, i32>> = RefCell::default();
    static LINES: RefCell<HashMap<TextKey, Vec<String>>> = RefCell::default();
    static FONTS: RefCell<HashMap<(i32,i32), Font>> = RefCell::default();
    static PAGE: Cell<Option<Buffer>> = const { Cell::new(None) };
    static CONTROL: Cell<Option<Buffer>> = const { Cell::new(None) };
}

fn cached<T: Clone>(
    cache: &'static std::thread::LocalKey<RefCell<HashMap<TextKey, T>>>,
    text: &str,
    metrics: (i32, i32, i32),
    compute: impl FnOnce() -> T,
) -> T {
    if text.len() > 512 {
        return compute();
    }
    let key = (text.to_owned(), metrics.0, metrics.1, metrics.2);
    if let Some(value) = cache.with_borrow(|items| items.get(&key).cloned()) {
        return value;
    }
    let value = compute();
    cache.with_borrow_mut(|items| {
        if items.len() >= 256 {
            items.clear();
        }
        items.insert(key, value.clone());
    });
    value
}

struct Font(HFONT);
impl Drop for Font {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.0);
        }
    }
}
fn font(size: i32, weight: i32) -> HFONT {
    FONTS.with_borrow_mut(|fonts| {
        if let Some(font) = fonts.get(&(size, weight)) {
            return font.0;
        }
        let semi = (500..650).contains(&weight);
        let handle = unsafe {
            CreateFontW(
                -size,
                0,
                0,
                0,
                if semi { 400 } else { weight },
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                if semi {
                    w!("Segoe UI Semibold")
                } else {
                    w!("Segoe UI")
                },
            )
        };
        if !handle.is_null() {
            if fonts.len() >= 64 {
                fonts.clear();
            }
            fonts.insert((size, weight), Font(handle));
        }
        handle
    })
}
pub fn reset_graphics() {
    PAGE.set(None);
    CONTROL.set(None);
    WIDTHS.with_borrow_mut(HashMap::clear);
    LINES.with_borrow_mut(HashMap::clear);
    FONTS.with_borrow_mut(HashMap::clear);
}

// Reuse storage only. Every exposed pixel is repainted with the current
// scene. A nested paint gets its own buffer while the outer DC is in use.
struct Buffer {
    dc: HDC,
    bitmap: HBITMAP,
    original: HGDIOBJ,
    width: i32,
    height: i32,
}
impl Buffer {
    fn new(target: HDC, width: i32, height: i32) -> Option<Self> {
        unsafe {
            let dc = CreateCompatibleDC(target);
            if dc.is_null() {
                return None;
            }
            let bitmap = CreateCompatibleBitmap(target, width, height);
            let original = SelectObject(dc, bitmap);
            if original.is_null() {
                DeleteObject(bitmap);
                DeleteDC(dc);
                return None;
            }
            Some(Self {
                dc,
                bitmap,
                original,
                width,
                height,
            })
        }
    }
}
impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.original);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
// Match the unscaled Segoe UI text used by the layout at 96 DPI.
pub fn label_width(text: &str, size: i32, weight: i32) -> i32 {
    cached(&WIDTHS, text, (size, weight, 0), || {
        measure_font(size, weight, |dc| measure_text(dc, text))
    })
}
fn measure_text(dc: HDC, text: &str) -> i32 {
    let utf = wide(text);
    let mut bounds = SIZE::default();
    unsafe {
        GetTextExtentPoint32W(dc, utf.as_ptr(), (utf.len() - 1) as i32, &mut bounds);
    }
    bounds.cx
}
// Map lower-case matches back to original UTF-8 boundaries before measuring.
pub fn match_spans(text: &str, needle: &str, size: i32, weight: i32) -> Vec<(i32, i32)> {
    if needle.is_empty() {
        return vec![];
    }
    let mut lower = String::new();
    let mut edges = Vec::new();
    for (offset, ch) in text.char_indices() {
        edges.push((lower.len(), offset));
        lower.extend(ch.to_lowercase());
    }
    edges.push((lower.len(), text.len()));
    let boundary = |offset| {
        edges
            .binary_search_by_key(&offset, |v| v.0)
            .ok()
            .map(|pos| edges[pos].1)
    };
    lower
        .match_indices(needle)
        .filter_map(|(i, _)| {
            let x = label_width(&text[..boundary(i)?], size, weight);
            let right = label_width(&text[..boundary(i + needle.len())?], size, weight);
            Some((x, right - x))
        })
        .collect()
}
pub fn lines(text: &str, width: i32) -> Vec<String> {
    styled_lines(text, width, 14, 400)
}
pub fn styled_lines(text: &str, width: i32, size: i32, weight: i32) -> Vec<String> {
    cached(&LINES, text, (size, weight, width), || {
        measure_font(size, weight, |dc| {
            let mut result = Vec::new();
            let mut rest = text.trim();
            while !rest.is_empty() {
                if measure_text(dc, rest) <= width {
                    result.push(rest.to_owned());
                    break;
                }
                let mut last = 0;
                for (at, _) in rest.match_indices(' ') {
                    if measure_text(dc, &rest[..at]) > width {
                        break;
                    }
                    last = at;
                }
                if last == 0 {
                    // Keep even a long, unbroken monitor name legible in a confirmation.
                    last = rest
                        .char_indices()
                        .skip(1)
                        .take_while(|(at, _)| measure_text(dc, &rest[..*at]) <= width)
                        .map(|(at, _)| at)
                        .last()
                        .unwrap_or_else(|| rest.chars().next().unwrap().len_utf8());
                }
                result.push(rest[..last].into());
                rest = rest[last..].trim_start();
            }
            result
        })
    })
}
fn measure_font<T>(size: i32, weight: i32, measure: impl FnOnce(HDC) -> T) -> T {
    // SAFETY: the memory DC is private, with its previous font restored before deletion.
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let font = font(size, weight);
        let prev = SelectObject(dc, font);
        let result = measure(dc);
        SelectObject(dc, prev);

        DeleteDC(dc);
        result
    }
}
fn dimensions(hwnd: HWND) -> (i32, i32, i32) {
    unsafe {
        let mut r = RECT::default();
        GetClientRect(hwnd, &mut r);
        (r.right, r.bottom, scale::window(hwnd))
    }
}
pub fn bgr(c: u32) -> u32 {
    (c & 255) << 16 | (c & 0xff00) | c >> 16
}
pub fn blend(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let part = |shift: u32| {
        (((a >> shift) & 255) as f32 * (1. - t) + ((b >> shift) & 255) as f32 * t) as u32
    };
    part(16) << 16 | part(8) << 8 | part(0)
}

struct Canvas {
    dc: HDC,
    w: i32,
    h: i32,
    dpi: i32,
}
impl Canvas {
    fn layer(&self) -> vector::Layer {
        vector::Layer::new(self.dc, self.dpi)
    }
    fn rect(&self, b: Box2, r: i32, fill: u32, stroke: u32) {
        let (x, y, w, h) = b;
        if w <= 0 || h <= 0 {
            return;
        }
        if r == 0 || w <= 2 || h <= 2 {
            unsafe {
                SetDCBrushColor(self.dc, bgr(fill));
                FillRect(
                    self.dc,
                    &RECT {
                        left: x,
                        top: y,
                        right: x + w,
                        bottom: y + h,
                    },
                    GetStockObject(DC_BRUSH),
                );
            }
        } else {
            let end = if fill == 0x0d827c {
                Some(0x06434c)
            } else {
                None
            };
            self.layer().rounded(
                b,
                r,
                Some(if end.is_some() { 0x16aa9b } else { fill }),
                (fill != stroke).then_some(stroke),
                end,
            );
        }
    }
    fn fill(&self, b: Box2, r: i32, c: u32) {
        self.rect(b, r, c, c)
    }
    fn dot(&self, x: i32, y: i32, r: i32, c: u32) {
        self.layer()
            .circle(x as f32 + 0.5, y as f32 + 0.5, r as f32 + 0.5, c)
    }
    fn text(&self, b: Box2, s: &str, size: i32, color: u32, weight: i32, align: u32) {
        self.font(b, s, size, color, weight, align);
    }
    fn glyph(&self, b: Box2, s: &str, size: i32, color: u32) {
        self.layer().icon(b, s, size, color);
    }
    #[allow(clippy::too_many_arguments)]
    fn font(&self, (x, y, w, h): Box2, s: &str, size: i32, color: u32, weight: i32, align: u32) {
        unsafe {
            let font = font(size, weight);
            let prev = SelectObject(self.dc, font);
            SetTextColor(self.dc, bgr(color));
            let mut r = RECT {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            };
            DrawTextW(
                self.dc,
                wide(s).as_ptr(),
                -1,
                &mut r,
                DT_NOPREFIX
                    | DT_END_ELLIPSIS
                    | align
                    | if h >= 34 && (s.contains('\n') || s.chars().count() as i32 * size / 2 > w) {
                        DT_WORDBREAK
                    } else {
                        DT_VCENTER | DT_SINGLELINE
                    },
            );
            SelectObject(self.dc, prev);
        }
    }
    fn frame(&self, b: Box2, r: i32, c: u32) {
        self.layer().rounded(b, r, None, Some(c), None)
    }
    fn back(&self, s: &Scene) {
        self.background(s, 0);
    }
    fn background(&self, s: &Scene, left: i32) {
        let c = s.colors;
        self.fill((left, 0, self.w - left, self.h), 0, c.bg);
        if let Some(under) = &s.under {
            self.backdrop(under);
        }
        for shape in &s.shapes {
            let (x, y, w, h) = shape.bounds();
            if y + h < -1 || y > self.h + 1 || x + w <= left || x >= self.w {
                continue;
            }
            match shape {
                Shape::Panel(r, bg, stroke, radius) => self.rect(*r, *radius, *bg, *stroke),
                Shape::CopyArea(..) => {}
                Shape::Text(r, label, size, weight, color, align) => {
                    self.text(*r, label, *size, *color, *weight, *align)
                }
                Shape::Glyph(r, ch, size, color) => self.glyph(*r, ch, *size, *color),
                Shape::ColorDot(x, y, r, color) => self.dot(*x, *y, *r, *color),
                Shape::Dot(x, y, color) => self.dot(*x, *y, 3, *color),
                Shape::Grid((x, y, w, h)) => {
                    self.rect((*x, *y, *w, *h), 14, c.side, c.edge);
                    for i in (x + 8..x + w - 7).step_by(16) {
                        for j in (y + 8..y + h - 7).step_by(16) {
                            self.fill((i, j, 2, 2), 1, if c.dark { 0x373e49 } else { 0xc5cfdd });
                        }
                    }
                }
                Shape::Level(b, k, percent) => {
                    let number = s.nodes.iter().find_map(|n| match n.style {
                        Style::Slider(v)
                            if n.action == Act::Slider(*k) || n.action == Act::PlanSlider(*k) =>
                        {
                            v
                        }
                        _ => None,
                    });
                    let label = number.map_or_else(
                        || "—".into(),
                        |v| {
                            if *percent {
                                format!("{v} %")
                            } else {
                                v.to_string()
                            }
                        },
                    );
                    self.text(
                        *b,
                        &label,
                        13,
                        c.ink,
                        if *percent { 500 } else { 600 },
                        DT_RIGHT,
                    );
                }
                Shape::Number(b, n, ink) => tray::preview(self.dc, *b, self.dpi, *n, *ink),
                Shape::Mark(b) => {
                    let layer = self.layer();
                    layer.rounded(*b, b.2 * 29 / 128, Some(0x12847c), None, Some(0x045054));
                    layer.icon(*b, "mark", b.2, 0xf4fffe);
                    layer.icon(*b, "mark-arrow", b.2, 0x7cf9cf);
                }
            }
        }
    }
    fn backdrop(&self, s: &Scene) {
        self.back(s);
        unsafe {
            let dc = self.dc;
            for n in &s.nodes {
                let (x, y, w, h) = n.rect;
                if y + h < 0 || y >= self.h {
                    continue;
                }
                let save = SaveDC(dc);
                SetViewportOrgEx(dc, px(x, self.dpi), px(y, self.dpi), null_mut());
                Canvas {
                    dc,
                    w,
                    h,
                    dpi: self.dpi,
                }
                .draw(n, s.colors, null_mut(), usize::MAX);
                RestoreDC(dc, save);
            }
            let w = self.w;
            let h = self.h;
            let (sw, sh) = ((w / 5).max(1), (h / 5).max(1));
            let small = CreateCompatibleDC(dc);
            let bitmap = CreateCompatibleBitmap(dc, sw, sh);
            let old = SelectObject(small, bitmap);
            SetStretchBltMode(small, HALFTONE);
            StretchBlt(small, 0, 0, sw, sh, dc, 0, 0, w, h, SRCCOPY);
            let mode = SetStretchBltMode(dc, HALFTONE);
            StretchBlt(dc, 0, 0, w, h, small, 0, 0, sw, sh, SRCCOPY);
            SetStretchBltMode(dc, mode);
            let shade = CreateSolidBrush(bgr(if s.colors.dark { 0x15181d } else { 0x000000 }));
            FillRect(
                small,
                &RECT {
                    left: 0,
                    top: 0,
                    right: sw,
                    bottom: sh,
                },
                shade,
            );
            DeleteObject(shade);
            GdiAlphaBlend(
                dc,
                0,
                0,
                w,
                h,
                small,
                0,
                0,
                sw,
                sh,
                BLENDFUNCTION {
                    BlendOp: 0,
                    BlendFlags: 0,
                    SourceConstantAlpha: if s.colors.dark { 65 } else { 70 },
                    AlphaFormat: 0,
                },
            );
            SelectObject(small, old);
            DeleteObject(bitmap);
            DeleteDC(small);
        }
    }
    fn tile(&self, n: &Node, c: Colors, chosen: bool, focus: bool, hover: bool) {
        let (w, h) = (self.w, self.h);
        self.fill((0, 0, w, h), 0, c.side);
        let follower = matches!(n.style, Style::Follower);
        let edge = if follower {
            0x799eea
        } else if focus && !chosen {
            c.ink
        } else if chosen || hover {
            c.key
        } else {
            if c.dark { 0x515c70 } else { 0xaebccd }
        };
        let base = if follower {
            0x365398
        } else if chosen {
            0x087e74
        } else if c.dark {
            0x3c4656
        } else {
            0xfafcfe
        };
        let end = if follower {
            0x2d4376
        } else if chosen {
            0x0c525a
        } else if c.dark {
            0x2a303d
        } else {
            0xe2e8ef
        };
        let hover_color = |ink| {
            if hover {
                blend(ink, 0xffffff, 0.06)
            } else {
                ink
            }
        };
        let layer = self.layer();
        let gap = if chosen { 4 } else { 0 };
        if chosen {
            layer.rounded((0, 0, w, h), 11, Some(edge), None, None);
            layer.rounded((2, 2, w - 4, h - 4), 9, Some(c.side), None, None);
        }
        layer.screen(
            (gap, gap, w - 2 * gap, h - 2 * gap),
            hover_color(base),
            hover_color(end),
            if chosen { 0x1c9989 } else { edge },
            chosen,
        );
        drop(layer);
        let mut lines = n.value.lines();
        let number = lines.next().unwrap_or("");
        let name = lines.next().unwrap_or("");
        let port = lines.next().unwrap_or("");
        let ink = if chosen || follower { 0xffffff } else { c.ink };
        let show_label = w > 82 && h > 54 && !name.is_empty();
        let show_input = w > 98 && h > 75 && !port.is_empty();
        let y = (h - 31 - 16 * show_label as i32 - 17 * show_input as i32) / 2;
        self.text(
            (3, y, w - 6, 31),
            number,
            if name.is_empty() { 30 } else { 25 },
            ink,
            600,
            DT_CENTER,
        );
        if show_label {
            self.text((6, y + 30, w - 12, 16), name, 12, ink, 600, DT_CENTER);
        }
        if show_input {
            self.text(
                (6, y + 48, w - 12, 17),
                port,
                12,
                blend(ink, base, 0.12),
                400,
                DT_CENTER,
            );
        }
    }
    fn draw(&self, n: &Node, c: Colors, hwnd: HWND, id: usize) {
        let hover = HOVER.get() == id && n.enabled;
        let focus = !hwnd.is_null()
            && unsafe {
                GetFocus() == hwnd
                    && SendMessageW(hwnd, WM_QUERYUISTATE, 0, 0) & UISF_HIDEFOCUS as isize == 0
            };
        self.draw_control(n, c, hwnd, hover, focus);
    }
    fn draw_control(&self, n: &Node, c: Colors, hwnd: HWND, hover: bool, focus: bool) {
        use Style::*;
        let (w, h) = (self.w, self.h);
        let full = (0, 0, w, h);
        let profile_check = matches!(
            (n.style, n.action),
            (CheckBox(_), Act::Profile(_) | Act::Key(101))
        );
        let base = n.surface;
        self.fill(full, 0, base);
        match n.style {
            ErrorCard => {
                let red = if c.dark { 0xff94a0 } else { 0xb42942 };
                self.rect(full, 12, c.panel, blend(c.edge, red, 0.30));
                let mut lines = n.value.lines();
                self.fill((15, 15, 32, 32), 9, blend(c.panel, red, 0.12));
                self.glyph((21, 21, 20, 20), "triangle-alert", 18, red);
                self.text(
                    (58, 11, w - 98, 24),
                    lines.next().unwrap_or(""),
                    14,
                    c.ink,
                    600,
                    DT_LEFT,
                );
                self.text(
                    (58, 34, w - 76, 42),
                    lines.next().unwrap_or(""),
                    13,
                    c.muted,
                    400,
                    DT_LEFT,
                );
                self.glyph(
                    (54, 75, 18, 24),
                    if h > 108 {
                        "chevron-down"
                    } else {
                        "chevron-right"
                    },
                    14,
                    c.key,
                );
                self.text(
                    (75, 75, w - 90, 24),
                    lines.next().unwrap_or(""),
                    12,
                    c.key,
                    600,
                    DT_LEFT,
                );
                for (i, line) in lines.enumerate() {
                    if let Some((key, value)) = line.split_once("   ") {
                        let y = 100 + i as i32 * 22;
                        self.text((58, y, 155, 22), key, 12, c.muted, 400, DT_LEFT);
                        self.text((216, y, w - 228, 22), value, 12, c.ink, 600, DT_LEFT);
                    }
                }
            }
            Follower => {
                self.tile(n, c, false, focus, hover);
                return;
            }
            Tile(_, chosen) => {
                self.tile(n, c, chosen, focus, hover);
                return;
            }
            Edit => return,
            Static => self.text(full, &n.value, 13, c.ink, 400, DT_LEFT),
            ReleaseNote => {
                let step = update_ui::NOTE_LINE;
                for (i, line) in n.value.lines().enumerate() {
                    self.text((0, i as i32 * step, w, step), line, 14, c.ink, 400, DT_LEFT);
                }
            }
            Slider(v) => {
                let x = 8.5 + (w - 17) as f32 * v.unwrap_or_default() as f32 / 100.;
                let mid = h / 2;
                let color = if v.is_none() || !n.enabled {
                    blend(c.key, c.panel, 0.65)
                } else {
                    c.key
                };
                let l = self.layer();
                l.rounded(
                    (0, mid - 2, w, 5),
                    3,
                    Some(if v.is_some() {
                        c.edge
                    } else {
                        blend(c.edge, c.panel, 0.65)
                    }),
                    None,
                    None,
                );
                l.rounded((0, mid - 2, x.ceil() as i32, 5), 3, Some(color), None, None);
                for (r, ink) in [(8.5, c.edge), (7.5, c.panel), (5.5, color)] {
                    l.circle(x, mid as f32 + 0.5, r, ink);
                }
            }
            Toggle(on) => {
                let bg = if on { c.key } else { 0x8493a6 };
                self.fill((6, h / 2 - 11, 42, 23), 12, bg);
                self.dot(
                    if on { 36 } else { 17 },
                    h / 2,
                    8,
                    if on { c.on } else { 0xffffff },
                );
            }
            Position(on) => {
                self.rect(
                    full,
                    6,
                    if on { c.soft } else { c.side },
                    if on { c.key } else { c.edge },
                );
                self.dot(
                    w / 2,
                    h / 2,
                    if on { 4 } else { 3 },
                    if on { c.key } else { c.muted },
                );
            }
            Swatch(color) => {
                let open = dropdown::opened(hwnd);
                self.rect(
                    full,
                    8,
                    if open || hover { c.soft } else { c.panel },
                    if open || hover { c.key } else { c.edge },
                );
                self.dot(18, h / 2, 8, color);
                self.text(
                    (32, 0, w - 36, h),
                    &n.value,
                    13,
                    if open { c.key } else { c.ink },
                    600,
                    DT_LEFT,
                );
            }
            Program(active) => {
                let col = if active || hover { c.key } else { c.muted };
                if active || hover {
                    self.rect(full, 8, c.soft, if active { c.key } else { c.soft });
                }
                self.fill(
                    (9, h / 2 - 14, 28, 28),
                    7,
                    if active || hover { c.panel } else { c.side },
                );
                self.glyph((9, 0, 28, h), n.icon, 16, col);
                self.text((48, 0, w - 207, h), &n.value, 14, c.ink, 600, DT_LEFT);
                self.text((w - 156, 0, 122, h), &n.cue, 12, col, 500, DT_RIGHT);
                self.glyph((w - 28, 0, 20, h), "chevron-right", 14, col);
            }
            DayTile(cell) => {
                let mut fg = if cell.outside { c.muted } else { c.ink };
                if cell.inside {
                    self.fill((0, 2, w, h - 4), 0, c.soft);
                    fg = c.key;
                }
                if cell.edge {
                    self.fill((2, 1, w - 4, h - 2), 7, c.key);
                    fg = c.on;
                } else if hover || cell.today {
                    self.rect(
                        (2, 1, w - 4, h - 2),
                        7,
                        c.soft,
                        if cell.today { c.key } else { c.edge },
                    );
                    fg = c.key;
                }
                if !n.enabled && !cell.edge && !cell.inside {
                    fg = blend(fg, base, 0.54);
                }
                self.text(
                    full,
                    &n.value,
                    13,
                    fg,
                    if cell.edge || cell.today { 650 } else { 500 },
                    DT_CENTER,
                );
                if cell.today {
                    self.fill((w / 2 - 5, h - 6, 10, 2), 1, fg);
                }
            }
            ClockPart => {
                self.rect(
                    full,
                    8,
                    if hover { c.soft } else { c.side },
                    if hover { c.key } else { c.edge },
                );
                self.text((8, 0, w - 34, h), &n.value, 14, c.ink, 600, DT_CENTER);
                self.glyph((w - 26, 0, 20, h), "clock", 15, c.key);
            }
            CheckBox(on) => {
                let x = if profile_check { 4 } else { 2 };
                self.rect(
                    (x, h / 2 - 7, 14, 14),
                    2,
                    if on { c.key } else { c.side },
                    if on { c.key } else { c.muted },
                );
                if on {
                    self.glyph((x, h / 2 - 7, 14, 14), "check", 14, c.on);
                }
                self.text((24, 0, w - 24, h), &n.value, 13, c.ink, 500, DT_LEFT);
            }
            Section(on) => {
                let fg = if on { c.key } else { c.muted };
                self.glyph((0, 0, 20, h - 4), n.icon, 16, fg);
                self.text((25, 0, w - 25, h - 3), &n.value, 13, fg, 600, DT_LEFT);
                if on {
                    self.fill((0, h - 3, w, 3), 0, c.key);
                }
            }
            Device(on) => {
                let fg = if on { c.key } else { c.muted };
                if on || hover {
                    self.rect(full, 7, c.soft, if on { c.key } else { c.soft });
                }
                let (num, name) = n.value.split_once("   ").unwrap_or(("", n.value.as_str()));
                let left = ((w - name.chars().count() as i32 * 7 - 27) / 2).max(3);
                self.frame((left, h / 2 - 8, 19, 16), 3, fg);
                self.text((left, h / 2 - 8, 19, 16), num, 11, fg, 500, DT_CENTER);
                self.text(
                    (left + 24, 0, w - left - 27, h),
                    name,
                    12,
                    if on { fg } else { c.ink },
                    600,
                    DT_LEFT,
                );
            }
            Brand => self.text(full, &n.value, 16, c.ink, 680, DT_LEFT),
            ScheduleBar => {
                self.fill(full, 8, c.soft);
                self.glyph((8, 0, 20, h), n.icon, 15, c.key);
                self.text((34, 0, w - 37, h), &n.value, 12, c.key, 600, DT_LEFT);
            }
            Link => {
                self.glyph((0, 0, 20, h), n.icon, 15, c.key);
                self.text((24, 0, w - 25, h), &n.value, 12, c.key, 600, DT_LEFT);
            }
            Release(installed, expanded) => {
                let mut lines = n.value.lines();
                let version = lines.next().unwrap_or_default();
                let date = lines.next().unwrap_or_default();
                let title = lines.next().unwrap_or_default();
                let label = lines.next().unwrap_or_default();
                let accent = if installed {
                    blend(c.edge, c.key, 0.36)
                } else {
                    c.edge
                };
                let start = if hover {
                    blend(c.panel, c.ink, 0.045)
                } else {
                    c.panel
                };
                self.layer().rounded(
                    (0, 0, w, if expanded { h + 15 } else { h }),
                    14,
                    Some(start),
                    Some(accent),
                    installed.then_some(c.soft),
                );
                let y = if installed { 21 } else { 15 };
                let vw = label_width(version, 13, 600) + 4;
                let highlight = |x, top, text: &str, size, weight| {
                    for (dx, span) in match_spans(text, &n.cue, size, weight) {
                        self.fill(
                            (x + dx - 1, top, span + 2, size + 6),
                            3,
                            blend(c.panel, c.key, 0.28),
                        );
                    }
                };
                highlight(23, y + 1, version, 13, 600);
                self.text((23, y, vw, 22), version, 13, c.ink, 600, DT_LEFT);
                let mut x = 28 + vw;
                if installed {
                    let width = label_width(label, 12, 600) + 33;
                    self.fill(
                        (x, y, width, 21),
                        11,
                        if c.dark { 0x154644 } else { 0xd3f4ea },
                    );
                    self.glyph((x + 5, y, 17, 21), "check", 13, c.key);
                    self.text((x + 25, y, width - 26, 21), label, 12, c.key, 600, DT_LEFT);
                    x += width + 12;
                }
                let art = installed && w >= 735;
                let end = if art { w - 211 } else { w - 60 };
                highlight(x, y + 2, date, 12, 400);
                highlight(
                    23,
                    y + if installed { 27 } else { 29 },
                    title,
                    if installed { 20 } else { 16 },
                    600,
                );
                self.text((x, y, end - x, 22), date, 12, c.muted, 400, DT_LEFT);
                self.text(
                    (23, y + 24, end - 24, 33),
                    title,
                    if installed { 20 } else { 16 },
                    c.ink,
                    600,
                    DT_LEFT,
                );
                if art {
                    self.layer().update_art(w - 149, h / 2, c);
                }
                self.glyph(
                    (w - 48, 0, 29, h),
                    if expanded {
                        "chevron-up"
                    } else {
                        "chevron-down"
                    },
                    16,
                    c.muted,
                );
            }
            History(active) => {
                if active || hover {
                    self.fill(full, 8, if active { c.soft } else { c.panel });
                }
                let ink = if active || n.icon == "bell" {
                    c.key
                } else {
                    c.muted
                };
                let mut lines = n.value.lines();
                self.glyph((7, 0, 22, h), n.icon, 16, ink);
                self.text(
                    (36, 3, w - 47, 21),
                    lines.next().unwrap_or(""),
                    13,
                    if active { c.key } else { c.ink },
                    550,
                    DT_LEFT,
                );
                self.text(
                    (36, 22, w - 40, 19),
                    lines.next().unwrap_or(""),
                    12,
                    ink,
                    400,
                    DT_LEFT,
                );
                self.glyph((w - 23, 0, 21, h), "chevron-right", 11, ink);
            }
            Nav(active) => {
                let fg = if active { c.key } else { c.muted };
                if hover || active {
                    self.fill(full, 8, if active { c.soft } else { c.panel });
                }
                let (start, size) = if w < 150 { (34, 13) } else { (44, 14) };
                self.glyph(
                    (start - 33 + (if w < 150 { 4 } else { 0 }), 0, 24, h),
                    n.icon,
                    17,
                    fg,
                );
                self.text(
                    (start, 0, w - start - 2, h),
                    &n.value,
                    size,
                    fg,
                    if active { 640 } else { 560 },
                    DT_LEFT,
                );
            }
            _ => {
                let (fill, stroke, mut fg) = match n.style {
                    Flat => (base, base, c.key),
                    Danger if c.dark => (0xff9191, 0xff9191, 0x391418),
                    Danger => (0xaf3038, 0xaf3038, 0xffffff),
                    Muted if n.action == Act::Remove => {
                        (base, base, if c.dark { 0xff9191 } else { 0x9b2828 })
                    }
                    Muted => (base, base, c.muted),
                    Primary if !n.enabled => {
                        let tone = blend(c.key, c.panel, 0.54);
                        (tone, tone, c.on)
                    }
                    Primary => (c.key, c.key, c.on),
                    Star(true) => (c.panel, c.panel, 0xe6af4a),
                    Icon if n.icon == "trash-2" => {
                        (base, base, if c.dark { 0xff9191 } else { 0x9b2828 })
                    }
                    Icon | Star(false) => (c.panel, c.panel, c.muted),
                    Tab(true) => (c.soft, c.key, c.key),
                    Drop if base == c.panel && (n.action != Act::Choose || self.h == 36) => {
                        (if c.dark { 0x15181d } else { 0xf6f8fa }, c.edge, c.ink)
                    }
                    _ => (c.panel, c.edge, c.ink),
                };
                if !n.enabled {
                    fg = blend(fg, c.panel, 0.5)
                }
                self.rect(
                    full,
                    8,
                    if hover {
                        blend(fill, c.ink, 0.055)
                    } else {
                        fill
                    },
                    if hover { c.key } else { stroke },
                );
                if n.style == Drop {
                    self.text(
                        (12, 0, w - 41, h),
                        &n.value,
                        if h < 37 { 13 } else { 14 },
                        fg,
                        400,
                        DT_LEFT,
                    );
                    let open = dropdown::opened(hwnd);
                    self.glyph(
                        (w - 34, 0, 26, h),
                        if open { "chevron-up" } else { "chevron-down" },
                        18,
                        if open { c.key } else { c.muted },
                    );
                    if open {
                        self.frame(full, 8, c.key);
                    }
                } else if n.icon == "arrow-up-right" && matches!(n.action, Act::Nav(Page::Profiles))
                {
                    self.text((0, 0, w - 20, h), &n.value, 12, fg, 600, DT_RIGHT);
                    self.glyph((w - 19, 0, 15, h), n.icon, 13, fg);
                } else if matches!(n.action, Act::Shortcut(_)) {
                    self.glyph((5, 0, 17, h), n.icon, 14, fg);
                    self.text((28, 0, w - 32, h), &n.value, 13, fg, 550, DT_LEFT);
                } else if n.icon == "chevron-right" && matches!(n.action, Act::Run(_)) {
                    self.text((5, 0, w - 29, h), &n.value, 13, fg, 550, DT_CENTER);
                    self.glyph((w - 31, 0, 20, h), n.icon, 15, fg);
                } else if n.value.is_empty() {
                    self.glyph(
                        full,
                        if n.style == Star(true) && n.icon == "star" {
                            "star-filled"
                        } else {
                            n.icon
                        },
                        16,
                        fg,
                    );
                } else {
                    let indent = if n.icon.is_empty() {
                        0
                    } else {
                        let shift = ((w - 24 - n.value.chars().count() as i32 * 7) / 2).max(5);
                        self.glyph((shift, 0, 17, h), n.icon, 15, fg);
                        23
                    };
                    self.text((indent, 0, w - indent, h), &n.value, 13, fg, 550, DT_CENTER);
                }
            }
        }
        if focus {
            if profile_check {
                self.frame((1, h / 2 - 10, 20, 20), 5, c.key);
            } else {
                self.frame((1, 1, w - 2, h - 2), 7, c.key);
            }
        }
    }
}
pub fn render(hwnd: HWND, id: usize) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let target = BeginPaint(hwnd, &mut ps);
        render_into(hwnd, id, target);
        EndPaint(hwnd, &ps);
    }
}
pub(crate) fn render_into(hwnd: HWND, id: usize, target: HDC) {
    unsafe {
        let (w, h, dpi) = dimensions(hwnd);
        if w > 0 && h > 0 {
            let slot = if id == 0 { &PAGE } else { &CONTROL };
            let cached = slot.take();
            let (bw, bh) = match &cached {
                Some(b) if id != 0 => (b.width.max(w), b.height.max(h)),
                _ => (w, h),
            };
            let Some(buffer) = cached
                .filter(|b| b.width == bw && b.height == bh)
                .or_else(|| Buffer::new(target, bw, bh))
            else {
                return;
            };
            let dc = buffer.dc;
            let state = SaveDC(dc);
            if state == 0 {
                return;
            }
            let mut dirty = RECT::default();
            GetClipBox(target, &mut dirty);
            // Cover the last pixel even when the scaled DIP edges round in
            // opposite directions. A child shares the panel's corner color.
            let surface = if dropdown::is(hwnd) {
                &dropdown::VIEW
            } else if prompt::is(if id == 0 { hwnd } else { GetParent(hwnd) }) {
                &prompt::VIEW
            } else if popup::is(if id == 0 { hwnd } else { GetParent(hwnd) }) {
                &popup::VIEW
            } else {
                &CURRENT
            };
            let (base, left) = surface.with_borrow(|s| {
                if id == 0 {
                    (
                        s.colors.bg,
                        if dirty.left >= px(s.side, dpi) {
                            s.side
                        } else {
                            0
                        },
                    )
                } else {
                    (s.nodes.get(id - 1).map_or(s.colors.bg, |n| n.surface), 0)
                }
            });
            let start = px(left, dpi);
            SetDCBrushColor(dc, bgr(base));
            FillRect(
                dc,
                &RECT {
                    left: start,
                    right: w,
                    bottom: h,
                    ..Default::default()
                },
                GetStockObject(DC_BRUSH),
            );
            SetMapMode(dc, MM_ANISOTROPIC);
            SetWindowExtEx(dc, 96, 96, null_mut());
            SetViewportExtEx(dc, dpi, dpi, null_mut());
            SetBkMode(dc, TRANSPARENT as i32);
            SelectObject(dc, GetStockObject(DC_BRUSH));
            SelectObject(dc, GetStockObject(DC_PEN));
            let canvas = Canvas {
                dc,
                w: scale::logical(w, dpi),
                h: scale::logical(h, dpi),
                dpi,
            };
            surface.with_borrow(|scene| {
                if id == 0 {
                    canvas.background(scene, left)
                } else if let Some(node) = scene.nodes.get(id - 1) {
                    canvas.draw(node, scene.colors, hwnd, id)
                }
            });
            SetMapMode(dc, MM_TEXT);
            BitBlt(target, start, 0, w - start, h, dc, start, 0, SRCCOPY);
            RestoreDC(dc, state);
            slot.set(Some(buffer));
        }
    }
}

thread_local! {
    static WINDOW_ICONS: Cell<[HICON;2]>=const{Cell::new([null_mut();2])};
}
pub fn release_icons() {
    for icon in WINDOW_ICONS.replace([null_mut(); 2]) {
        if !icon.is_null() {
            unsafe {
                DestroyIcon(icon);
            }
        }
    }
}
pub fn window_icons(hwnd: HWND) {
    let mut icons = WINDOW_ICONS.get();
    let dpi = scale::requested(hwnd) as u32;
    // LoadImage without LR_SHARED returns owned icons. The class icon is
    // independent and remains valid for the notification area.
    unsafe {
        let instance = GetModuleHandleW(null());
        for (i, (kind, metric)) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)]
            .into_iter()
            .enumerate()
        {
            let size = GetSystemMetricsForDpi(metric, dpi);
            let image = LoadImageW(
                instance,
                std::ptr::without_provenance(1),
                IMAGE_ICON,
                size,
                size,
                0,
            );
            if !image.is_null() {
                SendMessageW(hwnd, WM_SETICON, kind as usize, image as isize);
                if !icons[i].is_null() {
                    DestroyIcon(icons[i]);
                }
                icons[i] = image;
            }
        }
    }
    WINDOW_ICONS.set(icons);
}
pub fn icon(instance: HINSTANCE) -> HICON {
    let resource = unsafe {
        LoadImageW(
            instance,
            std::ptr::without_provenance(1),
            IMAGE_ICON,
            32,
            32,
            0,
        )
    };
    if !resource.is_null() {
        return resource;
    }
    let mut image = [0u32; 32 * 32];
    for y in 0..32i32 {
        for x in 0..32i32 {
            let corner = (6 - x.min(31 - x)).max(0).pow(2) + (6 - y.min(31 - y)).max(0).pow(2);
            if corner > 36 {
                continue;
            }
            let white = ((5..=26).contains(&x)
                && (7..=21).contains(&y)
                && (!(7..=24).contains(&x) || !(9..=19).contains(&y)))
                || ((15..=16).contains(&x) && (22..=24).contains(&y))
                || ((10..=21).contains(&x) && (24..=25).contains(&y))
                || ((10..=20).contains(&x) && (13..=14).contains(&y))
                || ((x + (y - 14).abs() - 20).abs() < 2 && (10..=18).contains(&y));
            image[((31 - y) * 32 + x) as usize] = if white { 0xffffffff } else { 0xff0a8178 };
        }
    }
    unsafe {
        CreateIcon(
            instance,
            32,
            32,
            1,
            32,
            [0; 128].as_ptr(),
            image.as_ptr().cast(),
        )
    }
}

#[cfg(test)]
fn snapshot(scene: &Scene, width: i32, name: &str) {
    save_frame(scene, width, name, null_mut(), None);
}
#[cfg(test)]
pub fn window_frame(hwnd: HWND, name: &str) {
    if std::env::var_os("DDCFLOW_VIEWS").is_none() {
        return;
    }
    let (width, _, _) = dimensions(hwnd);
    CURRENT.with_borrow(|s| save_frame(s, width, name, hwnd, None));
}
#[cfg(test)]
fn save_frame(scene: &Scene, width: i32, name: &str, hwnd: HWND, focus: Option<Act>) {
    use std::fs;
    let height = if hwnd.is_null() {
        scene.h
    } else {
        dimensions(hwnd).1
    };
    let pixels = (width * height * 4) as usize;
    let mut bmp = Vec::with_capacity(pixels + 54);
    bmp.extend(b"BM");
    bmp.extend(((pixels + 54) as u32).to_le_bytes());
    bmp.extend([0; 4]);
    for n in [
        54,
        40,
        width,
        -height,
        0x200001,
        0,
        pixels as i32,
        0,
        0,
        0,
        0,
    ] {
        bmp.extend(n.to_le_bytes());
    }
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let mut ptr = null_mut();
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: 40,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
        assert!(!ptr.is_null());
        let old = SelectObject(dc, bitmap);
        SetBkMode(dc, TRANSPARENT as i32);
        SelectObject(dc, GetStockObject(DC_BRUSH));
        SelectObject(dc, GetStockObject(DC_PEN));
        let cv = Canvas {
            dc,
            w: width,
            h: height,
            dpi: 96,
        };
        if hwnd.is_null() {
            cv.back(scene);
        } else {
            render_into(hwnd, 0, dc);
        }
        for (i, n) in scene.nodes.iter().enumerate() {
            let (x, y, w, h) = n.rect;
            if y + h < 0 || y >= height {
                continue;
            }
            let saved = SaveDC(dc);
            if !hwnd.is_null() {
                let h = child(hwnd, i + 1);
                let mut point = POINT::default();
                MapWindowPoints(h, hwnd, &mut point, 1);
                SetViewportOrgEx(dc, point.x, point.y, null_mut());
                if n.style == Style::Edit {
                    let text = content(h);
                    let (_, _, dpi) = dimensions(h);
                    let control = Canvas {
                        dc,
                        w: width,
                        h: height,
                        dpi,
                    };
                    control.text(
                        (0, 0, px(w, dpi), px(n.rect.3, dpi)),
                        if text.is_empty() { &n.cue } else { &text },
                        px(14, dpi),
                        if text.is_empty() {
                            scene.colors.muted
                        } else {
                            scene.colors.ink
                        },
                        400,
                        if n.right_align { DT_RIGHT } else { DT_LEFT },
                    );
                } else {
                    render_into(h, i + 1, dc);
                }
                RestoreDC(dc, saved);
                continue;
            }
            SetViewportOrgEx(dc, x, y, null_mut());
            IntersectClipRect(dc, 0, 0, w, h);
            let control = Canvas { dc, w, h, dpi: 96 };
            if n.style == Style::Edit {
                let empty = n.value.is_empty();
                control.text(
                    (0, 0, w, h),
                    if empty { &n.cue } else { &n.value },
                    14,
                    if empty {
                        scene.colors.muted
                    } else {
                        scene.colors.ink
                    },
                    400,
                    if n.right_align { DT_RIGHT } else { DT_LEFT },
                );
            } else {
                control.draw_control(n, scene.colors, null_mut(), false, focus == Some(n.action));
            }
            RestoreDC(dc, saved);
        }
        GdiFlush();
        bmp.extend_from_slice(std::slice::from_raw_parts(ptr.cast::<u8>(), pixels));
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
    }
    fs::create_dir_all("out/views").unwrap();
    fs::write(format!("out/views/{name}.bmp"), bmp).unwrap();
}
#[cfg(test)]
const DEMO_IMPORT: &[u8] = br#"<settings ClickMonitorDDC="7.2"><set m_editbuffer0="&quot;Nova 27Q&quot; s HDMI" m_editbuffer15="HDMI" m_editbuffer1="&quot;Vela 24&quot; s DP1" m_editbuffer16="DP" m_editbuffer2="b 10" m_editbuffer17="Test"/></settings>"#;

#[test]
fn render_update_previews() {
    if std::env::var_os("DDCFLOW_UPDATE_VIEWS").is_none() {
        return;
    }
    let _session = vector::Session::start();
    let tmp = tempfile::tempdir().unwrap();
    let mut a = App::new(null_mut(), true);
    a.store = store::Store::isolated(tmp.path());
    let body = include_str!("../docs/RELEASE-0.4.2.md").replace("DDCFlow 0.4.2", "Dieses Update");
    let json =
        serde_json::json!({"tag_name":"v1.2.3", "prerelease":false, "draft":false, "body":body});
    let release =
        monitor_core::updates::parse_response(200, &serde_json::to_vec(&json).unwrap()).unwrap();
    a.updates.state.record(1_800_000_000, Ok(release));
    for (lang, theme, w) in [
        ("de", "dark", 858),
        ("de", "light", 540),
        ("en", "light", 540),
        ("fr", "dark", 540),
        ("es", "light", 540),
    ] {
        a.cfg.theme = theme.into();
        a.cfg.lang = lang.into();
        // Render just the two cards, excluding file locations and device labels.
        for page in [Page::News, Page::Settings] {
            let mut scene = Scene {
                x: 16,
                w,
                colors: Colors::new(a.dark()),
                ..Default::default()
            };
            scene.h = if page == Page::Settings {
                scene.update_settings(&a, 16);
                update_ui::SPACE + 14
            } else {
                scene.update_news(&a, 16)
            };
            snapshot(&scene, w + 32, &format!("update-{page:?}-{lang}-{theme}"));
        }
    }
}

#[test]
fn render_synthetic_views() {
    if std::env::var_os("DDCFLOW_VIEWS").is_none() {
        return;
    }
    let _session = vector::Session::start();
    let mut a = App::new(null_mut(), true);
    a.action(Act::Inspect(None)).unwrap();
    for _ in 0..100 {
        a.receive();
        if a.jobs == 0 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(a.jobs, 0);
    for lang in ["de", "en"] {
        a.cfg.lang = lang.into();
        a.cfg.theme = if lang == "en" { "light" } else { "dark" }.into();
        a.cfg.tray_wheel = true;
        a.cfg.devices.entry("demo-1".into()).or_default().symbols[2] = true;
        snapshot(&dropdown::preview(&a), 280, &format!("{lang}-dropdown"));
        snapshot(
            &dropdown::decorated_preview(&a, true),
            164,
            &format!("{lang}-palette"),
        );
        snapshot(
            &dropdown::decorated_preview(&a, false),
            340,
            &format!("{lang}-targets"),
        );
        a.action(Act::Nav(Page::News)).unwrap();
        a.put(0, if lang == "de" { "Zeit" } else { "time" });
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-search"),
        );
        a.action(Act::ClearHistorySearch).unwrap();
        let mut empty = App::new(null_mut(), true);
        empty.cfg.lang = a.cfg.lang.clone();
        empty.cfg.theme = a.cfg.theme.clone();
        empty.cfg.profiles.clear();
        empty.page = Page::Profiles;
        empty.edit(Dialog::Templates);
        snapshot(
            &Scene::compose(&empty, 1120, 756),
            1120,
            &format!("{lang}-templates"),
        );
        a.cfg.groups.clear();
        a.cfg.sync = None;
        a.cfg.plans.clear();
        a.action(Act::Nav(Page::Home)).unwrap();
        a.problems.push((
            a.current().id.clone(),
            ddc::DdcFailure::Read {
                code: 16,
                attempts: 3,
                reason: ddc::ReadFailure::System { windows: 31 },
            },
            true,
        ));
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-error"),
        );
        a.page = Page::Diagnostics;
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-diagnostic-error"),
        );
        a.page = Page::Home;
        a.problems.clear();
        let mut offline = App::new(null_mut(), true);
        offline.cfg = a.cfg.clone();
        for (i, p) in a.panels.iter().enumerate() {
            offline.cfg.devices.entry(p.id.clone()).or_default().name = a.name(i);
        }
        offline.real = true;
        offline.panels = App::waiting();
        offline.selected = 0;
        for (page, key) in [
            (Page::Home, "offline"),
            (Page::Profiles, "offline-profiles"),
        ] {
            offline.page = page;
            snapshot(
                &Scene::compose(&offline, 1120, 756),
                1120,
                &format!("{lang}-{key}"),
            );
        }
        let question = prompt::scene(
            &a,
            a.t("unlock"),
            &format!("{}\n\n{}", a.t("unlockHint"), a.t("warn")),
        );
        snapshot(&question, 490, &format!("{lang}-confirm"));
        let ops = commands::profile_plan(&a.cfg.profiles[1]);
        let rows = a.switch_rows(&ops);
        snapshot(
            &prompt::switch_scene(
                &a,
                &a.profile_name(&a.cfg.profiles[1]),
                &rows,
                prompt::SwitchReason::Manual,
                0,
                false,
                true,
            ),
            500,
            &format!("{lang}-switch"),
        );
        snapshot(&popup::scene(&a), 430, &format!("{lang}-tray"));
        a.cfg.plans.push(workspace::Schedule {
            name: "Studio".into(),
            time: "17:00".into(),
            days: 127,
            enabled: true,
            profile: "notebook".into(),
            ..Default::default()
        });
        a.cfg.groups.push(workspace::Group {
            id: "screens".into(),
            name: "Studio".into(),
            members: vec!["demo-1".into(), "demo-3".into(), "demo-4".into()],
        });
        a.cfg.sync = Some(("demo-1".into(), "screens".into()));
        snapshot(&popup::scene(&a), 430, &format!("{lang}-tray-schedule"));
        let mut tools = App::new(null_mut(), true);
        tools.cfg = a.cfg.clone();
        tools.page = Page::Auto;
        tools.edit(Dialog::Vacation);
        tools.date_action(datepick::Action::MonthList).unwrap();
        snapshot(
            &Scene::compose(&tools, 1120, 756),
            1120,
            &format!("{lang}-months"),
        );
        tools.date_action(datepick::Action::WholeMonth).unwrap();
        tools.cfg.vacation = tools.vacation_dates().unwrap();
        tools.reset();
        snapshot(
            &Scene::compose(&tools, 1120, 756),
            1120,
            &format!("{lang}-holiday"),
        );
        tools.edit(Dialog::Schedule(0));
        tools.plan_action(planner::Action::Period(0)).unwrap();
        tools.date_action(datepick::Action::Open(2)).unwrap();
        snapshot(
            &Scene::compose(&tools, 1120, 1020),
            1120,
            &format!("{lang}-single-date"),
        );
        tools.edit(Dialog::Rule(0));
        tools.action(Act::PickProgram).unwrap();
        snapshot(
            &Scene::compose(&tools, 1120, 756),
            1120,
            &format!("{lang}-programs"),
        );
        tools.put(program_list::SEARCH, "studio");
        snapshot(
            &Scene::compose(&tools, 1120, 756),
            1120,
            &format!("{lang}-program-search"),
        );
        let mut review = App::new(null_mut(), true);
        review.cfg = a.cfg.clone();
        review.page = Page::Settings;
        review.scroll = 1735;
        review.real = true;
        review.manual = true;
        for (access, manual, unlocked, fixed) in [
            ("direct", true, false, false),
            ("auto", true, true, false),
            ("read-only", false, false, false),
            ("read-launch", false, false, true),
        ] {
            review.manual = manual;
            review.unlocked = unlocked;
            review.read_only_start = fixed;
            snapshot(
                &Scene::compose(&review, 1120, 756),
                1120,
                &format!("{lang}-access-{access}"),
            );
            snapshot(
                &Scene::compose(&review, 750, 540),
                750,
                &format!("{lang}-compact-{access}"),
            );
        }
        review.real = false;
        review.read_only_start = false;
        review.page = Page::Auto;
        review.tab = 1;
        review.scroll = 0;
        for (i, program) in ["studio.exe", "demo.exe"].iter().enumerate() {
            review.cfg.rules.push(workspace::Rule {
                program: program.to_string(),
                enabled: i == 0,
                maximized: i == 1,
                enter: review.cfg.profiles[i].id.clone(),
                leave: if i == 0 {
                    review.cfg.profiles[1].id.clone()
                } else {
                    String::new()
                },
            });
        }
        snapshot(
            &Scene::compose(&review, 1120, 860),
            1120,
            &format!("{lang}-rules"),
        );
        snapshot(
            &Scene::compose(&review, 750, 960),
            750,
            &format!("{lang}-rules-compact"),
        );
        review.action(Act::Nav(Page::History)).unwrap();
        for (i, (field, before, after, source)) in [
            (0, 50, 65, workspace::ChangeSource::Wheel),
            (1, 70, 80, workspace::ChangeSource::Slider),
            (2, 30, 20, workspace::ChangeSource::Profile),
        ]
        .into_iter()
        .enumerate()
        {
            review.cfg.record_change(workspace::ValueChange {
                date: today().0,
                second: 3600 * 11 + 12 * 60 + 31 - i as u32 * 413,
                device: review.panels[i].id.clone(),
                name: review.name(i),
                field,
                before: Some(before),
                after,
                source,
                restored: false,
                run: None,
            });
        }
        review.action(Act::MonitorHistory).unwrap();
        snapshot(
            &Scene::compose(&review, 750, 540),
            750,
            &format!("{lang}-monitor-history"),
        );
        review.action(Act::RestoreValue(0)).unwrap();
        snapshot(
            &Scene::compose(&review, 750, 540),
            750,
            &format!("{lang}-restore-value"),
        );
        review.action(Act::Cancel).unwrap();
        review.action(Act::Nav(Page::History)).unwrap();
        for (i, (name, key, reason, outcome)) in [
            (
                "Studio",
                "planProfile",
                "writeFailed",
                workspace::Outcome::Failed,
            ),
            (
                "Office",
                "onMax",
                "scheduleBusy",
                workspace::Outcome::Skipped,
            ),
            ("Gallery", "", "monitorMissing", workspace::Outcome::Partial),
            ("studio.exe", "onRun", "", workspace::Outcome::Success),
        ]
        .into_iter()
        .enumerate()
        {
            let at = (today().0, 480 + i as u16 * 45);
            let mut item = activity::entry(
                at.clone(),
                key,
                name,
                if key.is_empty() {
                    String::new()
                } else {
                    review.profile_name(&review.cfg.profiles[1])
                },
                if key.is_empty() {
                    [Some(75), Some(25), None]
                } else {
                    [None; 3]
                },
            );
            item.recorded = at;
            item.outcome = outcome;
            item.reason = reason.into();
            review.cfg.record(item);
        }
        snapshot(
            &Scene::compose(&review, 1120, 756),
            1120,
            &format!("{lang}-history"),
        );
        snapshot(
            &Scene::compose(&review, 750, 850),
            750,
            &format!("{lang}-history-compact"),
        );
        let mut agenda = App::new(null_mut(), true);
        agenda.cfg = a.cfg.clone();
        agenda.page = Page::Auto;
        agenda.cfg.plans.push(workspace::Schedule {
            name: "Office".into(),
            time: "08:00".into(),
            levels: [Some(60), None, Some(25)],
            days: 31,
            enabled: true,
            fade: 10,
            ..Default::default()
        });
        agenda.action(Act::Skip(1)).unwrap();
        let mut group = App::new(null_mut(), true);
        group.cfg = a.cfg.clone();
        group.cfg.target = "screens".into();
        group.page = Page::Controls;
        group.tab = 1;
        group.edit(Dialog::Group(0));
        snapshot(
            &Scene::compose(&group, 1120, 900),
            1120,
            &format!("{lang}-bound-group"),
        );
        snapshot(
            &Scene::compose(&agenda, 1120, 756),
            1120,
            &format!("{lang}-agenda"),
        );
        a.action(Act::Nav(Page::Profiles)).unwrap();
        a.action(Act::Xml).unwrap();
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-xml-open"),
        );
        a.preview_xml(DEMO_IMPORT).unwrap();
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-import"),
        );
        a.reset();
        a.action(Act::Nav(Page::Settings)).unwrap();
        a.scroll = 1320;
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-windows"),
        );
        a.scroll = 0;
        a.preview_backup(&serde_json::to_vec(&a.cfg).unwrap())
            .unwrap();
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-backup"),
        );
        a.reset();
        for (page, _, _) in view::PAGES {
            a.action(Act::Nav(page)).unwrap();
            for tab in 0..match page {
                Page::Controls => 4,
                Page::Auto => 2,
                Page::History => 3,
                _ => 1,
            } {
                a.action(Act::Tab(tab)).unwrap();
                let s = Scene::compose(&a, 1120, 756);
                snapshot(&s, 1120, &format!("{lang}-{page:?}-{tab}"));
                if s.bottom > 756 {
                    a.scroll = s.bottom - 718;
                    snapshot(
                        &Scene::compose(&a, 1120, 756),
                        1120,
                        &format!("{lang}-{page:?}-{tab}-end"),
                    );
                    a.scroll = 0;
                }
            }
        }
        a.action(Act::Nav(Page::Diagnostics)).unwrap();
        a.action(Act::Inspect(None)).unwrap();
        while a.jobs > 0 {
            a.receive();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let full = a.info.clone();
        a.progress = Some(engine::ReadStage::Features);
        a.info.codes.clear();
        a.info.values.retain(|n, _| engine::BASICS.contains(n));
        a.busy = true;
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-discovery"),
        );
        a.info = full.clone();
        a.progress = Some(engine::ReadStage::Values(a.info.values.len()));
        a.info
            .values
            .retain(|n, _| matches!(*n, 16 | 18 | 96 | 98 | 192 | 174));
        a.busy = true;
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-progress"),
        );
        a.info = full;
        a.progress = None;
        a.busy = false;
        a.more = true;
        snapshot(
            &Scene::compose(&a, 1120, 900),
            1120,
            &format!("{lang}-readings"),
        );
        a.scroll = 670;
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-codes"),
        );
        a.action(Act::Report).unwrap();
        a.scroll = Scene::compose(&a, 1120, 756).bottom - 718;
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-report"),
        );
        a.scroll = 0;
        a.info.record(98, Err(31));
        a.info.stopped = true;
        snapshot(
            &Scene::compose(&a, 750, 756),
            750,
            &format!("{lang}-interrupted"),
        );
        let mut api = App::new(null_mut(), true);
        api.cfg.lang = a.cfg.lang.clone();
        api.cfg.theme = a.cfg.theme.clone();
        api.begin_tester(true);
        api.test_request(1).unwrap();
        snapshot(
            &Scene::compose(&api, 1120, 756),
            1120,
            &format!("{lang}-api"),
        );
        a.action(Act::Nav(Page::Auto)).unwrap();
        a.edit(Dialog::Schedule(a.cfg.plans.len()));
        snapshot(
            &Scene::compose(&a, 1120, 756),
            1120,
            &format!("{lang}-new-plan"),
        );
        a.plan_action(planner::Action::Clock(false)).unwrap();
        snapshot(
            &Scene::compose(&a, 1120, 930),
            1120,
            &format!("{lang}-time"),
        );
        a.put(planner::PICKER, "");
        a.put(10, -1);
        snapshot(&Scene::compose(&a, 1120, 900), 1120, &format!("{lang}-sun"));
        a.plan_action(planner::Action::Find).unwrap();
        a.put(31, "Mün");
        snapshot(
            &Scene::compose(&a, 1120, 960),
            1120,
            &format!("{lang}-cities"),
        );
        a.reset();
        for (page, d, name) in [
            (Page::Profiles, Dialog::Profile(2), "editor"),
            (Page::Controls, Dialog::Group(0), "group"),
            (Page::Auto, Dialog::Schedule(0), "schedule"),
            (Page::Auto, Dialog::Rule(0), "rule"),
            (Page::Auto, Dialog::Sync, "sync"),
            (Page::Auto, Dialog::Location, "location"),
            (Page::Auto, Dialog::Vacation, "vacation"),
            (Page::Auto, Dialog::Session, "session"),
        ] {
            a.action(Act::Nav(page)).unwrap();
            a.action(Act::Edit(d)).unwrap();
            snapshot(
                &Scene::compose(&a, 1120, 756),
                1120,
                &format!("{lang}-{name}"),
            );
            if name == "editor" {
                let old = a.field(0).to_string();
                a.put(0, "Studio ".repeat(9) + "A");
                a.notify("fieldFull", true);
                a.notice = a.notice.replace("{limit}", "64");
                a.limit_field = Some(0);
                snapshot(
                    &Scene::compose(&a, 1120, 756),
                    1120,
                    &format!("{lang}-name-limit"),
                );
                a.notify("", false);
                a.put(0, old);
                a.action(Act::Remove).unwrap();
                snapshot(
                    &Scene::compose(&a, 1120, 756),
                    1120,
                    &format!("{lang}-delete"),
                );
            }
            a.reset();
        }
    }
}

#[test]
fn render_readme_views() {
    if std::env::var_os("DDCFLOW_README").is_none() {
        return;
    }
    let _session = vector::Session::start();
    for lang in ["de", "en"] {
        for theme in ["light", "dark"] {
            let mut a = App::new(null_mut(), true);
            assert!(a.store.sandbox && !a.real);
            a.cfg.lang = lang.into();
            a.cfg.theme = theme.into();
            let name = |view: &str| format!("readme-{view}-{lang}-{theme}");
            let page = |a: &App, view: &str, height| {
                snapshot(&Scene::compose(a, 1120, height), 1120, &name(view));
            };
            page(&a, "home", 756);
            snapshot(&popup::scene(&a), 430, &name("tray"));

            a.action(Act::Nav(Page::Profiles)).unwrap();
            a.action(Act::Edit(Dialog::Profile(2))).unwrap();
            a.action(Act::Profile(assignments::Action::Expand(3)))
                .unwrap();
            for (k, v) in [100, 80, 50].into_iter().enumerate() {
                a.put(assignments::field(0, k), v);
            }
            a.action(Act::Profile(assignments::Action::Expand(0)))
                .unwrap();
            page(&a, "passive", 1020);
            a.action(Act::Profile(assignments::Action::Expand(0)))
                .unwrap();
            a.action(Act::Profile(assignments::Action::Toggle(3, 0)))
                .unwrap();
            a.action(Act::Profile(assignments::Action::Toggle(3, 2)))
                .unwrap();
            a.profile_level(3, 0, 35).unwrap();
            a.profile_level(3, 2, 0).unwrap();
            let editor = Scene::compose(&a, 1120, 884);
            snapshot(&editor, 1120, &name("editor"));
            save_frame(
                &editor,
                1120,
                &name("focus"),
                null_mut(),
                Some(Act::Profile(assignments::Action::Toggle(3, 0))),
            );
            a.action(Act::Save).unwrap();
            a.cfg.profiles[1].inputs.clear();
            a.cfg.profiles[1]
                .levels
                .insert("demo-2".into(), [Some(20), None, Some(0)]);
            a.notify("", false);
            let example = &mut a.cfg.profiles[0];
            example.inputs.insert("demo-3".into(), Some(17));
            example.inputs.insert("demo-4".into(), Some(17));
            for (num, levels) in [
                (1, [Some(65), None, Some(0)]),
                (2, [Some(100), Some(80), Some(50)]),
                (3, [Some(45), Some(70), None]),
                (4, [None, Some(60), Some(25)]),
            ] {
                example.levels.insert(format!("demo-{num}"), levels);
            }
            page(&a, "cards", 756);
            snapshot(&Scene::compose(&a, 750, 660), 750, &name("compact"));

            let changes = commands::profile_plan(&a.cfg.profiles[2]);
            snapshot(
                &prompt::switch_scene(
                    &a,
                    &a.profile_name(&a.cfg.profiles[2]),
                    &a.switch_rows(&changes),
                    prompt::SwitchReason::Manual,
                    0,
                    false,
                    true,
                ),
                500,
                &name("approval"),
            );
            a.action(Act::CaptureProfile).unwrap();
            a.action(Act::Profile(assignments::Action::Category(1)))
                .unwrap();
            snapshot(&Scene::compose(&a, 750, 540), 750, &name("selection"));
            a.action(Act::Cancel).unwrap();
            a.cfg.profiles = Config::demo().profiles;
            a.reset();
            a.action(Act::Xml).unwrap();
            a.preview_xml(DEMO_IMPORT).unwrap();
            page(&a, "import", 756);
            a.reset();

            a.action(Act::Nav(Page::History)).unwrap();
            a.action(Act::Tab(1)).unwrap();
            for (i, (before, source)) in [
                (50, workspace::ChangeSource::Wheel),
                (70, workspace::ChangeSource::Slider),
                (30, workspace::ChangeSource::MiddleClick),
            ]
            .into_iter()
            .enumerate()
            {
                a.cfg.record_change(workspace::ValueChange {
                    date: "2026-12-26".into(),
                    second: 3600 * 11 + 12 * 60 + 31 - i as u32 * 413,
                    device: a.panels[i].id.clone(),
                    name: a.name(i),
                    field: i,
                    before: Some(before),
                    after: engine::levels(&a.panels[i])[i].unwrap(),
                    source,
                    restored: false,
                    run: None,
                });
            }
            assert_eq!(a.cfg.changes.len(), 3);
            page(&a, "history", 540);

            a.cfg.groups.push(workspace::Group {
                id: "screens".into(),
                name: "Studio".into(),
                members: vec!["demo-1".into(), "demo-3".into(), "demo-4".into()],
            });
            a.cfg.sync = Some(("demo-1".into(), "screens".into()));
            a.action(Act::Nav(Page::Auto)).unwrap();
            a.action(Act::Edit(Dialog::Sync)).unwrap();
            page(&a, "sync", 756);
        }
    }
}

#[test]
fn render_power_previews() {
    if std::env::var_os("DDCFLOW_POWER_VIEWS").is_none() {
        return;
    }
    let _session = vector::Session::start();
    for lang in lang::NAMES {
        let mut a = App::new(null_mut(), true);
        assert!(a.store.sandbox && !a.real);
        a.cfg.lang = lang.into();
        a.cfg.theme = if matches!(lang, "de" | "es") {
            "dark"
        } else {
            "light"
        }
        .into();
        snapshot(
            &dropdown::power_preview(&a, &[]),
            270,
            &format!("power-menu-{lang}"),
        );
        snapshot(
            &Scene::compose(&a, 750, 540),
            750,
            &format!("power-home-{lang}"),
        );
        a.action(Act::Nav(Page::Settings)).unwrap();
        a.action(Act::PowerPermission(0, false, 0)).unwrap();
        a.action(Act::PowerPermission(0, true, 0)).unwrap();
        a.notify("", false);
        a.scroll = i32::MAX;
        snapshot(
            &Scene::compose(&a, 750, 756),
            750,
            &format!("power-settings-{lang}"),
        );
        a.action(Act::Nav(Page::Home)).unwrap();
        a.single = true;
        a.cli(&["1".into(), "power".into(), "off".into()]).unwrap();
        snapshot(
            &Scene::compose(&a, 750, 540),
            750,
            &format!("power-confirm-{lang}"),
        );
        a.action(Act::Cancel).unwrap();
        assert_eq!(a.jobs, 0);
    }
}

#[test]
#[ignore = "isolated timing run"]
fn settings_cost() {
    use std::time::Instant;
    unsafe {
        let _session = vector::Session::start();
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            lpszClassName: w!("DDCFlow.SettingsCost"),
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&class), 0);
        let hwnd = CreateWindowExW(
            0,
            class.lpszClassName,
            null(),
            WS_POPUP | WS_CLIPCHILDREN,
            0,
            0,
            1080,
            700,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        assert!(!hwnd.is_null());
        scale::remember(hwnd, 96);
        let mut a = App::new(hwnd, true);
        a.cfg.theme = "dark".into();
        a.cfg.lang = "de".into();
        a.page = Page::Settings;
        sync(&mut a);
        assert!(a.store.sandbox && !a.real && a.jobs == 0);
        let screen = GetDC(hwnd);
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, 1080, 700);
        let old = SelectObject(dc, bitmap);
        ReleaseDC(hwnd, screen);
        let mut times: [Vec<u128>; 5] = std::array::from_fn(|_| Vec::new());
        use windows_sys::Win32::System::Threading::{
            GR_GDIOBJECTS, GetCurrentProcess, GetGuiResources,
        };
        let objects = || GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS);
        let mut warm = 0;
        let root = store::test_root();
        let files = store::Store::isolated(root.path());
        APP.set(Some(a));
        for cycle in 0..5 {
            if cycle == 1 {
                warm = objects();
            }
            for step in 0..32 {
                let delta = if step < 16 { -120i32 } else { 120 };
                let start = Instant::now();
                SendMessageW(hwnd, WM_MOUSEWHEEL, (delta as u16 as usize) << 16, 0);
                let update = start.elapsed();
                let ids = CURRENT.with_borrow(|s| {
                    s.nodes
                        .iter()
                        .enumerate()
                        .filter(|(_, n)| n.rect.1 < 700 && n.rect.1 + n.rect.3 > 0)
                        .map(|(i, _)| i + 1)
                        .collect::<Vec<_>>()
                });
                let start = Instant::now();
                render_into(hwnd, 0, dc);
                GdiFlush();
                let parent = start.elapsed();
                let start = Instant::now();
                for id in ids {
                    render_into(child(hwnd, id), id, dc);
                }
                GdiFlush();
                let children = start.elapsed();
                let mut a = APP.take().unwrap();
                assert_eq!(a.jobs, 0);
                assert_eq!(a.scroll, 74 * if step < 16 { step + 1 } else { 31 - step });
                let start = Instant::now();
                std::hint::black_box(Scene::compose(&a, 1080, 700));
                let layout = start.elapsed();
                let start = Instant::now();
                a.cfg.hide = !a.cfg.hide;
                files.save(&a.cfg, false).unwrap();
                let save = start.elapsed();
                APP.set(Some(a));
                if cycle > 0 {
                    for (samples, time) in times
                        .iter_mut()
                        .zip([update, parent, children, layout, save])
                    {
                        samples.push(time.as_micros());
                    }
                }
            }
        }
        let a = APP.take().unwrap();
        assert_eq!(files.load(false).unwrap(), a.cfg);
        let mut queued = Vec::new();
        for _ in 0..128 {
            let start = Instant::now();
            a.cfg.check().unwrap();
            files
                .writes
                .borrow_mut()
                .submit(null_mut(), files.file(false), &a.cfg, false)
                .unwrap();
            queued.push(start.elapsed().as_micros());
            files.flush().unwrap();
        }
        queued.sort();
        println!("queue median={}us p95={}us", queued[63], queued[121]);
        println!("GDI warm={warm} final={}", objects());
        assert!(objects() <= warm + 2);
        CURRENT.with_borrow(|s| {
            println!(
                "nodes={} shapes={} limit={}",
                s.nodes.len(),
                s.shapes.len(),
                s.bottom + 38 - s.h
            )
        });
        for (name, mut samples) in ["wheel", "parent", "children", "compose", "disk"]
            .into_iter()
            .zip(times)
        {
            samples.sort();
            println!("{name} median={}us p95={}us", samples[63], samples[121]);
        }
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        DestroyWindow(hwnd);
        UnregisterClassW(class.lpszClassName, instance);
        DeleteObject(FONT.replace((null_mut(), 0)).0);
    }
}
