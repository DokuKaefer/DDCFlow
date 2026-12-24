//! Device-independent contours. Icon coordinates are hundredths of a unit on a 24-unit grid.
//! Lucide and Feather attribution and terms are in licenses/Lucide.txt.
use super::*;
use std::{collections::BTreeMap, sync::LazyLock};
use windows_sys::Win32::Graphics::GdiPlus::*;
type Figure = Vec<Vec<(f32, f32)>>;
#[cfg(test)]
pub fn has_icon(name: &str) -> bool {
    name.is_empty() || ICONS.contains_key(name)
}
static ICONS: LazyLock<BTreeMap<&str, Figure>> = LazyLock::new(|| {
    include_str!("icons.txt")
        .lines()
        .map(|line| {
            let (name, shape) = line.split_once(' ').unwrap();
            let parts = shape
                .split(';')
                .map(|s| {
                    let values = s
                        .split_ascii_whitespace()
                        .map(|v| v.parse::<i32>().unwrap() as f32 / 100.)
                        .collect::<Vec<_>>();
                    values
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|[x, y]| (*x, *y))
                        .collect()
                })
                .collect();
            (name, parts)
        })
        .collect()
});
pub struct Session(usize);
impl Session {
    pub fn start() -> Self {
        let mut handle = 0;
        let input = GdiplusStartupInput {
            GdiplusVersion: 1,
            SuppressExternalCodecs: 1,
            ..Default::default()
        };
        unsafe {
            GdiplusStartup(&mut handle, &input, null_mut());
        }
        Self(handle)
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe { GdiplusShutdown(self.0) }
        }
    }
}
pub struct Layer {
    g: *mut GpGraphics,
    dc: HDC,
    saved: i32,
}
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            if !self.g.is_null() {
                GdipDeleteGraphics(self.g);
            }
            if self.saved != 0 {
                RestoreDC(self.dc, self.saved);
            }
        }
    }
}
fn rgb(c: u32) -> u32 {
    0xff000000 | c
}
impl Layer {
    pub fn new(dc: HDC, dpi: i32) -> Self {
        unsafe {
            let saved = SaveDC(dc);
            let mut at = POINT::default();
            GetViewportOrgEx(dc, &mut at);
            SetMapMode(dc, MM_TEXT);
            SetViewportOrgEx(dc, 0, 0, null_mut());
            let mut g = null_mut();
            GdipCreateFromHDC(dc, &mut g);
            if !g.is_null() {
                GdipSetPageUnit(g, UnitPixel);
                GdipSetSmoothingMode(g, SmoothingModeAntiAlias8x8);
                GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
                GdipTranslateWorldTransform(g, at.x as f32, at.y as f32, MatrixOrderPrepend);
                GdipScaleWorldTransform(g, dpi as f32 / 96., dpi as f32 / 96., MatrixOrderPrepend);
            }
            Self { g, dc, saved }
        }
    }
    pub fn rounded(
        &self,
        b: view::Rect,
        radius: i32,
        fill: Option<u32>,
        edge: Option<u32>,
        end: Option<u32>,
    ) {
        self.shape(b, radius, fill, edge, end, false);
    }
    pub fn screen(&self, b: view::Rect, start: u32, end: u32, edge: u32, selected: bool) {
        self.shape(b, 8, Some(start), Some(edge), Some(end), selected);
    }
    fn shape(
        &self,
        b: view::Rect,
        radius: i32,
        fill: Option<u32>,
        edge: Option<u32>,
        end: Option<u32>,
        highlight: bool,
    ) {
        let (x, y, w, h) = b;
        if self.g.is_null() || w <= 0 || h <= 0 {
            return;
        }
        let pad = if edge.is_some() { 0.5 } else { 0. };
        let (x, y, w, h) = (
            x as f32 + pad,
            y as f32 + pad,
            w as f32 - 2. * pad,
            h as f32 - 2. * pad,
        );
        let diameter = (radius as f32 * 2. - 2. * pad).min(w).min(h);
        unsafe {
            let mut path = null_mut();
            if GdipCreatePath(FillModeWinding, &mut path) != 0 {
                return;
            }
            if diameter <= 0. {
                GdipAddPathRectangle(path, x, y, w, h);
            } else {
                let right = x + w - diameter;
                let bottom = y + h - diameter;
                for (a, b, angle) in [
                    (x, y, 180.),
                    (right, y, 270.),
                    (right, bottom, 0.),
                    (x, bottom, 90.),
                ] {
                    GdipAddPathArc(path, a, b, diameter, diameter, angle, 90.);
                }
                GdipClosePathFigure(path);
            }
            if let Some(color) = fill {
                let brush = if let Some(other) = end {
                    let bounds = RectF {
                        X: x,
                        Y: y,
                        Width: w,
                        Height: h,
                    };
                    let mut grad = null_mut();
                    GdipCreateLineBrushFromRect(
                        &bounds,
                        rgb(color),
                        rgb(other),
                        LinearGradientModeForwardDiagonal,
                        WrapModeTileFlipXY,
                        &mut grad,
                    );
                    grad.cast::<GpBrush>()
                } else {
                    let mut solid = null_mut();
                    GdipCreateSolidFill(rgb(color), &mut solid);
                    solid.cast::<GpBrush>()
                };
                if !brush.is_null() {
                    GdipFillPath(self.g, brush, path);
                    GdipDeleteBrush(brush);
                }
            }
            if highlight {
                let mut state = 0;
                let mut pen = null_mut();
                if GdipSaveGraphics(self.g, &mut state) == 0 {
                    GdipSetClipPath(self.g, path, CombineModeIntersect);
                    let size = w * 0.49;
                    if GdipCreatePen1(0x1b60d9c4, size * 0.63, UnitWorld, &mut pen) == 0 {
                        GdipDrawEllipse(
                            self.g,
                            pen,
                            x + w * 0.55,
                            y + h * 1.12 - size,
                            2.0 * size,
                            2.0 * size,
                        );
                        GdipDeletePen(pen);
                    }
                    GdipRestoreGraphics(self.g, state);
                }
            }
            if let Some(color) = edge {
                let mut pen = null_mut();
                GdipCreatePen1(rgb(color), 1., UnitWorld, &mut pen);
                if !pen.is_null() {
                    GdipDrawPath(self.g, pen, path);
                    GdipDeletePen(pen);
                }
            }
            GdipDeletePath(path);
        }
    }
    pub fn update_art(&self, x: i32, y: i32, c: view::Colors) {
        if self.g.is_null() {
            return;
        }
        unsafe {
            let mut state = 0;
            if GdipSaveGraphics(self.g, &mut state) != 0 {
                return;
            }
            GdipTranslateWorldTransform(self.g, x as f32, y as f32, MatrixOrderPrepend);
            GdipRotateWorldTransform(self.g, -8., MatrixOrderPrepend);
            let ink = if c.dark { 0x459e97 } else { 0x57aba4 };
            self.rounded((-27, -30, 70, 50), 8, Some(c.soft), Some(ink), None);
            self.rounded((-35, -22, 70, 51), 8, Some(c.panel), Some(c.key), None);
            for (i, len) in [37, 45, 36, 26].into_iter().enumerate() {
                self.rounded((-24, -12 + 9 * i as i32, len, 3), 2, Some(ink), None, None);
            }
            GdipRestoreGraphics(self.g, state);
        }
        self.circle((x + 34) as f32, (y + 18) as f32, 16., c.panel);
        self.circle((x + 34) as f32, (y + 18) as f32, 13.5, c.key);
        self.icon((x + 24, y + 8, 20, 20), "check", 17, c.on);
        for (dx, dy, size) in [(-49, 17, 6), (58, -23, 9)] {
            let mut brush = null_mut();
            unsafe {
                if GdipCreateSolidFill(rgb(c.key), &mut brush) == 0 {
                    let points = [
                        (0, -size),
                        (2, -2),
                        (size, 0),
                        (2, 2),
                        (0, size),
                        (-2, 2),
                        (-size, 0),
                        (-2, -2),
                    ]
                    .map(|(i, j)| PointF {
                        X: (x + dx + i) as f32,
                        Y: (y + dy + j) as f32,
                    });
                    GdipFillPolygon(self.g, brush.cast(), points.as_ptr(), 8, FillModeWinding);
                    GdipDeleteBrush(brush.cast());
                }
            }
        }
    }
    pub fn circle(&self, x: f32, y: f32, r: f32, c: u32) {
        unsafe {
            let mut brush = null_mut();
            if !self.g.is_null() && GdipCreateSolidFill(rgb(c), &mut brush) == 0 {
                GdipFillEllipse(self.g, brush.cast(), x - r, y - r, 2. * r, 2. * r);
                GdipDeleteBrush(brush.cast());
            }
        }
    }
    pub fn icon(&self, (x, y, w, h): view::Rect, key: &str, size: i32, color: u32) {
        let solid = key == "star-filled";
        let key = if solid { "star" } else { key };
        let Some(paths) = ICONS.get(key) else { return };
        let k = size as f32 / 24.;
        let width = if key.starts_with("mark") { 1.69 } else { 1.8 };
        unsafe {
            let mut pen = null_mut();
            if self.g.is_null() || GdipCreatePen1(rgb(color), k * width, UnitWorld, &mut pen) != 0 {
                return;
            }
            GdipSetPenLineCap197819(pen, LineCapRound, LineCapRound, DashCapRound);
            GdipSetPenLineJoin(pen, LineJoinRound);
            for points in paths {
                let p = points
                    .iter()
                    .map(|(a, b)| PointF {
                        X: x as f32 + (w - size) as f32 / 2. + k * a,
                        Y: y as f32 + (h - size) as f32 / 2. + k * b,
                    })
                    .collect::<Vec<_>>();
                if p.len() < 2 {
                    continue;
                }
                if solid {
                    let mut brush = null_mut();
                    if GdipCreateSolidFill(rgb(color), &mut brush) == 0 {
                        GdipFillPolygon(
                            self.g,
                            brush.cast(),
                            p.as_ptr(),
                            p.len() as i32,
                            FillModeWinding,
                        );
                        GdipDeleteBrush(brush.cast());
                    }
                }
                GdipDrawLines(self.g, pen, p.as_ptr(), p.len() as i32);
            }
            GdipDeletePen(pen);
        }
    }
}
#[test]
fn icon_data_is_well_formed() {
    for (_, _, name) in view::PAGES {
        assert!(ICONS.contains_key(name));
    }
    for figure in ICONS.values() {
        assert!(!figure.is_empty());
        assert!(figure.iter().all(|p| p.len() >= 2));
    }
}
