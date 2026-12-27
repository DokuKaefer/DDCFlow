//! Page motion runs on the window thread. Only the displayed position is
//! used for hit testing, focus traversal and copy regions.
use super::*;
use std::time::{Duration, Instant};

pub const TIMER: usize = 4;
const DURATION: Duration = Duration::from_millis(120);

#[derive(Default)]
pub struct Motion {
    remainder: i32,
    pointer: isize,
    last_input: Option<Instant>,
    last_frame: Option<Instant>,
    target: i32,
    start: Option<(Instant, i32)>,
}
impl Motion {
    pub fn continues(&self, point: isize) -> bool {
        self.pointer == point
            && (self.start.is_some() || self.last_input.is_some_and(|at| at.elapsed() < DURATION))
    }

    fn turn(&mut self, position: i32, limit: i32, delta: i32, now: Instant) {
        let pending = self.start.is_some();
        let reversing = pending && (self.target - position).signum() == delta.signum();
        if reversing {
            self.remainder = 0;
        }
        if !pending || reversing {
            self.target = position;
            self.last_frame = None;
            self.start = None;
        }
        let units = self.remainder - delta * 74;
        let next = self.target + units / 120;
        self.remainder = units % 120;
        if next <= 0 && units < 0 || next >= limit && units > 0 {
            self.remainder = 0;
        }
        let next = next.clamp(0, limit);
        if next != self.target {
            self.target = next;
            // Keep the frame clock moving even when several packets arrive
            // between two Windows timer messages.
            if let Some(at) = self.last_frame.take() {
                self.start = Some((at, position));
            } else {
                self.start.get_or_insert((now, position));
            }
        }
    }

    fn sample(&mut self, now: Instant) -> i32 {
        let Some((at, from)) = self.start else {
            return self.target;
        };
        let t = (now.saturating_duration_since(at).as_secs_f64() / DURATION.as_secs_f64()).min(1.0);
        let y = from + (f64::from(self.target - from) * (1.0 - (1.0 - t).powi(3))).round() as i32;
        self.last_frame = Some(now);
        if y == self.target {
            self.start = None;
        }
        y
    }
}

#[cfg(test)]
thread_local! {
    pub static ANIMATE: Cell<bool> = const { Cell::new(false) };
}
fn animations() -> bool {
    #[cfg(test)]
    return ANIMATE.get();
    #[cfg(not(test))]
    unsafe {
        let mut enabled = 0i32;
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut enabled as *mut i32).cast(),
            0,
        ) != 0
            && enabled != 0
    }
}

impl App {
    pub fn stop_scroll(&mut self) {
        if self.motion.start.is_some() {
            unsafe {
                KillTimer(self.hwnd, TIMER);
            }
        }
        self.motion = Motion::default();
    }
    fn move_page(&mut self, next: i32) {
        let shift = self.scroll - next;
        if shift == 0 {
            return;
        }
        self.scroll = next;
        let dpi = scale::window(self.hwnd);
        let (left, moved) = CURRENT.with_borrow_mut(|scene| {
            scene.translate(shift, next);
            let mut moved = Vec::new();
            for index in scene.moving_nodes.clone() {
                let rect = scene.nodes[index].rect;
                let visible = |y| y < scene.h + 1 && y + rect.3 > -1;
                if visible(rect.1) || visible(rect.1 - shift) {
                    moved.push((index + 1, scale::bounds(rect, dpi), visible(rect.1)));
                }
            }
            (px(scene.side, dpi), moved)
        });
        // Do not hold a Scene borrow across Win32 callbacks. Keep the same
        // controls, including the native edit selection and accessible name.
        unsafe {
            let hwnd = self.hwnd;
            let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW | SWP_NOCOPYBITS;
            let mut batch = BeginDeferWindowPos(moved.len() as i32);
            for &(id, (x, y, w, h), _) in &moved {
                if batch.is_null() {
                    break;
                }
                batch = DeferWindowPos(batch, child(hwnd, id), null_mut(), x, y, w, h, flags);
            }
            let fallback = batch.is_null() || EndDeferWindowPos(batch) == 0;
            for (id, (x, y, w, h), visible) in moved {
                let control = child(hwnd, id);
                if control.is_null() {
                    continue;
                }
                if fallback {
                    SetWindowPos(control, null_mut(), x, y, w, h, flags);
                }
                if visible {
                    InvalidateRect(control, null(), 0);
                }
            }
            let mut area = RECT::default();
            GetClientRect(hwnd, &mut area);
            area.left = left;
            InvalidateRect(hwnd, &area, 0);
        }
    }
    pub fn jump(&mut self, target: i32) {
        self.stop_scroll();
        self.move_page(target.clamp(0, CURRENT.with_borrow(Scene::limit)));
    }
}

// Wheel packets never read edit controls, dispatch actions or run the
// application timer. Coalesce only until the next frame, then ease out.
pub fn cancel() {
    APP.with_borrow_mut(|app| {
        if let Some(a) = app {
            a.stop_scroll();
        }
    });
}
#[cfg(test)]
pub fn wheel(delta: i32) {
    wheel_at_position(delta, 0);
}
pub fn wheel_at_position(delta: i32, point: isize) {
    if delta == 0 {
        return;
    }
    let Some(mut a) = APP.take() else { return };
    a.motion.pointer = point;
    a.motion.last_input = Some(Instant::now());
    let running = a.motion.start.is_some();
    let limit = CURRENT.with_borrow(Scene::limit);
    let at = Instant::now();
    a.motion.turn(a.scroll, limit, delta, at);
    if a.motion.start.is_some()
        && (!animations() || (!running && unsafe { SetTimer(a.hwnd, TIMER, 15, None) } == 0))
    {
        a.motion.start = None;
        a.move_page(a.motion.target);
    }
    if running && a.motion.start.is_none() {
        unsafe {
            KillTimer(a.hwnd, TIMER);
        }
    }
    APP.set(Some(a));
}
pub fn frame(now: Instant) {
    let Some(mut a) = APP.take() else { return };
    if a.motion.start.is_some() {
        let y = a.motion.sample(now);
        a.move_page(y);
        if a.motion.start.is_none() {
            unsafe {
                KillTimer(a.hwnd, TIMER);
            }
        }
    }
    APP.set(Some(a));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fast_packets_change_direction_and_reach_both_ends() {
        let start = Instant::now();
        let mut m = Motion::default();
        for _ in 0..120 {
            m.turn(0, 2311, -1, start);
        }
        assert_eq!(m.target, 74);
        let y = m.sample(start + Duration::from_millis(32));
        assert!((1..74).contains(&y));
        for _ in 0..3 {
            m.turn(y, 2311, -120, start + Duration::from_millis(36));
        }
        assert_eq!(m.target, 296);
        let y2 = m.sample(start + Duration::from_millis(48));
        assert!(y2 > y);
        m.turn(y2, 2311, 120, start + Duration::from_millis(49));
        assert_eq!(m.target, y2 - 74);
        assert!(m.sample(start + Duration::from_millis(64)) < y2);
        assert_eq!(m.sample(start + Duration::from_millis(169)), y2 - 74);
        assert!(m.start.is_none());
        for (from, delta, to) in [
            (0, 120, 0),
            (0, -32000, 2311),
            (2311, -1, 2311),
            (2311, 32000, 0),
        ] {
            m.turn(from, 2311, delta, start);
            assert_eq!(m.start.is_some(), from != to);
            assert_eq!(m.sample(start + DURATION), to);
            assert!(m.start.is_none());
            assert_eq!(m.remainder, 0);
        }
    }

    #[test]
    fn tiny_steps_preserve_fractional_pixels_between_frames() {
        let mut m = Motion::default();
        let start = Instant::now();
        let mut y = 0;
        for i in 1..=240 {
            m.turn(y, 2311, -1, start);
            y = m.sample(start + DURATION);
            assert_eq!(y, i * 74 / 120);
        }
        for i in 1..=240 {
            m.turn(y, 2311, 1, start);
            y = m.sample(start + DURATION);
            assert_eq!(y, 148 - i * 74 / 120);
        }
        assert!(m.start.is_none());
    }

    #[test]
    fn translated_content_matches_a_fresh_layout() {
        let mut a = App::new(null_mut(), true);
        for lang in lang::NAMES {
            a.cfg.lang = lang.into();
            for theme in ["light", "dark"] {
                a.cfg.theme = theme.into();
                for (page, dialog) in [
                    (Page::Settings, None),
                    (Page::News, None),
                    (Page::Profiles, Some(Dialog::Profile(0))),
                    (Page::Auto, Some(Dialog::Vacation)),
                    (Page::Diagnostics, None),
                ] {
                    a.action(Act::Nav(page)).unwrap();
                    if let Some(d) = dialog {
                        a.action(Act::Edit(d)).unwrap();
                    }
                    a.notify("saved", false);
                    let mut view = Scene::compose(&a, 750, 540);
                    let max = view.limit();
                    if page == Page::Settings {
                        assert!(max > 2000);
                    }
                    for pos in [1, max / 2, max, max.saturating_sub(223), 0] {
                        let next = pos.clamp(0, max);
                        view.translate(a.scroll - next, next);
                        a.scroll = next;
                        let fresh = Scene::compose(&a, 750, 540);
                        assert_eq!(view.shapes.len(), fresh.shapes.len());
                        for (m, n) in view.shapes.iter().zip(&fresh.shapes) {
                            assert_eq!(m.bounds(), n.bounds());
                        }
                        assert_eq!(view.nodes.len(), fresh.nodes.len());
                        for (m, n) in view.nodes.iter().zip(&fresh.nodes) {
                            assert_eq!((m.rect, m.action, &m.name), (n.rect, n.action, &n.name));
                        }
                        if let Some(i) = view.thumb {
                            let (_, y, _, h) = view.shapes[i].bounds();
                            assert!(y >= 0 && y + h <= 540);
                            assert_eq!(y + h == 540, next == max);
                        }
                    }
                    if dialog.is_some() {
                        a.action(Act::Cancel).unwrap();
                    }
                }
            }
        }
        assert_eq!(a.jobs, 0);
    }
}
