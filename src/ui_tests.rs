use super::*;

fn state() -> (State, mpsc::Receiver<Request>) {
    let (tx, queue) = mpsc::channel();
    (
        State {
            ui: Overview::default(),
            lang: Lang::De,
            status: ("ready", 0),
            detail: None,
            hover: 0,
            tx,
            rx: mpsc::channel().1,
            tray: false,
            icon: null_mut(),
            taskbar: 0,
        },
        queue,
    )
}

#[test]
fn language_and_navigation_leave_the_queue_empty() {
    let (mut s, queue) = state();
    for action in [2, 3, HDMI, DP, SINGLE, EN, DE, SINGLE, SKIP] {
        s.action(action);
    }
    assert_eq!(s.ui.selected, Id(3));
    assert_eq!(s.ui.pending, DisplayPort);
    assert_eq!(s.ui.current().source, Hdmi);
    assert_eq!(s.ui.current().levels, [66, 52, 40]);
    assert!(queue.try_recv().is_err());
    s.action(SWITCH);
    assert!(
        matches!(queue.try_recv().unwrap(),Request::Change(v) if v==[(Id(3),Setting::Input(DisplayPort))])
    );
}

#[test]
fn test_menu_only_sends_read_requests() {
    let (mut s, queue) = state();
    for id in [READ, 40, 41, 42, 43] {
        s.action(id);
        assert!(matches!(queue.try_recv().unwrap(), Request::Read(Id(1), _)));
        assert!(queue.try_recv().is_err());
    }
}

#[test]
fn localized_accessible_names() {
    let (mut s, _) = state();
    for language in [DE, EN] {
        s.action(language);
        for id in IDS.iter().copied().chain([OPEN, EXIT, 40, 41, 42, 43]) {
            assert!(!s.label(id).is_empty() && !s.label(id).contains('…'));
        }
    }
}

#[test]
fn small_and_large_windows_keep_controls_apart() {
    for (width, height) in [(756, 598), (880, 675), (1064, 743), (1920, 1080)] {
        let l = paint::Layout::new(width, height);
        let mut boxes = Vec::new();
        for &id in IDS.iter().filter(|&&id| id > 4) {
            let (x, y, w, h) = l.button(id);
            assert!(
                x >= 0 && y >= 0 && w > 0 && h > 0 && x + w <= width && y + h <= height,
                "{id}"
            );
            for &(i, a, b, r, t) in &boxes {
                assert!(
                    x + w <= a || y + h <= b || r <= x || t <= y,
                    "overlap {i}, {id}"
                );
            }
            boxes.push((id, x, y, x + w, y + h));
        }
    }
}
