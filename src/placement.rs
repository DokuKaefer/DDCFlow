//! Only the normal outer rectangle and the zoom state survive a restart.
//! Minimized and hidden are transient, including when started in the tray.
use super::*;
use serde::{Deserialize, Serialize};
use std::io::Read;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Saved {
    position: [i32; 2],
    size: [i32; 2],
    dpi: i32,
    maximized: bool,
}

impl Saved {
    fn capture(hwnd: HWND) -> Option<Self> {
        let mut p = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        // SAFETY: hwnd belongs to this thread and p is a full writable placement.
        let monitor = unsafe {
            if GetWindowPlacement(hwnd, &mut p) == 0 {
                return None;
            }
            MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)
        };
        Some(Self::from_placement(
            p,
            scale::info(monitor)?,
            scale::requested(hwnd),
        ))
    }

    fn from_placement(p: WINDOWPLACEMENT, info: MONITORINFO, dpi: i32) -> Self {
        // For a top-level window without WS_EX_TOOLWINDOW Windows reports
        // workspace coordinates. CreateWindowEx expects screen coordinates.
        let r = p.rcNormalPosition;
        Self {
            position: [
                r.left + (info.rcWork.left - info.rcMonitor.left),
                r.top + (info.rcWork.top - info.rcMonitor.top),
            ],
            size: [r.right - r.left, r.bottom - r.top],
            dpi,
            maximized: p.showCmd == SW_SHOWMAXIMIZED as u32
                || (p.showCmd == SW_SHOWMINIMIZED as u32 && p.flags & WPF_RESTORETOMAXIMIZED != 0),
        }
    }

    fn valid(&self) -> bool {
        (48..=960).contains(&self.dpi)
            && self.size.iter().all(|n| (1..=65535).contains(n))
            && self.position.iter().all(|n| (-131072..=131072).contains(n))
    }

    fn read(file: impl Read) -> Option<Self> {
        let mut data = Vec::new();
        file.take(4097).read_to_end(&mut data).ok()?;
        if data.len() > 4096 {
            return None;
        }
        serde_json::from_slice::<Self>(&data)
            .ok()
            .filter(Self::valid)
    }

    fn rect(self, dpi: i32) -> RECT {
        // Scale once from the original pixels to avoid fractional DPI drift.
        let scaled = |n| (n * dpi + self.dpi / 2) / self.dpi;
        let [left, top] = self.position;
        RECT {
            left,
            top,
            right: left + scaled(self.size[0]),
            bottom: top + scaled(self.size[1]),
        }
    }
}

impl store::Store {
    fn load_window(&self) -> Option<Saved> {
        if self.sandbox {
            return None;
        }
        let file = std::fs::File::open(self.dir().join("window.json")).ok()?;
        Saved::read(file)
    }

    pub fn save_window(&self, hwnd: HWND) {
        // A tray-only session has no new placement. Saving is best effort
        // so an unwritable directory can never block closing or signing out.
        if !self.sandbox
            && unsafe { IsWindowVisible(hwnd) } != 0
            && let Some(state) = Saved::capture(hwnd).filter(Saved::valid)
            && let Ok(data) = serde_json::to_vec(&state)
        {
            let _ = store::write(&self.dir().join("window.json"), &data, true);
        }
    }
}

fn fit(area: RECT, dpi: i32, rect: Option<RECT>) -> RECT {
    let (aw, ah) = (area.right - area.left, area.bottom - area.top);
    let (min_w, min_h) = scale::outer(750, 540, dpi);
    let (w, h) = rect.map_or_else(
        || scale::outer(1120, 756, dpi),
        |r| (r.right - r.left, r.bottom - r.top),
    );
    let w = w.max(min_w).min(aw);
    let h = h.max(min_h).min(ah);
    let (left, top) = match rect {
        Some(r)
            if r.left < area.right
                && r.right > area.left
                && r.top < area.bottom
                && r.bottom > area.top =>
        {
            (
                r.left.clamp(area.left, area.right - w),
                r.top.clamp(area.top, area.bottom - h),
            )
        }
        _ => (area.left + (aw - w) / 2, area.top + (ah - h) / 2),
    };
    RECT {
        left,
        top,
        right: left + w,
        bottom: top + h,
    }
}

pub fn initial(store: &store::Store) -> (RECT, bool) {
    let saved = store.load_window();
    // Select the screen before rescaling. A missing one falls back to the primary.
    let monitor = unsafe {
        match saved {
            Some(s) => MonitorFromRect(&s.rect(s.dpi), MONITOR_DEFAULTTOPRIMARY),
            None => MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY),
        }
    };
    let area = scale::work(monitor).unwrap_or_else(|| unsafe {
        RECT {
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
            ..Default::default()
        }
    });
    let dpi = scale::monitor(monitor, null_mut());
    (
        fit(area, dpi, saved.map(|s| s.rect(dpi))),
        saved.is_some_and(|s| s.maximized),
    )
}

pub fn show(hwnd: HWND) {
    // A launcher's STARTUPINFO can override the first ShowWindow command
    // and undo WS_MAXIMIZE. Reveal the prepared frame without changing it.
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
            reposition(hwnd, None);
        } else if IsWindowVisible(hwnd) == 0 {
            reposition(hwnd, None);
            SetWindowPos(
                hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
            );
        }
    }
}

pub fn reposition(hwnd: HWND, suggested: Option<RECT>) {
    // SAFETY: all window queries run on the owner thread. The suggested
    // rectangle is copied from WM_DPICHANGED before any nested messages.
    unsafe {
        let mut r = RECT::default();
        if let Some(next) = suggested {
            r = next;
        } else if GetWindowRect(hwnd, &mut r) == 0 {
            return;
        }
        if IsIconic(hwnd) != 0 {
            return;
        }
        // Maximized frames extend beyond the work area by design.
        let mut target = r;
        if !cfg!(test)
            && GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_POPUP == 0
            && let Some(area) = scale::work(MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST))
        {
            if IsZoomed(hwnd) == 0 {
                target = fit(area, scale::requested(hwnd), Some(r));
            } else if MonitorFromRect(&r, MONITOR_DEFAULTTONULL).is_null() {
                target = area;
            }
        }
        if suggested.is_some()
            || r.left != target.left
            || r.top != target.top
            || r.right != target.right
            || r.bottom != target.bottom
        {
            SetWindowPos(
                hwnd,
                null_mut(),
                target.left,
                target.top,
                target.right - target.left,
                target.bottom - target.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, width: i32, height: i32) -> RECT {
        RECT {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    }

    fn bounds(r: RECT) -> view::Rect {
        (r.left, r.top, r.right - r.left, r.bottom - r.top)
    }

    #[test]
    fn normal_bounds_survive_maximize_and_minimize_with_an_offset_taskbar() {
        let info = MONITORINFO {
            rcMonitor: rect(-1920, -180, 1920, 1200),
            rcWork: rect(-1880, -150, 1880, 1170),
            ..Default::default()
        };
        for (command, flags, maximized) in [
            (SW_SHOWNORMAL, 0, false),
            (SW_SHOWNORMAL, WPF_RESTORETOMAXIMIZED, false),
            (SW_SHOWMAXIMIZED, 0, true),
            (SW_SHOWMINIMIZED, WPF_RESTORETOMAXIMIZED, true),
            (SW_SHOWMINIMIZED, 0, false),
        ] {
            let p = WINDOWPLACEMENT {
                showCmd: command as u32,
                flags,
                rcNormalPosition: rect(-1812, -126, 1287, 919),
                ..Default::default()
            };
            let saved = Saved::from_placement(p, info, 120);
            let bytes = serde_json::to_vec(&saved).unwrap();
            let loaded = Saved::read(bytes.as_slice()).unwrap();
            assert_eq!(loaded.maximized, maximized);
            let r = fit(info.rcWork, 120, Some(loaded.rect(120)));
            assert_eq!(bounds(r), (-1772, -96, 1287, 919));
        }
    }

    #[test]
    fn restore_rescales_once_and_fits_the_available_work_area() {
        let saved = Saved {
            position: [51, 65],
            size: [1250, 875],
            dpi: 120,
            maximized: true,
        };
        let large = rect(0, 0, 5120, 3200);
        for dpi in [96, 120, 144, 168, 192, 240, 288, 384] {
            let r = fit(large, dpi, Some(saved.rect(dpi)));
            assert_eq!(bounds(r), (51, 65, px(1000, dpi), px(700, dpi)));
            let tiny = rect(0, 42, 640, 430);
            assert_eq!(bounds(fit(tiny, dpi, Some(saved.rect(dpi)))), bounds(tiny));
        }
    }

    #[test]
    fn missing_screen_centers_and_partial_overlap_keeps_the_title_bar_visible() {
        let area = rect(24, 32, 1800, 1100);
        let gone = rect(-1510, -950, 1000, 700);
        assert_eq!(bounds(fit(area, 96, Some(gone))), (424, 232, 1000, 700));
        let partial = rect(1450, -150, 1000, 700);
        assert_eq!(bounds(fit(area, 96, Some(partial))), (824, 32, 1000, 700));
        let (w, h) = scale::outer(1120, 756, 96);
        assert_eq!(
            bounds(fit(area, 96, None)),
            (24 + (1800 - w) / 2, 32 + (1100 - h) / 2, w, h)
        );
    }

    #[test]
    fn invalid_or_oversized_window_data_is_ignored() {
        let valid = Saved {
            position: [30, 45],
            size: [1000, 700],
            dpi: 96,
            maximized: false,
        };
        for bad in [
            Saved { dpi: 0, ..valid },
            Saved {
                size: [-1, 50],
                ..valid
            },
            Saved {
                size: [i32::MAX, 50],
                ..valid
            },
            Saved {
                position: [0, i32::MIN],
                ..valid
            },
        ] {
            assert!(Saved::read(serde_json::to_vec(&bad).unwrap().as_slice()).is_none());
        }
        let mut bytes = serde_json::to_vec(&valid).unwrap();
        bytes.resize(4097, b' ');
        assert!(Saved::read(&bytes[..]).is_none());
        assert!(Saved::read(&b"{"[..]).is_none());
    }
}
