use super::*;
type Box2 = (i32, i32, i32, i32);
const BG: u32 = 0x13161b;
const PANEL: u32 = 0x1d2128;
const GRID: u32 = 0x191d24;
const EDGE: u32 = 0x333a45;
const FG: u32 = 0xf2f5fa;
const SOFT: u32 = 0xb3bfce;
const CYAN: u32 = 0x56e1ce;
const TEAL: u32 = 0x113e3d;
const AMBER: u32 = 0xffc079;

pub(super) struct Layout {
    w: i32,
    h: i32,
    pad: i32,
    grid: Box2,
    card: i32,
    split: i32,
    profile: i32,
    foot: i32,
}
impl Layout {
    pub(super) fn new(w: i32, h: i32) -> Self {
        let pad = if w < 880 { 18 } else { 28 };
        let card = h - 298;
        let y = if h < 675 { 117 } else { 137 };
        Self {
            w,
            h,
            pad,
            grid: (pad, y, w - pad * 2, card - y - 14),
            card,
            split: (w * 47 / 100).max(385),
            profile: h - 110,
            foot: h - 44,
        }
    }
    pub(super) fn button(&self, id: usize) -> Box2 {
        let Self {
            w,
            pad: p,
            grid: (_, y, _, _),
            card: c,
            split,
            profile: b,
            foot,
            ..
        } = *self;
        let right = w - p;
        let left = p + 22;
        let offset = if w < 880 { 68 } else { 98 };
        match id {
            DE => (right - 233, 17, 40, 32),
            EN => (right - 191, 17, 40, 32),
            TRAY => (right - 136, 16, 136, 34),
            SINGLE => (right - 309, (66 + y) / 2 - 17, 161, 34),
            READ => (right - 138, (66 + y) / 2 - 17, 138, 34),
            DP => (left, c + 104, 118, 39),
            HDMI => (left + 121, c + 104, 82, 39),
            SWITCH => (left + 215, c + 104, split - left - 234, 39),
            50..=52 => (split + 47, c + 22 + 43 * (id - LABEL) as i32, 83, 40),
            STATUS => (p + 19, foot + 1, w - p * 2 - 114, 42),
            20..=22 => (
                split + 131,
                c + 22 + 43 * (id - LEVEL) as i32,
                right - split - 201,
                40,
            ),
            GROUP_DP => (p + offset, b + 9, 188, 38),
            GROUP_HDMI => (p + offset + 197, b + 9, 147, 38),
            SKIP => (p + offset + 348, b + 10, 164, 36),
            SCENARIO => (right - 129, b + 10, 129, 36),
            DETAILS => (right - 86, foot + 5, 86, 33),
            _ => unreachable!(),
        }
    }
}

fn dimensions(hwnd: HWND) -> (i32, i32, i32) {
    unsafe {
        let mut r = RECT::default();
        GetClientRect(hwnd, &mut r);
        (r.right, r.bottom, GetDpiForWindow(hwnd).max(96) as i32)
    }
}
pub fn layout(hwnd: HWND) {
    let (w, h, dpi) = dimensions(hwnd);
    let l = Layout::new(w * 96 / dpi, h * 96 / dpi);
    let (x, y, width, height) = l.grid;
    let (devices, single, detail) = inspect(|s| {
        (
            s.ui.visible().cloned().collect::<Vec<_>>(),
            s.ui.single,
            s.detail.is_some(),
        )
    });
    let bounds = fit(
        &devices.iter().map(|d| d.bounds).collect::<Vec<_>>(),
        width - 32,
        (height - 24).min(if single { 230 } else { 410 }),
    );
    let offset = (height - 24 - (height - 24).min(if single { 230 } else { 410 })) / 2;
    let place = |id, (x, y, w, h): Box2, show: bool| unsafe {
        let control = child(hwnd, id);
        SetWindowPos(
            control,
            null_mut(),
            px(x, dpi),
            px(y, dpi),
            px(w, dpi),
            px(h, dpi),
            SWP_NOZORDER | SWP_NOACTIVATE | if show { SWP_SHOWWINDOW } else { SWP_HIDEWINDOW },
        );
    };
    for &id in IDS {
        if id <= 4 {
            let idx = devices.iter().position(|d| d.id.0 as usize == id);
            if let Some(b) = idx.and_then(|i| bounds.get(i)) {
                place(
                    id,
                    (
                        x + 16 + b.x + 4,
                        y + 12 + b.y + 4 + offset,
                        b.width - 8,
                        b.height - 8,
                    ),
                    true,
                )
            } else {
                place(id, (0, 0, 1, 1), false);
            }
        } else {
            let visible = match id {
                DETAILS => detail,
                GROUP_DP | GROUP_HDMI | SKIP => !single,
                _ => true,
            };
            place(id, l.button(id), visible)
        }
    }
}

fn bgr(c: u32) -> u32 {
    (c & 255) << 16 | (c & 0xff00) | c >> 16
}
fn blend(a: u32, b: u32, t: f32) -> u32 {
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
    fn rect(&self, (x, y, w, h): Box2, r: i32, fill: u32, stroke: u32) {
        unsafe {
            SetDCBrushColor(self.dc, bgr(fill));
            SetDCPenColor(self.dc, bgr(stroke));
            RoundRect(self.dc, x, y, x + w, y + h, r * 2, r * 2);
        }
    }
    fn fill(&self, b: Box2, r: i32, c: u32) {
        self.rect(b, r, c, c)
    }
    fn dot(&self, x: i32, y: i32, r: i32, c: u32) {
        self.fill((x - r, y - r, 2 * r + 1, 2 * r + 1), r, c)
    }
    fn text(&self, b: Box2, s: &str, size: i32, color: u32, weight: i32, align: u32) {
        self.font(b, s, size, color, weight, align, false);
    }
    fn glyph(&self, b: Box2, s: &str, size: i32, color: u32) {
        self.font(b, s, size, color, 400, DT_CENTER, true);
    }
    #[allow(clippy::too_many_arguments)]
    fn font(
        &self,
        (x, y, w, h): Box2,
        s: &str,
        size: i32,
        color: u32,
        weight: i32,
        align: u32,
        symbol: bool,
    ) {
        unsafe {
            let font = CreateFontW(
                -size,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                if symbol {
                    w!("Segoe MDL2 Assets")
                } else {
                    w!("Segoe UI")
                },
            );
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
                DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS | align,
            );
            SelectObject(self.dc, prev);
            DeleteObject(font);
        }
    }
    fn frame(&self, b: Box2, r: i32, c: u32) {
        unsafe {
            let prev = SelectObject(self.dc, GetStockObject(NULL_BRUSH));
            self.rect(b, r, c, c);
            SelectObject(self.dc, prev);
        }
    }
    fn background(&self, s: &State) {
        let l = Layout::new(self.w, self.h);
        let Layout {
            w,
            h,
            pad: p,
            grid,
            card: c,
            split,
            profile: b,
            foot,
        } = l;
        let (x, y, width, height) = grid;
        let t = |key: &str| s.lang.t(key);
        let d = s.ui.current();
        self.fill((0, 0, w, h), 0, BG);
        self.fill((0, 0, w, 66), 0, 0x191d23);
        self.fill((0, 65, w, 1), 0, 0x2a3039);
        self.fill((p, 15, 37, 37), 9, 0x137a73);
        self.frame((p + 6, 23, 25, 17), 3, 0xeafffe);
        self.frame((p + 7, 24, 23, 15), 2, 0xeafffe);
        self.fill((p + 17, 40, 3, 4), 0, FG);
        self.fill((p + 12, 44, 13, 2), 0, FG);
        self.glyph((p + 7, 22, 23, 19), "\u{e72a}", 14, FG);
        self.text((p + 49, 0, 116, 65), t("brand"), 24, FG, 700, DT_LEFT);
        self.rect((p + 173, 19, 114, 28), 14, 0x163433, 0x23504b);
        self.dot(p + 189, 32, 3, CYAN);
        self.text(
            (p + 200, 18, 84, 28),
            t("simulation"),
            14,
            CYAN,
            600,
            DT_LEFT,
        );

        self.text((p, 66, 156, y - 65), t("monitors"), 28, FG, 600, DT_LEFT);
        self.fill((p + 142, (66 + y) / 2 - 12, 28, 25), 8, 0x2a3039);
        self.text(
            (p + 142, (66 + y) / 2 - 13, 28, 25),
            &s.ui.visible().count().to_string(),
            14,
            SOFT,
            600,
            DT_CENTER,
        );
        self.rect(grid, 14, GRID, EDGE);
        for col in (x + 16..x + width - 10).step_by(18) {
            for row in (y + 15..y + height - 10).step_by(18) {
                self.fill((col, row, 2, 2), 1, 0x303743);
            }
        }
        self.rect((p, c, w - p * 2, 168), 14, PANEL, EDGE);
        self.fill((split, c + 22, 1, 124), 0, EDGE);
        let offline = d.status == Scenario::Offline;
        let accent = if offline { AMBER } else { CYAN };
        let left = p + 22;
        self.rect((left, c + 24, 50, 34), 6, TEAL, 0x318e86);
        self.text(
            (left, c + 22, 50, 36),
            &d.id.0.to_string(),
            19,
            accent,
            600,
            DT_CENTER,
        );
        self.fill((left + 23, c + 58, 4, 5), 0, SOFT);
        self.fill((left + 15, c + 63, 20, 2), 0, SOFT);
        let name = format!("{}  ·  {}", t(&format!("pos{}", d.id.0)), t(d.model_key));
        self.text(
            (left + 66, c + 16, split - left - 72, 30),
            &name,
            19,
            FG,
            600,
            DT_LEFT,
        );
        self.text(
            (left + 66, c + 45, 103, 23),
            &format!("{} × {}", d.bounds.width, d.bounds.height),
            14,
            SOFT,
            400,
            DT_LEFT,
        );
        self.dot(left + 177, c + 57, 3, accent);
        self.text(
            (left + 188, c + 45, 144, 23),
            t(if offline { "inactive" } else { "connected" }),
            14,
            accent,
            400,
            DT_LEFT,
        );
        self.text(
            (left, c + 73, split - left - 26, 25),
            t("source"),
            14,
            SOFT,
            500,
            DT_LEFT,
        );
        for (i, symbol) in ["\u{e706}", "\u{e793}", "\u{e767}"].iter().enumerate() {
            let (_, row, _, rh) = l.button(LEVEL + i);
            if i == 1 {
                let x = split + 28;
                let y = row + rh / 2;
                self.dot(x, y, 8, SOFT);
                self.dot(x, y, 7, PANEL);
                for i in -6..=6 {
                    self.fill(
                        (x, y + i, (49.0f32 - (i * i) as f32).sqrt() as i32, 1),
                        0,
                        SOFT,
                    );
                }
            } else {
                self.glyph((split + 15, row, 26, rh), symbol, 17, SOFT);
            }

            self.text(
                (w - p - 68, row, 48, rh),
                &format!("{} %", d.levels[i]),
                14,
                SOFT,
                600,
                DT_RIGHT,
            );
        }
        if !s.ui.single {
            self.text((p, b + 7, 78, 40), t("profiles"), 17, FG, 600, DT_LEFT);
        }
        self.fill((0, foot, w, 1), 0, EDGE);
        let alert = matches!(
            s.status.0,
            "failed" | "incomplete" | "blocked" | "invalid" | "tray_err"
        );
        self.dot(p + 4, foot + 22, 3, if alert { AMBER } else { CYAN });
    }

    fn monitor(&self, s: &State, id: usize, focus: bool) {
        let (w, h) = (self.w, self.h);
        let d = s.ui.devices.iter().find(|d| d.id.0 as usize == id).unwrap();
        let selected = d.id == s.ui.selected;
        let offline = d.status == Scenario::Offline;
        let border = if focus {
            FG
        } else if offline {
            AMBER
        } else if selected {
            CYAN
        } else if s.hover == id {
            0x92abaa
        } else {
            0x505c6e
        };
        let (a, b) = if offline {
            (0x463d3a, 0x2b2c34)
        } else if selected {
            (0x0b817a, 0x0a444b)
        } else {
            (0x374151, 0x242c38)
        };
        let line = if selected { 0x41c8b3 } else { 0x607492 };
        let pw = px(w, self.dpi);
        let ph = px(h, self.dpi);
        let mut pixels = vec![GRID; (pw * ph) as usize];
        let scale = self.dpi as f32 / 96.;
        let radius = 10. * scale;
        let edge = if focus || selected { 2. * scale } else { scale };
        for x in 0..pw {
            let u = x as f32 / pw as f32;
            let xdist = (radius - (x.min(pw - 1 - x) as f32)).max(0.);
            let wave = (u * 4.4 + id as f32 * 0.55).sin() * 0.16 + 0.78;
            for y in 0..ph {
                let v = y as f32 / ph as f32;
                let ydist = (radius - (y.min(ph - 1 - y) as f32)).max(0.);
                let distance = radius - (xdist * xdist + ydist * ydist).sqrt();
                if distance < 0. {
                    continue;
                }
                let base = blend(a, b, 0.22 + 0.60 * v + 0.25 * u);
                let f = (v - wave) * 7.;
                let glow = if f > -0.5 {
                    (1. - ((f + 0.5).fract() - 0.5).abs() * 14.).max(0.) * 0.22
                } else {
                    0.
                };
                let tint = (glow + if v > wave { 0.13 } else { 0. }) * (u - 0.44).abs() * 1.7;
                let fill = blend(base, line, tint);
                let c = blend(fill, border, edge + 0.3 - distance);
                pixels[(y * pw + x) as usize] = blend(GRID, c, distance + 0.35);
            }
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: pw,
                biHeight: -ph,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            StretchDIBits(
                self.dc,
                0,
                0,
                w,
                h,
                0,
                0,
                pw,
                ph,
                pixels.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
        if selected && w > 125 {
            self.dot(w - 19, 18, 9, CYAN);
            self.glyph((w - 28, 9, 19, 19), "\u{e73e}", 12, TEAL);
        }
        let small = h < 94;
        let middle = h / 2;
        let (height, size) = if small { (23, 21) } else { (35, 31) };
        let source = if offline {
            s.lang.t("offline")
        } else {
            s.lang.source(d.source)
        };
        let name = s.lang.t(&format!("pos{id}"));
        if h < 72 {
            self.text(
                (0, 0, w, h / 2 + 5),
                &format!("{id} · {name}"),
                14,
                FG,
                600,
                DT_CENTER,
            );
            self.text((0, h / 2, w, h / 2), source, 12, SOFT, 400, DT_CENTER);
        } else {
            self.text(
                (0, middle - height - 4, w, height),
                &id.to_string(),
                size,
                FG,
                600,
                DT_CENTER,
            );
            self.text(
                (0, middle - 5, w, 21),
                name,
                if small { 14 } else { 16 },
                FG,
                600,
                DT_CENTER,
            );
            self.text(
                (0, middle + 15, w, 19),
                source,
                if small { 12 } else { 14 },
                if offline {
                    AMBER
                } else if selected {
                    0xb9f9ee
                } else {
                    0xc3cfdf
                },
                400,
                DT_CENTER,
            );
        }
    }
    fn widget(&self, s: &State, id: usize, hwnd: HWND) {
        let (w, h) = (self.w, self.h);
        let focus = unsafe { GetFocus() == hwnd };
        if id <= 4 {
            self.monitor(s, id, focus);
            return;
        }
        let full = (0, 0, w, h);
        if id >= LABEL {
            if id == STATUS {
                self.fill(full, 0, BG);
                let warn = matches!(
                    s.status.0,
                    "failed" | "incomplete" | "blocked" | "invalid" | "tray_err"
                );
                self.text(
                    full,
                    &s.status_text(),
                    14,
                    if warn { AMBER } else { SOFT },
                    400,
                    DT_LEFT,
                );
            } else {
                self.fill(full, 0, PANEL);
                self.text(full, &s.label(id), 15, FG, 400, DT_LEFT);
            }
            return;
        }
        let hover = s.hover == id;
        let disabled = unsafe { IsWindowEnabled(hwnd) == 0 };
        let bg = match id {
            DE | EN | TRAY => 0x191d23,
            DP | HDMI | SWITCH | 20..=22 => PANEL,
            _ => BG,
        };
        self.fill(full, 0, bg);
        if (20..=22).contains(&id) {
            let v = s.ui.current().levels[id - LEVEL] as i32;
            let x = 10 + (w - 20) * v / 100;
            let mid = h / 2;
            let fg = if disabled { 0x72808c } else { CYAN };
            self.fill((9, mid - 2, w - 18, 5), 3, 0x434d5b);
            self.fill((9, mid - 2, x - 8, 5), 3, fg);
            self.dot(x, mid, 9, if hover || focus { 0x25736e } else { 0x303f47 });
            self.dot(x, mid, 6, fg);
        } else if id == SKIP {
            self.rect(
                (8, h / 2 - 8, 17, 17),
                4,
                if s.ui.skip_four { CYAN } else { 0x20262e },
                if hover || s.ui.skip_four {
                    CYAN
                } else {
                    0x718094
                },
            );
            if s.ui.skip_four {
                self.glyph((8, h / 2 - 9, 17, 18), "\u{e73e}", 13, TEAL);
            }
            self.text((34, 0, w - 34, h), s.lang.t("skip"), 14, SOFT, 400, DT_LEFT);
        } else {
            let chosen = match id {
                DE => s.lang == Lang::De,
                EN => s.lang == Lang::En,
                DP => s.ui.pending == DisplayPort,
                HDMI => s.ui.pending == Hdmi,
                _ => false,
            };
            let (fill, stroke, fg) = if disabled && !chosen {
                (0x282e36, 0x323944, 0x8390a0)
            } else if id == SWITCH {
                (CYAN, CYAN, 0x082a2c)
            } else if chosen {
                (TEAL, 0x318b81, CYAN)
            } else if id == DETAILS {
                (BG, BG, CYAN)
            } else {
                (0x252b34, 0x3a424e, FG)
            };
            let down = unsafe { SendMessageW(hwnd, BM_GETSTATE, 0, 0) & 4 != 0 };
            let tint = if down {
                0.16
            } else if hover && !disabled {
                0.07
            } else {
                0.
            };
            self.rect(
                full,
                8,
                blend(fill, FG, tint),
                if hover && !disabled { CYAN } else { stroke },
            );
            let label = match id {
                DE => s.lang.t("de").into(),
                EN => s.lang.t("en").into(),
                DP => s.lang.t("dp").into(),
                HDMI => s.lang.t("hdmi").into(),
                _ => s.label(id),
            };
            let icon = match id {
                TRAY => "\u{e896}",
                SINGLE => "\u{e7f4}",
                READ => "\u{e72c}",
                GROUP_DP | GROUP_HDMI => "\u{e8ab}",
                SCENARIO => "\u{e9d9}",
                _ => "",
            };
            let start = if icon.is_empty() {
                0
            } else {
                self.glyph(
                    (9, 0, 23, h),
                    icon,
                    15,
                    if id == GROUP_DP || id == GROUP_HDMI {
                        CYAN
                    } else {
                        SOFT
                    },
                );
                25
            };
            let end = if id == SCENARIO {
                self.glyph((w - 28, 0, 22, h), "\u{e70d}", 11, SOFT);
                22
            } else {
                0
            };
            self.text(
                (start, 0, w - start - end, h),
                &label,
                14,
                fg,
                600,
                DT_CENTER,
            );
        }
        if focus {
            self.frame((1, 1, w - 2, h - 2), 7, FG);
            self.frame((2, 2, w - 4, h - 4), 6, 0xa2e9e9);
        }
    }
}

pub fn render(hwnd: HWND, id: usize) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let target = BeginPaint(hwnd, &mut ps);
        let (w, h, dpi) = dimensions(hwnd);
        if w > 0 && h > 0 {
            let dc = CreateCompatibleDC(target);
            let bitmap = CreateCompatibleBitmap(target, w, h);
            let old = SelectObject(dc, bitmap);
            SetMapMode(dc, MM_ANISOTROPIC);
            SetWindowExtEx(dc, 96, 96, null_mut());
            SetViewportExtEx(dc, dpi, dpi, null_mut());
            SetBkMode(dc, TRANSPARENT as i32);
            SelectObject(dc, GetStockObject(DC_BRUSH));
            SelectObject(dc, GetStockObject(DC_PEN));
            let canvas = Canvas {
                dc,
                w: (w * 96 + dpi - 1) / dpi,
                h: (h * 96 + dpi - 1) / dpi,
                dpi,
            };
            inspect(|s| {
                if id == 0 {
                    canvas.background(s)
                } else {
                    canvas.widget(s, id, hwnd)
                }
            });
            SetMapMode(dc, MM_TEXT);
            BitBlt(target, 0, 0, w, h, dc, 0, 0, SRCCOPY);
            SelectObject(dc, old);
            DeleteObject(bitmap);
            DeleteDC(dc);
        }
        EndPaint(hwnd, &ps);
    }
}

pub fn icon(instance: HINSTANCE) -> HICON {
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
