use super::*;
#[test]
fn negative_origins_and_mixed_resolutions() {
    let screens: Vec<_> = demo().iter().map(|d| d.bounds).collect();
    let r = fit(&screens, 920, 300);
    assert_eq!(r.len(), 4);
    assert!(r[1].y < r[0].y && r[2].x < r[0].x && r[3].x > r[0].x);
    assert!(r[0].width > r[1].width);
    assert!(
        r.iter()
            .all(|d| d.x >= 0 && d.y >= 0 && d.x + d.width <= 921 && d.y + d.height <= 301)
    );
}
#[test]
fn single_is_centered() {
    let r = fit(&[demo()[2].bounds], 800, 360);
    assert_eq!(
        r[0],
        Bounds {
            x: 80,
            y: 0,
            width: 640,
            height: 360
        }
    );
    assert!(fit(&[], 100, 100).is_empty());
}
#[test]
fn transient_retries_once() {
    let mut device = demo().remove(0);
    let mut sim = Simulator::new(demo());
    sim.simulate(device.id, Scenario::Temporary);
    let mut pauses = vec![];
    poll(&mut sim, &mut device, |t| pauses.push(t));
    assert_eq!(pauses, [Duration::from_millis(60)]);
    assert_eq!(device.status, Scenario::Temporary);
    assert_eq!(device.attempts, 2);
}
#[test]
fn offline_retains_values_and_blocks_switch() {
    let mut ui = Overview::default();
    let mut sim = Simulator::new(demo());
    sim.simulate(ui.selected, Scenario::Offline);
    let mut count = 0;
    poll(&mut sim, &mut ui.devices[0], |_| count += 1);
    assert_eq!(count, 2);
    assert_eq!(ui.current().attempts, 3);
    assert_eq!(ui.current().source, DisplayPort);
    ui.pending = Hdmi;
    assert!(ui.switch().is_none());
    poll(&mut sim, &mut ui.devices[0], |_| {});
    assert_eq!(ui.current().status, Scenario::Offline);
}
#[test]
fn partial_list_preserves_the_other_input() {
    let mut ui = Overview::default();
    let mut sim = Simulator::new(demo());
    sim.simulate(ui.selected, Scenario::Partial);
    assert_eq!(sim.read(ui.selected).unwrap().inputs.len(), 1);
    poll(&mut sim, &mut ui.devices[0], |_| {});
    assert_eq!(ui.current().inputs, [DisplayPort, Hdmi]);
    ui.pending = Hdmi;
    assert!(ui.switch().is_some());
}
#[test]
fn preview_and_navigation_never_apply() {
    let mut ui = Overview {
        pending: Hdmi,
        ..Default::default()
    };
    assert!(ui.switch().is_some());
    ui.select(Id(2));
    ui.select(Id(1));
    assert_eq!(ui.current().source, DisplayPort);
    assert!(ui.switch().is_none());
}
#[test]
fn profiles_use_ids_not_order_and_allow_omissions() {
    let mut ui = Overview {
        skip_four: true,
        ..Default::default()
    };
    let mut sim = Simulator::new(demo());
    ui.devices.reverse();
    let Request::Change(changes) = ui.profile(Hdmi) else {
        panic!()
    };
    assert_eq!(
        apply(&mut sim, &mut ui.devices, &changes),
        Outcome::Changed(3)
    );
    assert_eq!(sim.read(Id(4)).unwrap().source, DisplayPort);
    assert_eq!(sim.read(Id(1)).unwrap().source, Hdmi);
    ui.skip_four = false;
    for s in [Hdmi, DisplayPort] {
        let Request::Change(plan) = ui.profile(s) else {
            panic!()
        };
        assert_eq!(apply(&mut sim, &mut ui.devices, &plan), Outcome::Changed(4));
        assert!(ui.devices.iter().all(|d| d.source == s));
    }
}
#[test]
fn invalid_plan_fails_before_first_write() {
    let mut dev = demo();
    let mut sim = Simulator::new(demo());
    for id in [Id(9), Id(1), Id(4)] {
        dev[3].status = Scenario::Offline;
        let result = apply(
            &mut sim,
            &mut dev,
            &[(Id(1), Setting::Input(Hdmi)), (id, Setting::Input(Hdmi))],
        );
        assert!(matches!(result, Outcome::Failed(..)));
        assert_eq!(sim.read(Id(1)).unwrap().source, DisplayPort);
    }
}
#[test]
fn worker_serializes_levels_and_read() {
    let (tx, rx) = worker(Simulator::new(demo()), demo(), Simulator::simulate, || {});
    for i in 0..3 {
        tx.send(Request::Change(vec![(Id(1), Setting::Level(i, 42))]))
            .unwrap();
    }
    tx.send(Request::Read(Id(1), None)).unwrap();
    drop(tx);
    let replies: Vec<_> = rx.into_iter().collect();
    assert_eq!(replies.len(), 4);
    assert_eq!(replies[3].devices[0].levels, [42; 3]);
}
