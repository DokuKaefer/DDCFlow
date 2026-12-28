use super::*;
fn simulated() -> App {
    App::new(null_mut(), true)
}
fn wait(a: &mut App) {
    let start = std::time::Instant::now();
    while a.jobs > 0 {
        assert!(start.elapsed().as_secs() < 3);
        std::thread::sleep(std::time::Duration::from_millis(5));
        a.receive();
    }
}
fn check_page(a: &App) {
    for (w, h) in [
        (750, 540),
        (920, 555),
        (921, 650),
        (1020, 680),
        (1021, 680),
        (760, 598),
        (904, 615),
        (1120, 756),
        (1550, 920),
    ] {
        let s = Scene::compose(a, w, h);
        assert!(s.nodes.len() >= 2);
        for n in &s.nodes {
            assert!(vector::has_icon(n.icon), "missing icon {}", n.icon);
            let (x, _, width, height) = n.rect;
            assert!(
                x >= 0 && width > 0 && height > 0 && x + width <= w,
                "{:?} {:?} {:?}",
                a.page,
                n.action,
                n.rect
            );
            assert_ne!(n.name, "…", "{:?} {:?}", a.page, n.action);
            assert!(!n.value.contains('{'), "{:?} {:?}", a.page, n.action);
        }
        for shape in &s.shapes {
            if let view::Shape::Glyph(_, k, ..) = shape {
                assert!(vector::has_icon(k), "missing icon {k}");
            }
            if let view::Shape::Text(_, val, ..) = shape {
                assert_ne!(val, "…", "{:?} {}", a.page, a.tab);
            }
        }
    }
}
#[test]
fn all_views_and_languages_are_passive() {
    let mut a = simulated();
    for lang in lang::NAMES {
        a.cfg.lang = lang.into();
        for (page, _, _) in view::PAGES {
            a.action(Act::Nav(page)).unwrap();
            for tab in 0..match page {
                Page::Controls => 4,
                Page::Auto => 2,
                Page::History => 3,
                _ => 1,
            } {
                a.action(Act::Tab(tab)).unwrap();
                check_page(&a);
            }
        }
        for d in [
            Dialog::Profile(0),
            Dialog::Group(0),
            Dialog::Schedule(0),
            Dialog::Rule(0),
            Dialog::Location,
            Dialog::Vacation,
            Dialog::Session,
            Dialog::Sync,
            Dialog::Api,
            Dialog::Restore,
            Dialog::Import,
        ] {
            a.action(Act::Edit(d)).unwrap();
            check_page(&a);
            a.action(Act::Cancel).unwrap();
        }
    }
    assert_eq!(a.jobs, 0);
}
#[test]
fn profile_edit_save_then_use() {
    let mut a = simulated();
    a.action(Act::Edit(Dialog::Profile(3))).unwrap();
    a.put(0, "Studio");
    a.put(1, 17);
    a.put(2, 0);
    a.put(3, 18);
    a.put(4, 0);
    a.put(100, "Ctrl+Alt+F9");
    a.action(Act::Save).unwrap();
    assert_eq!(a.jobs, 0);
    assert_eq!(a.cfg.profiles.len(), 4);
    a.action(Act::Run(3)).unwrap();
    wait(&mut a);
    assert_eq!(
        a.panels
            .iter()
            .map(|p| p.input.unwrap())
            .collect::<Vec<_>>(),
        [17, 15, 18, 17]
    );
}
#[test]
fn selection_does_not_apply() {
    let mut a = simulated();
    a.pending = Some(18);
    a.action(Act::Nav(Page::Settings)).unwrap();
    a.action(Act::Set("theme", 1)).unwrap();
    a.cfg.lang = "en".into();
    a.action(Act::Nav(Page::Home)).unwrap();
    assert_eq!(a.pending, Some(18));
    assert_eq!(a.current().input, Some(15));
    assert_eq!(a.jobs, 0);
    a.action(Act::Switch).unwrap();
    wait(&mut a);
    assert_eq!(a.current().input, Some(18));
}
#[test]
fn sandbox_cannot_use_system_services() {
    let mut a = simulated();
    for act in [
        Act::Mode,
        Act::Unlock,
        Act::Toggle("auto"),
        Act::Toggle("localApi"),
        Act::Toggle("globalWheel"),
        Act::Toggle("portable"),
        Act::Toggle("localKeys"),
        Act::Export,
        Act::Shortcut(0),
    ] {
        assert!(a.action(act).is_err());
    }
    assert_eq!(a.jobs, 0);
}
#[test]
fn changed_layout_relocks_before_refresh_and_selects_the_primary_display() {
    use engine::{Job, Reply};
    let mut a = simulated();
    // Replace both endpoints before exercising Windows-mode decisions.
    let (out, requests) = std::sync::mpsc::channel();
    let (responses, incoming) = std::sync::mpsc::channel();
    a.worker.send = out;
    a.worker.receive = incoming;
    a.real = true;
    a.unlocked = true;
    a.store.sandbox = false;
    a.cfg.api = false;
    a.cfg.shortcuts = false;
    a.nav_dirty = true;
    responses.send(Reply::LayoutChanged).unwrap();
    a.receive();
    assert!(a.layout_dirty);
    assert!(!a.unlocked && !a.can_write());
    a.timer().unwrap();
    assert!(requests.try_recv().is_err());
    a.nav_dirty = false;
    a.timer().unwrap();
    assert!(matches!(requests.try_recv(), Ok(Job::Startup(_))));
    assert!(a.refreshing);
    a.store.sandbox = true;
    let mut panels = engine::demo();
    panels.remove(0);
    panels[1].x = 0;
    panels[1].y = 0;
    responses.send(Reply::Panels(panels)).unwrap();
    responses.send(Reply::Notice("")).unwrap();
    a.receive();
    assert_eq!(a.selected, 1);
    assert_eq!(a.jobs, 0);
    assert!(!a.can_write() && !a.refreshing);
    assert!(requests.try_recv().is_err());
}
#[test]
fn layout_updates_wait_for_edits_and_never_scan_from_the_sandbox() {
    let mut a = simulated();
    assert!(a.layout_idle());
    a.nav_dirty = true;
    assert!(!a.layout_idle());
    a.nav_dirty = false;
    a.pending = Some(17);
    assert!(!a.layout_idle());
    a.pending = None;
    a.dialog = Some(Dialog::Group(0));
    assert!(!a.layout_idle());
    a.dialog = None;
    a.real = true;
    a.probe_layout = true;
    a.layout_dirty = true;
    a.timer().unwrap();
    assert_eq!(a.jobs, 0);
    assert!(!a.can_write());
}
#[test]
fn read_only_rejects_all_control_routes() {
    let mut a = simulated();
    a.real = true;
    assert!(a.set_level(0, 40).is_err());
    assert!(a.action(Act::Run(1)).is_err());
    assert!(a.wheel(0, 120).is_err());
    assert!(a.cli(&["--profile".into(), "Desktop".into()]).is_err());
    assert_eq!(a.jobs, 0);
}
#[test]
fn offline_profile_input_removal_is_explicit() {
    let mut a = simulated();
    a.cfg.profiles[0].inputs.insert("away".into(), Some(15));
    a.action(Act::Edit(Dialog::Profile(0))).unwrap();
    check_page(&a);
    a.action(Act::ForgetInput(0)).unwrap();
    assert!(a.cfg.profiles[0].inputs.contains_key("away"));
    a.action(Act::Save).unwrap();
    assert!(!a.cfg.profiles[0].inputs.contains_key("away"));
    assert_eq!(a.jobs, 0);
}
#[test]
fn separate_source_drafts_and_cancel_are_local() {
    let mut a = simulated();
    a.action(Act::Nav(Page::Inputs)).unwrap();
    let expected = a.name(1);
    a.put(0, "Studio");
    a.put(SOURCE_FIELDS, "Studio 2");
    a.action(Act::SourceMore(1)).unwrap();
    a.put(SOURCE_FIELDS + SOURCE_CODE, "0x10");
    a.action(Act::AddPort(1)).unwrap();
    assert!(a.nav_dirty);
    check_page(&a);
    a.action(Act::CommitInputs(0)).unwrap();
    assert!(a.nav_dirty);
    assert_eq!(a.name(0), "Studio");
    assert_eq!(a.name(1), expected);
    assert!(a.draft_ports(1).contains(&16));
    assert!(!a.ports(1).contains(&16));
    a.put(SOURCE_FIELDS, "studio");
    assert_eq!(a.action(Act::CommitInputs(1)), Err("duplicateMonitor"));
    a.action(Act::SourceCancel(1)).unwrap();
    assert!(!a.nav_dirty);
    assert_eq!(a.field(SOURCE_FIELDS), expected);
    assert!(!a.draft_ports(1).contains(&16));
    assert_eq!(a.jobs, 0);
}
#[test]
fn input_labels_survive_translation() {
    let mut a = simulated();
    a.action(Act::Nav(Page::Inputs)).unwrap();
    a.put(0, "Studio");
    a.put(16, "Laptop");
    a.put(300, "0x12");
    assert!(a.action(Act::AddPort(0)).is_err());
    a.put(300, "0x10");
    a.action(Act::AddPort(0)).unwrap();
    assert!(!a.ports(0).contains(&16));
    a.action(Act::CommitInputs(0)).unwrap();
    a.cfg.lang = "es".into();
    assert_eq!(a.name(0), "Studio");
    assert_eq!(a.active(0), "Laptop");
    assert!(a.ports(0).contains(&16));
    assert_eq!(a.jobs, 0);
}
#[test]
fn group_sync_and_no_other_levels() {
    let mut a = simulated();
    a.action(Act::Edit(Dialog::Group(0))).unwrap();
    a.put(0, "Test");
    a.put(2, 1);
    a.put(3, 1);
    a.action(Act::Save).unwrap();
    a.cfg.sync = Some((a.current().id.clone(), a.cfg.groups[0].id.clone()));
    a.set_level(0, 29).unwrap();
    wait(&mut a);
    assert_eq!(
        a.panels
            .iter()
            .map(|p| p.brightness.unwrap())
            .collect::<Vec<_>>(),
        [29, 29, 29, 50]
    );
    assert_eq!(a.current().contrast, Some(60));
}
#[test]
fn test_offline_panel_cannot_be_changed() {
    let mut a = simulated();
    a.send(engine::Job::Test(a.current().id.clone(), Scenario::Offline))
        .unwrap();
    wait(&mut a);
    assert!(a.current().blocked);
    assert_eq!(a.problems.len(), 1);
    a.action(Act::Problem(0, false)).unwrap();
    check_page(&a);
    assert!(a.set_level(0, 30).is_err());
    a.send(engine::Job::Test(a.current().id.clone(), Scenario::Normal))
        .unwrap();
    wait(&mut a);
    assert!(!a.current().blocked);
    assert!(a.problems.is_empty());
}
#[test]
fn duplicate_names_and_empty_profiles_rejected() {
    let mut a = simulated();
    a.edit(Dialog::Profile(3));
    let disabled = |a: &App, key: &str| {
        let scene = Scene::compose(a, 1120, 756);
        assert!(
            scene
                .nodes
                .iter()
                .any(|n| n.action == Act::Save && !n.enabled)
        );
        assert!(
            scene
                .shapes
                .iter()
                .any(|s| matches!(s,view::Shape::Text(_,text,..) if text == a.t(key)))
        );
    };
    disabled(&a, "needName");
    a.put(0, "X".repeat(65));
    disabled(&a, "nameTooLong");
    assert_eq!(a.action(Act::Save), Err("nameTooLong"));
    a.put(0, "Desktop");
    disabled(&a, "profileNameTaken");
    assert_eq!(a.action(Act::Save), Err("profileNameTaken"));
    a.put(0, "E");
    for i in 1..=4 {
        a.put(i, 0);
    }
    disabled(&a, "profileInputNeeded");
    assert_eq!(a.action(Act::Save), Err("profileInputNeeded"));
    assert_eq!(a.jobs, 0);
    assert_eq!(a.cfg.profiles.len(), 3);
}

#[test]
fn import_mapping_requires_a_valid_target_and_a_unique_name() {
    let mut a = simulated();
    a.preview_xml(br#"<settings ClickMonitorDDC="7.2"><set m_editbuffer0="Demo s HDMI1" m_editbuffer15="Desk" m_editbuffer1="Demo s DP1" m_editbuffer16="Notebook"/></settings>"#).unwrap();
    check_page(&a);
    a.put(2000, 1);
    assert_eq!(a.action(Act::Save), Err("importUnmapped"));
    a.put(1000, "demo-3");
    a.put(2001, 1);
    assert_eq!(a.action(Act::Save), Err("importDuplicate"));
    a.put(3001, "Test");
    a.action(Act::Save).unwrap();
    assert_eq!(a.cfg.profiles.len(), 5);
    assert_eq!(a.cfg.profiles[3].inputs["demo-3"], Some(17));
    assert_ne!(a.cfg.profiles[3].id, a.cfg.profiles[4].id);
    assert_eq!(a.jobs, 0);
}
#[test]
fn backup_remap_preserves_links_and_prevents_overwrite() {
    let mut a = simulated();
    let mut c = a.cfg.clone();
    c.groups.push(workspace::Group {
        id: "screens".into(),
        name: "Studio".into(),
        members: vec!["demo-1".into()],
    });
    c.devices.get_mut("demo-1").unwrap().name = "Test".into();
    c.api = true;
    c.shortcuts = true;
    a.preview_backup(&serde_json::to_vec(&c).unwrap()).unwrap();
    a.put(1000, "demo-2");
    assert_eq!(a.remapped().unwrap_err(), "mappingConflict");
    a.put(1001, "demo-1");
    let new = a.remapped().unwrap();
    assert_eq!(new.devices["demo-2"].name, "Test");
    assert_eq!(new.groups[0].members, ["demo-2"]);
    assert!(!new.api && !new.shortcuts);
    assert_eq!(a.jobs, 0);
}
#[test]
fn manual_input_removal_preserves_hardware_and_used_ports() {
    let mut a = simulated();
    a.action(Act::Nav(Page::Inputs)).unwrap();
    a.put(300, "0x10");
    a.action(Act::AddPort(0)).unwrap();
    assert!(!a.ports(0).contains(&16));
    a.action(Act::CommitInputs(0)).unwrap();
    assert!(!a.removable(0, 15));
    assert!(a.removable(0, 16));
    a.cfg.profiles[0].inputs.insert("demo-1".into(), Some(16));
    assert!(a.action(Act::RemovePort(0, 16)).is_err());
    a.cfg.profiles[0].inputs.insert("demo-1".into(), Some(15));
    a.action(Act::RemovePort(0, 16)).unwrap();
    assert!(a.ports(0).contains(&16));
    a.action(Act::CommitInputs(0)).unwrap();
    assert!(!a.ports(0).contains(&16));
    assert_eq!(a.jobs, 0);
}
#[test]
fn serial_mask_and_inspection_are_local_and_read_only() {
    let mut a = simulated();
    a.action(Act::Nav(Page::Diagnostics)).unwrap();
    a.action(Act::Reveal).unwrap();
    a.action(Act::Inspect(None)).unwrap();
    wait(&mut a);
    assert_eq!(a.info.values[&96], Some((15, 255)));
    assert_eq!(a.current().input, Some(15));
    a.action(Act::Select(2)).unwrap();
    assert!(!a.reveal);
    assert_eq!(a.reading(192), "—");
    assert!(!a.busy);
}
#[test]
fn native_controls_and_messages_on_hidden_test_window() {
    unsafe {
        let _session = vector::Session::start();
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES,
        });
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            lpszClassName: w!("DDCFlow.LocalHiddenTest"),
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&class), 0);
        let hwnd = CreateWindowExW(
            0,
            class.lpszClassName,
            null(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            0,
            0,
            1120,
            756,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        assert!(!hwnd.is_null());
        let mut a = App::new(hwnd, true);
        sync(&mut a);
        APP.set(Some(a));
        let mut thickness = 0u32;
        if windows_sys::Win32::Graphics::Dwm::DwmGetWindowAttribute(
            hwnd,
            37,
            (&mut thickness as *mut u32).cast(),
            4,
        ) >= 0
        {
            assert!(frame_color(hwnd, true));
            assert!(frame_color(hwnd, false));
        }
        SendMessageW(hwnd, WM_DISPLAYCHANGE, 0, 0);
        APP.with_borrow(|a| assert!(a.as_ref().unwrap().probe_layout));
        let id_for = |act| {
            CURRENT.with_borrow(|s| s.nodes.iter().position(|n| n.action == act).unwrap() + 1)
        };
        for lang in ["de", "en"] {
            event(|a| {
                a.cfg.lang = lang.into();
                a.cfg.theme = if lang == "en" { "light" } else { "dark" }.into();
                Ok(true)
            });
            dispatch(Act::Nav(Page::Home));
            dispatch(Act::Edit(Dialog::Profile(3)));
            let expand = child(hwnd, id_for(Act::Profile(assignments::Action::Expand(0))));
            assert_ne!(GetWindowLongW(expand, GWL_STYLE) as u32 & WS_TABSTOP, 0);
            assert!(content(expand).contains(lang::t(lang, "profileExpand")));
            SendMessageW(expand, WM_KEYDOWN, VK_SPACE as usize, 0);
            SendMessageW(expand, WM_KEYUP, VK_SPACE as usize, 0);
            let mut click = MSG::default();
            assert_ne!(PeekMessageW(&mut click, hwnd, CLICK, CLICK, PM_REMOVE), 0);
            DispatchMessageW(&click);
            let toggle = Act::Profile(assignments::Action::Toggle(0, 0));
            let field = Act::Field(assignments::field(0, 0));
            let check_preview = |expected: &str| {
                CURRENT.with_borrow(|s| {
                    assert!(s.nodes.iter().all(|n| n.action != field));
                    let slider = s.nodes.iter().find(|n| n.action == Act::ProfileSlider(0, 0)).unwrap();
                    assert!(!slider.enabled);
                    let center = slider.rect.1 + slider.rect.3 / 2;
                    assert!(s.shapes.iter().any(|shape| {
                        matches!(shape, view::Shape::Text(rect, text, _, _, color, DT_RIGHT)
                            if rect.1 + rect.3 / 2 == center && text == expected && *color == s.colors.muted)
                    }));
                });
            };
            check_preview("56");
            dispatch(toggle);
            let track = child(hwnd, id_for(Act::ProfileSlider(0, 0)));
            let entry = child(hwnd, id_for(field));
            assert_ne!(GetWindowLongW(entry, GWL_STYLE) & ES_RIGHT, 0);
            assert_eq!(
                GetWindowLongW(child(hwnd, id_for(Act::Field(0))), GWL_STYLE) & ES_RIGHT,
                0
            );
            SendMessageW(track, TBM_SETPOS, 0, 0);
            SendMessageW(hwnd, WM_HSCROLL, 8, track as isize);
            assert_eq!(content(entry), "0");
            SetWindowTextW(entry, w!("100"));
            event(|_| Ok(true));
            assert_eq!(SendMessageW(track, TBM_GETPOS, 0, 0), 100);
            dispatch(toggle);
            check_preview("100");
            dispatch(toggle);
            assert_eq!(content(child(hwnd, id_for(field))), "100");
            APP.with_borrow(|a| {
                let a = a.as_ref().unwrap();
                assert_eq!(a.jobs, 0);
                assert_eq!(a.current().brightness, Some(56));
            });
            dispatch(Act::Cancel);
            let power = child(hwnd, id_for(Act::PowerMenu));
            assert_ne!(GetWindowLongW(power, GWL_STYLE) as u32 & WS_TABSTOP, 0);
            assert!(content(power).contains(lang::t(lang, "powerControl")));
            event(|a| {
                let d = a.cfg.devices.get_mut("demo-1").unwrap();
                d.power = true;
                d.external_sleep = true;
                a.cli(&power_args("1", "standby"))?;
                Ok(true)
            });
            let confirm = child(hwnd, id_for(Act::ConfirmPower));
            assert!(content(confirm).contains("DDC/CI"));
            dispatch(Act::Cancel);
            APP.with_borrow(|a| assert_eq!(a.as_ref().unwrap().jobs, 0));
            let clock = child(hwnd, id_for(Act::MonitorHistory));
            assert_ne!(GetWindowLongW(clock, GWL_STYLE) as u32 & WS_TABSTOP, 0);
            assert!(!content(clock).is_empty());
            SendMessageW(clock, WM_KEYDOWN, VK_SPACE as usize, 0);
            SendMessageW(clock, WM_KEYUP, VK_SPACE as usize, 0);
            let mut click = MSG::default();
            assert_ne!(PeekMessageW(&mut click, hwnd, CLICK, CLICK, PM_REMOVE), 0);
            DispatchMessageW(&click);
            APP.with_borrow(|a| {
                let a = a.as_ref().unwrap();
                assert_eq!((a.page, a.tab, a.jobs), (Page::History, 1, 0));
                assert_eq!(a.timeline.device.as_ref(), Some(&a.current().id));
            });
            for (p, _, _) in view::PAGES {
                let id = id_for(Act::Nav(p));
                SendMessageW(child(hwnd, id), BM_CLICK, 0, 0);
                let mut m = MSG::default();
                assert_ne!(PeekMessageW(&mut m, hwnd, CLICK, CLICK, PM_REMOVE), 0);
                DispatchMessageW(&m);
                APP.with_borrow(|a| assert_eq!(a.as_ref().unwrap().page, p));
                paint::window_frame(hwnd, &format!("{lang}-win-{p:?}"));
                CURRENT.with_borrow(|s| {
                    for (i, n) in s.nodes.iter().enumerate() {
                        let h = child(hwnd, i + 1);
                        assert!(!h.is_null());
                        assert_eq!(IsWindowEnabled(h) != 0, n.enabled);
                        if n.style == Style::Edit {
                            assert_eq!(content(h), n.value);
                        }
                    }
                });
            }
        }
        for lang in ["de", "en"] {
            use update_ui::Action::*;
            let response = br#"{
                "tag_name":"v99.1.0", "draft":false, "prerelease":false,
                "body":"Example release notes for the simulator. No action required."
            }"#;
            let release = monitor_core::updates::parse_response(200, response).unwrap();
            let version = release.version;
            event(|a| {
                a.cfg.lang = lang.into();
                a.cfg.theme = if lang == "en" { "light" } else { "dark" }.into();
                a.updates.state.record(1_800_000_000, Ok(release));
                a.action(Act::Nav(Page::Settings))?;
                a.scroll = 315;
                Ok(true)
            });
            paint::window_frame(hwnd, &format!("{lang}-updates"));
            for act in [CheckNow, Automatic, Frequency, Details] {
                let control = child(hwnd, id_for(Act::Updates(act)));
                assert_ne!(GetWindowLongW(control, GWL_STYLE) as u32 & WS_TABSTOP, 0);
                assert!(!content(control).is_empty());
                assert_eq!(IsWindowEnabled(control) != 0, act == Details);
            }
            // The test window has no network timer. Only use the isolated
            // settings directory while exercising the consent buttons.
            let tmp = tempfile::tempdir().unwrap();
            event(|a| {
                a.store = store::Store::isolated(tmp.path());
                Ok(true)
            });
            let direct_id = id_for(Act::Updates(Browser(version)));
            let direct = child(hwnd, direct_id);
            assert_ne!(IsWindowEnabled(direct), 0);
            assert_ne!(GetWindowLongW(direct, GWL_STYLE) as u32 & WS_TABSTOP, 0);
            assert!(content(direct).contains("99.1.0") && content(direct).contains("GitHub"));
            SetFocus(child(hwnd, id_for(Act::Updates(Details))));
            navigate_tab(hwnd, false);
            assert_eq!(GetFocus(), direct);
            SendMessageW(direct, WM_KEYDOWN, VK_SPACE as usize, 0);
            SendMessageW(direct, WM_KEYUP, VK_SPACE as usize, 0);
            // Inspect the native activation without launching a real browser.
            let mut link = MSG::default();
            assert_ne!(PeekMessageW(&mut link, hwnd, CLICK, CLICK, PM_REMOVE), 0);
            assert_eq!((link.wParam, link.lParam as HWND), (direct_id, direct));
            let next_click = || {
                let mut click = MSG::default();
                assert_ne!(PeekMessageW(&mut click, hwnd, CLICK, CLICK, PM_REMOVE), 0);
                DispatchMessageW(&click);
            };
            // Test builds route startup changes to a private per-thread hive.
            let startup = Act::Toggle("auto");
            let state = || node(id_for(startup)).unwrap().style;
            assert!(state() == Style::Toggle(false));
            store::set_run(true).unwrap();
            SendMessageW(hwnd, WM_ACTIVATE, WA_ACTIVE as usize, 0);
            let mut probe = MSG::default();
            assert_ne!(PeekMessageW(&mut probe, hwnd, PROBE, PROBE, PM_REMOVE), 0);
            DispatchMessageW(&probe);
            assert!(state() == Style::Toggle(true));
            let toggle = child(hwnd, id_for(startup));
            assert!(content(toggle).contains(lang::t(lang, "auto")));
            SendMessageW(toggle, WM_KEYDOWN, VK_SPACE as usize, 0);
            SendMessageW(toggle, WM_KEYUP, VK_SPACE as usize, 0);
            next_click();
            assert!(!store::registered() && state() == Style::Toggle(false));
            for accept in [false, true] {
                let toggle = child(hwnd, id_for(Act::Updates(Automatic)));
                SendMessageW(toggle, BM_CLICK, 0, 0);
                next_click();
                assert_ne!(IsWindowEnabled(hwnd), 0);
                assert_eq!(GetFocus(), child(hwnd, id_for(Act::Cancel) + 1));
                let confirm = child(hwnd, id_for(Act::ConfirmUpdates));
                assert_eq!(GetParent(confirm), hwnd);
                assert!(content(confirm).contains("IP"));
                // Click the background and dispatch a timer while the
                // question is open. Neither operation grants consent.
                SendMessageW(hwnd, WM_LBUTTONDOWN, 1, 8 | (8 << 16));
                SendMessageW(hwnd, WM_LBUTTONUP, 0, 8 | (8 << 16));
                let tick = APP.with_borrow(|a| a.as_ref().unwrap().tick);
                SendMessageW(hwnd, WM_TIMER, 1, 0);
                APP.with_borrow(|a| {
                    let a = a.as_ref().unwrap();
                    assert_eq!(a.tick, tick.wrapping_add(1));
                    assert!(a.dialog.is_some() && !a.updates.state.automatic);
                });
                if accept {
                    if lang == "de" {
                        SendMessageW(confirm, WM_LBUTTONDOWN, 1, 10 | (10 << 16));
                        SendMessageW(confirm, WM_LBUTTONUP, 0, 10 | (10 << 16));
                    } else {
                        navigate_tab(hwnd, false);
                        assert_eq!(GetFocus(), confirm);
                        SendMessageW(confirm, WM_KEYDOWN, VK_SPACE as usize, 0);
                        SendMessageW(confirm, WM_KEYUP, VK_SPACE as usize, 0);
                    }
                    // Replay the first notification after the dialog closes.
                    let mut click = MSG::default();
                    assert_ne!(PeekMessageW(&mut click, hwnd, CLICK, CLICK, PM_REMOVE), 0);
                    DispatchMessageW(&click);
                    APP.with_borrow(|a| assert!(a.as_ref().unwrap().dialog.is_none()));
                    DispatchMessageW(&click);
                } else {
                    SendMessageW(hwnd, WM_CLOSE, 0, 0);
                }
                APP.with_borrow(|a| {
                    let a = a.as_ref().unwrap();
                    assert!(a.dialog.is_none());
                    assert_eq!((a.page, a.jobs), (Page::Settings, 0));
                    assert_eq!(a.updates.state.automatic, accept);
                    assert_eq!(update_ui::Updates::load(&a.store).state.automatic, accept);
                });
            }
            dispatch(Act::Updates(Automatic));
            event(|a| {
                a.store = store::Store::new(true);
                Ok(true)
            });
            let details = child(hwnd, id_for(Act::Updates(Details)));
            SendMessageW(details, WM_KEYDOWN, VK_SPACE as usize, 0);
            SendMessageW(details, WM_KEYUP, VK_SPACE as usize, 0);
            let mut click = MSG::default();
            assert_ne!(PeekMessageW(&mut click, hwnd, CLICK, CLICK, PM_REMOVE), 0);
            DispatchMessageW(&click);
            paint::window_frame(hwnd, &format!("{lang}-release"));
            for act in [Browser(version), Later(version), Skip(version)] {
                let control = child(hwnd, id_for(Act::Updates(act)));
                assert_ne!(GetWindowLongW(control, GWL_STYLE) as u32 & WS_TABSTOP, 0);
                assert!(!content(control).is_empty());
            }
            event(|a| {
                assert_eq!(a.page, Page::News);
                assert_eq!(a.jobs, 0);
                a.updates = update_ui::Updates::default();
                Ok(true)
            });
        }
        let edit = child(hwnd, id_for(Act::Field(0)));
        SetWindowTextW(edit, w!("zzzfilter"));
        SendMessageW(hwnd, FILTER, 0, 0);
        APP.with_borrow(|a| assert_eq!(a.as_ref().unwrap().field(0), "zzzfilter"));
        // A native EDIT sends EN_CHANGE during a paste or replacement,
        // before the posted repaint collects the draft.
        dispatch(Act::Nav(Page::Profiles));
        dispatch(Act::Edit(Dialog::Profile(0)));
        let name = child(hwnd, id_for(Act::Field(0)));
        let replace = |h, value: &str| {
            SendMessageW(h, EM_SETSEL, 0, -1);
            SendMessageW(h, EM_REPLACESEL, 1, wide(value).as_ptr() as isize);
            SendMessageW(hwnd, FILTER, 0, 0);
        };
        replace(name, &"s".repeat(150));
        assert_eq!(content(name), "s".repeat(workspace::NAME_LIMIT));
        assert_ne!(IsWindowEnabled(child(hwnd, id_for(Act::Save))), 0);
        APP.with_borrow(|a| {
            let a = a.as_ref().unwrap();
            assert!(a.notice.contains("64"));
            assert_eq!(a.limit_field, Some(0));
            assert_eq!(a.field(0), content(name));
        });
        SendMessageW(name, EM_SETSEL, 2, 4);
        SendMessageW(name, EM_REPLACESEL, 1, w!("ABCD") as isize);
        SendMessageW(hwnd, FILTER, 0, 0);
        assert_eq!(content(name), format!("ssAB{}", "s".repeat(60)));
        replace(name, &"😀".repeat(65));
        assert_eq!(content(name), "😀".repeat(64));
        replace(name, "  ");
        assert_eq!(IsWindowEnabled(child(hwnd, id_for(Act::Save))), 0);
        replace(name, &"Ä".repeat(64));
        APP.with_borrow(|a| assert_eq!(a.as_ref().unwrap().limit_field, None));
        dispatch(Act::Save);
        APP.with_borrow(|a| assert_eq!(a.as_ref().unwrap().cfg.profiles[0].name, "Ä".repeat(64)));
        dispatch(Act::Nav(Page::Diagnostics));
        let code = child(hwnd, id_for(Act::Field(0)));
        replace(code, "0x12");
        replace(code, "0x123");
        assert_eq!(content(code), "0x12");
        replace(code, "0x10");
        assert_eq!(content(code), "0x10");
        dispatch(Act::Nav(Page::Home));
        SetWindowPos(
            hwnd,
            null_mut(),
            0,
            0,
            932,
            664,
            SWP_NOACTIVATE | SWP_NOZORDER,
        );
        let slider = child(hwnd, id_for(Act::Slider(0)));
        let wheel = |h| {
            let mut r = RECT::default();
            GetWindowRect(h, &mut r);
            let xy = (r.left + 5) as u16 as usize | (((r.top + 5) as u16 as usize) << 16);
            SendMessageW(hwnd, WM_MOUSEWHEEL, 120 << 16, xy as isize);
        };
        wheel(slider);
        let mut m = MSG::default();
        assert_ne!(PeekMessageW(&mut m, hwnd, WHEEL, WHEEL, PM_REMOVE), 0);
        DispatchMessageW(&m);
        let mut a = APP.take().unwrap();
        wait(&mut a);
        assert_eq!(a.current().brightness, Some(61));
        assert!(a.cfg.changes.is_empty());
        APP.set(Some(a));
        let start = std::time::Instant::now();
        while APP.with_borrow(|a| a.as_ref().unwrap().cfg.changes.is_empty()) {
            assert!(start.elapsed().as_secs() < 4, "history timer did not fire");
            if PeekMessageW(&mut m, hwnd, WM_TIMER, WM_TIMER, PM_REMOVE) != 0
                && m.wParam == timeline::TIMER
            {
                DispatchMessageW(&m);
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        APP.with_borrow(|a| {
            let a = a.as_ref().unwrap();
            assert_eq!(a.cfg.changes.len(), 1);
            let value = &a.cfg.changes[0];
            assert_eq!((value.before, value.after), (Some(56), 61));
            assert_eq!(a.jobs, 0);
        });
        dispatch(Act::Nav(Page::Auto));
        dispatch(Act::Edit(Dialog::Schedule(0)));
        let plan = child(hwnd, id_for(Act::PlanSlider(0)));
        wheel(plan);
        APP.with_borrow(|a| assert_eq!(a.as_ref().unwrap().field(5), "55"));
        SendMessageW(plan, TBM_SETPOS, 0, 72);
        SendMessageW(hwnd, WM_HSCROLL, 8, plan as isize);
        APP.with_borrow(|a| {
            let a = a.as_ref().unwrap();
            assert_eq!(a.field(5), "72");
            assert_eq!(a.jobs, 0);
            assert_eq!(a.current().brightness, Some(61));
        });
        dispatch(Act::Cancel);
        dispatch(Act::Nav(Page::Home));
        let slider = child(hwnd, id_for(Act::Slider(0)));
        SendMessageW(slider, TBM_SETPOS, 0, 39);
        SendMessageW(hwnd, WM_HSCROLL, 8, slider as isize);
        let mut a = APP.with_borrow_mut(Option::take).unwrap();
        wait(&mut a);
        assert_eq!(a.current().brightness, Some(39));
        assert_eq!(a.current().contrast, Some(60));
        APP.set(Some(a));
        dispatch(Act::MonitorHistory);
        dispatch(Act::RestoreValue(0));
        assert_eq!(GetFocus(), child(hwnd, id_for(Act::Cancel) + 1));
        let confirm = child(hwnd, id_for(Act::ConfirmRestore));
        assert_eq!(GetParent(confirm), hwnd);
        assert_ne!(IsWindowEnabled(hwnd), 0);
        // Two queued notifications from the same native button must not
        // activate navigation after the first one closes the question.
        SendMessageW(confirm, WM_LBUTTONDOWN, 1, 10 | (10 << 16));
        SendMessageW(confirm, WM_LBUTTONUP, 0, 10 | (10 << 16));
        SendMessageW(confirm, BM_CLICK, 0, 0);
        for _ in 0..2 {
            assert_ne!(PeekMessageW(&mut m, hwnd, CLICK, CLICK, PM_REMOVE), 0);
            DispatchMessageW(&m);
            APP.with_borrow(|a| {
                let a = a.as_ref().unwrap();
                assert!(a.dialog.is_none());
                assert_eq!(a.page, Page::History);
                assert_eq!(a.jobs, 1);
            });
        }
        let mut a = APP.take().unwrap();
        wait(&mut a);
        assert_eq!(a.current().brightness, Some(61));
        assert!(a.cfg.changes[0].restored);
        APP.set(Some(a));
        event(|a| {
            let p = &mut a.cfg.profiles[0];
            p.inputs.clear();
            p.levels.insert("demo-2".into(), [None, None, Some(0)]);
            Ok(true)
        });
        SendMessageW(hwnd, WM_HOTKEY, 1, 0);
        let mut a = APP.take().unwrap();
        assert_eq!(a.jobs, 1);
        wait(&mut a);
        assert_eq!(a.panels[1].volume, Some(0));
        assert_eq!(IsWindowVisible(hwnd), 0);
        DestroyWindow(hwnd);
        UnregisterClassW(class.lpszClassName, instance);
        let (font, _) = FONT.replace((null_mut(), 0));
        if !font.is_null() {
            DeleteObject(font);
        }
    }
}

#[test]
fn nested_group_saved_only_with_the_sync_rule() {
    let mut a = simulated();
    for commit in [false, true] {
        a.action(Act::Edit(Dialog::Sync)).unwrap();
        a.put(2, 1);
        a.put(3, 60);
        a.action(Act::NewSyncGroup).unwrap();
        a.put(0, "Studio");
        a.put(2, 1);
        a.put(3, 1);
        a.action(Act::Save).unwrap();
        assert_eq!(a.dialog, Some(Dialog::Sync));
        assert_eq!(a.field(3), "60");
        assert_eq!(a.members(a.field(1)).len(), 2);
        assert!(a.cfg.groups.is_empty());
        a.action(if commit { Act::Save } else { Act::Cancel })
            .unwrap();
        assert_eq!(a.cfg.groups.len(), usize::from(commit));
        assert_eq!(a.cfg.sync.is_some(), commit);
        assert_eq!(a.jobs, 0);
    }
}

#[test]
fn api_demo_reads_synthetic_profiles_without_registering_a_service() {
    let mut a = simulated();
    a.begin_tester(true);
    a.action(Act::TryApi(1)).unwrap();
    assert!(a.field(0).contains("notebook"));
    assert_eq!(a.jobs, 0);
    check_page(&a);
    a.action(Act::TryApi(2)).unwrap();
    assert!(a.field(0).contains("brightness"));
    assert!(!a.field(0).contains("unit_code"));
    assert_eq!(a.jobs, 0);
}

#[test]
fn diagnostic_units_and_missing_data() {
    let mut a = simulated();
    a.cfg.lang = "de".into();
    a.action(Act::Inspect(None)).unwrap();
    wait(&mut a);
    assert_eq!(a.reading(172), "89 kHz");
    assert_eq!(a.reading(174), "59,9 Hz");
    assert_eq!(a.reading(204), "Englisch");
    assert_eq!(a.reading(192), "1.234 Std.");
    a.info.values.insert(192, Some((4, 256)));
    assert_eq!(a.reading(192), "—");
    a.info.values.insert(174, Some((65535, 65535)));
    assert_eq!(a.reading(174), "—");
    a.info.values.insert(201, Some((0, 0)));
    assert_eq!(a.reading(201), "—");
}

#[test]
fn template_preview_and_save_only_use_shared_inputs() {
    let mut a = simulated();
    a.cfg.profiles.clear();
    a.cfg.devices.clear();
    a.panels[1].ports = vec![15, 18];
    a.panels[2].blocked = true;
    a.action(Act::Edit(Dialog::Templates)).unwrap();
    check_page(&a);
    assert_eq!(a.templates().len(), 2);
    a.action(Act::Save).unwrap();
    assert_eq!(a.cfg.profiles.len(), 2);
    assert!(
        a.cfg
            .profiles
            .iter()
            .all(|p| p.inputs.len() == 3 && !p.inputs.contains_key("demo-3"))
    );
    assert_eq!(a.jobs, 0);
}

#[test]
fn confirmation_keeps_the_draft_until_a_second_deliberate_action() {
    for language in ["de", "en", "fr", "es"] {
        let mut a = simulated();
        a.cfg.lang = language.into();
        let initial = a.cfg.clone();
        a.action(Act::Edit(Dialog::Profile(0))).unwrap();
        a.put(0, "Draft");
        assert!(a.action(Act::ConfirmRemove).is_err());
        a.action(Act::Remove).unwrap();
        check_page(&a);
        assert_eq!(a.cfg, initial);
        assert!(a.action(Act::Save).is_err());
        a.action(Act::Cancel).unwrap();
        assert_eq!(a.field(0), "Draft");
        assert_eq!(a.cfg, initial);
        a.action(Act::Remove).unwrap();
        a.action(Act::ConfirmRemove).unwrap();
        assert_eq!(a.cfg.profiles.len(), 2);
        assert!(a.dialog.is_none());
        assert_eq!(a.jobs, 0);
    }
}
#[test]
fn dependent_plans_stop_without_falling_back_to_all_monitors() {
    let mut a = simulated();
    a.cfg.plans.push(workspace::Schedule {
        name: "Test".into(),
        enabled: true,
        time: "09:00".into(),
        days: 127,
        profile: "notebook".into(),
        ..Default::default()
    });
    a.action(Act::Edit(Dialog::Profile(0))).unwrap();
    a.action(Act::Remove).unwrap();
    assert!(a.deletion().unwrap().2);
    a.action(Act::ConfirmRemove).unwrap();
    assert!(!a.cfg.plans[0].enabled);
    assert_eq!(a.cfg.plans[0].profile, "notebook");
}
#[test]
fn windows_wait_screen_never_contains_demo_devices_or_enables_writes() {
    let mut a = simulated();
    a.real = true;
    a.panels = App::waiting();
    a.cfg = Config::default();
    a.merge_ports();
    assert!(a.cfg.devices.is_empty());
    assert!(!a.can_write());
    assert!(a.cli(&["--diagnose".into()]).is_err());
    assert!(a.action(Act::Unlock).is_err());
    assert!(a.action(Act::Run(0)).is_err());
    a.busy = true;
    let loading = Scene::compose(&a, 1120, 756);
    assert!(loading.nodes.iter().all(|n| !n.enabled));
    a.busy = false;
    let scene = Scene::compose(&a, 1120, 756);
    assert!(scene.nodes.iter().all(|n| !n.enabled
        || matches!(
            n.action,
            Act::Refresh | Act::Mode | Act::Nav(_) | Act::ModeSettings
        )));
    assert_eq!(a.jobs, 0);
}

#[test]
fn dpi_transitions_on_hidden_window() {
    unsafe {
        let _session = vector::Session::start();
        InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_BAR_CLASSES,
        });
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            lpszClassName: w!("DDCFlow.ScaleTest"),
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
            1120,
            756,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        assert!(!hwnd.is_null());
        let mut a = App::new(hwnd, true);
        sync(&mut a);
        APP.set(Some(a));

        let change = |dpi: i32, width, height| {
            let outer = RECT {
                right: px(width, dpi),
                bottom: px(height, dpi),
                ..Default::default()
            };
            SendMessageW(
                hwnd,
                WM_DPICHANGED,
                dpi as usize * 0x10001,
                (&outer as *const RECT) as isize,
            );
            let mut r = RECT::default();
            GetClientRect(hwnd, &mut r);
            assert_eq!((r.right, r.bottom), (outer.right, outer.bottom));
            assert_eq!(scale::window(hwnd), dpi);
            let (font, font_dpi) = FONT.get();
            let mut lf = LOGFONTW::default();
            assert!(
                GetObjectW(
                    font,
                    size_of::<LOGFONTW>() as i32,
                    (&mut lf as *mut LOGFONTW).cast()
                ) > 0
            );
            assert_eq!((font_dpi, lf.lfHeight), (dpi, -px(14, dpi)));
            CURRENT.with_borrow(|s| {
                assert_eq!(s.h, height);
                for (i, n) in s.nodes.iter().enumerate() {
                    let h = child(hwnd, i + 1);
                    assert_eq!(scale::window(h), dpi);
                    assert_ne!(GetWindowRect(h, &mut r), 0);
                    MapWindowPoints(null_mut(), hwnd, (&mut r as *mut RECT).cast(), 2);
                    assert_eq!(
                        (r.left, r.top, r.right - r.left, r.bottom - r.top),
                        scale::bounds(n.rect, dpi),
                        "{dpi} {:?}",
                        n.action
                    );
                }
            });
        };
        let measures =
            || CURRENT.with_borrow(|s| s.nodes.iter().map(|n| n.rect).collect::<Vec<_>>());
        change(96, 1120, 756);
        let reference = measures();
        let levels = [96, 110, 120, 144, 168, 192, 216, 240, 288, 384, 96];
        for dpi in levels {
            change(dpi, 1120, 756);
            assert_eq!(measures(), reference);
            paint::window_frame(hwnd, &format!("dpi-{}-Home", (dpi * 100 + 48) / 96));
        }
        let slider = child(
            hwnd,
            CURRENT.with_borrow(|s| {
                s.nodes
                    .iter()
                    .position(|n| n.action == Act::Slider(0))
                    .unwrap()
                    + 1
            }),
        );
        for dpi in [96, 120, 144, 168, 192, 240, 288, 384] {
            change(dpi, 1120, 756);
            let mut r = RECT::default();
            GetClientRect(slider, &mut r);
            let width = r.right as isize;
            SendMessageW(slider, WM_LBUTTONDOWN, 1, 0);
            assert_eq!(SendMessageW(slider, TBM_GETPOS, 0, 0), 0);
            SendMessageW(slider, WM_MOUSEMOVE, 1, width);
            assert_eq!(SendMessageW(slider, TBM_GETPOS, 0, 0), 100);
            SendMessageW(slider, WM_MOUSEMOVE, 1, width / 2);
            assert_eq!(SendMessageW(slider, TBM_GETPOS, 0, 0), 50);
            APP.with_borrow(|a| assert_eq!(a.as_ref().unwrap().jobs, 0));
            SendMessageW(slider, WM_LBUTTONUP, 0, width / 2);
            let mut a = APP.with_borrow_mut(Option::take).unwrap();
            assert!(a.jobs <= 1);
            wait(&mut a);
            assert_eq!(a.current().brightness, Some(50));
            APP.set(Some(a));
        }
        change(96, 1120, 756);
        event(|a| {
            a.notice.clear();
            Ok(true)
        });
        dispatch(Act::Nav(Page::Auto));
        dispatch(Act::Edit(Dialog::Vacation));
        let dates = measures();
        for dpi in levels {
            change(dpi, 1120, 756);
            assert_eq!(measures(), dates);
        }
        change(144, 1120, 756);
        paint::window_frame(hwnd, "dpi-150-Vacation");
        let month = || APP.with_borrow(|app| app.as_ref().unwrap().calendar.unwrap().month);
        let before = month();
        let (x, y, _, _) = CURRENT.with_borrow(|s| scale::bounds(s.calendar_area.unwrap(), 144));
        let mut pt = POINT {
            x: x + 32,
            y: y + 32,
        };
        ClientToScreen(hwnd, &mut pt);
        let coords = pt.x as u16 as isize | ((pt.y as u16 as isize) << 16);
        let turn = || SendMessageW(hwnd, WM_MOUSEWHEEL, (-60i16 as u16 as usize) << 16, coords);
        turn();
        assert_eq!(month(), before);
        turn();
        assert_eq!(month(), before.shifted_month(1).unwrap());
        APP.with_borrow(|app| {
            let a = app.as_ref().unwrap();
            assert_eq!((a.scroll, a.jobs), (0, 0));
        });
        dispatch(Act::Cancel);
        dispatch(Act::Edit(Dialog::Rule(0)));
        dispatch(Act::PickProgram);
        let picker = measures();
        for dpi in levels {
            change(dpi, 1120, 756);
            assert_eq!(measures(), picker);
        }
        change(168, 750, 540);
        paint::window_frame(hwnd, "dpi-175-Programs");
        let field = CURRENT
            .with_borrow(|s| {
                s.nodes
                    .iter()
                    .position(|n| n.action == Act::Field(program_list::SEARCH))
            })
            .unwrap();
        SetWindowTextW(child(hwnd, field + 1), w!("Studio"));
        SendMessageW(hwnd, FILTER, 0, 0);
        dispatch(Act::Programs(program_list::Action::Step(1)));
        dispatch(Act::Programs(program_list::Action::Accept));
        APP.with_borrow(|a| {
            let a = a.as_ref().unwrap();
            assert_eq!(a.field(0), "studio-agent.exe");
            assert_eq!(a.jobs, 0);
        });
        dispatch(Act::Cancel);
        // Keep physical dimensions while changing logical dimensions.
        change(120, 896, 605);
        for (w, h) in [(750, 540), (960, 650), (1120, 756)] {
            change(120, w, h);
            for (p, _, _) in view::PAGES {
                dispatch(Act::Nav(p));
                change(120, w, h);
                paint::window_frame(hwnd, &format!("dpi-125-{w}-{p:?}"));
            }
        }
        dispatch(Act::Nav(Page::Diagnostics));
        dispatch(Act::Inspect(None));
        let mut a = APP.with_borrow_mut(Option::take).unwrap();
        wait(&mut a);
        sync(&mut a);
        APP.set(Some(a));
        change(144, 750, 540);
        paint::window_frame(hwnd, "dpi-150-Readings");
        dispatch(Act::Nav(Page::Controls));
        dispatch(Act::Tab(2));
        change(144, 1120, 756);
        paint::window_frame(hwnd, "dpi-150-Symbols");
        dispatch(Act::Nav(Page::Profiles));
        dispatch(Act::Edit(Dialog::Profile(0)));
        change(168, 750, 540);
        paint::window_frame(hwnd, "dpi-175-Editor");
        dispatch(Act::Cancel);
        // Keep all controls reachable even on a short, heavily scaled desktop.
        let small = RECT {
            right: 1366,
            bottom: 650,
            ..Default::default()
        };
        SendMessageW(
            hwnd,
            WM_DPICHANGED,
            192 * 0x10001,
            (&small as *const RECT) as isize,
        );
        assert_eq!(scale::requested(hwnd), 192);
        assert!(scale::window(hwnd) < 192);
        CURRENT.with_borrow(|s| assert!(s.h >= 540 && s.w >= 540));
        change(192, 1120, 756);
        dispatch(Act::Nav(Page::Inputs));
        let edit = || {
            child(
                hwnd,
                CURRENT.with_borrow(|s| {
                    s.nodes
                        .iter()
                        .position(|n| n.action == Act::Field(0))
                        .unwrap()
                        + 1
                }),
            )
        };
        SetWindowTextW(edit(), w!("Studio"));
        for dpi in levels {
            change(dpi, 750, 540);
            let start = || {
                let mut r = RECT::default();
                GetWindowRect(edit(), &mut r);
                assert_eq!(SendMessageW(edit(), EM_GETMARGINS, 0, 0), 0);
                r.left + (SendMessageW(edit(), EM_POSFROMCHAR, 0, 0) as i16 as i32)
            };
            let x = start();
            dispatch(Act::SourceSerial(0));
            assert_eq!(start(), x);
            assert_eq!(content(edit()), "Studio");
            APP.with_borrow(|a| {
                let a = a.as_ref().unwrap();
                assert!(a.nav_dirty);
                assert_eq!(a.jobs, 0);
            });
        }
        dispatch(Act::SourceCancel(0));
        dispatch(Act::Nav(Page::Auto));
        dispatch(Act::Edit(Dialog::Schedule(0)));
        for dpi in levels {
            change(dpi, 920, 820);
            let plan = child(
                hwnd,
                CURRENT.with_borrow(|s| {
                    s.nodes
                        .iter()
                        .position(|n| n.action == Act::PlanSlider(0))
                        .unwrap()
                        + 1
                }),
            );
            let mut rect = RECT::default();
            GetClientRect(plan, &mut rect);
            SendMessageW(plan, WM_LBUTTONDOWN, 1, (rect.right / 2) as isize);
            SendMessageW(plan, WM_LBUTTONUP, 0, (rect.right / 2) as isize);
            APP.with_borrow(|a| {
                let a = a.as_ref().unwrap();
                assert_eq!(a.field(5), "50");
                assert_eq!(a.jobs, 0);
            });
            dispatch(Act::Plan(planner::Action::Clock(false)));
            assert_eq!(
                content(child(
                    hwnd,
                    CURRENT.with_borrow(|s| s
                        .nodes
                        .iter()
                        .position(|n| n.action == Act::Field(1))
                        .unwrap()
                        + 1)
                )),
                "08:00"
            );
            dispatch(Act::Plan(planner::Action::Clock(false)));
        }

        dispatch(Act::Cancel);
        dispatch(Act::Nav(Page::Settings));
        let position = || APP.with_borrow(|a| a.as_ref().unwrap().scroll);
        for (i, dpi) in [96, 120, 168, 384].into_iter().enumerate() {
            event(|a| {
                a.cfg.lang = lang::NAMES[i].into();
                a.cfg.theme = if i % 2 == 0 { "light" } else { "dark" }.into();
                a.scroll = 0;
                Ok(true)
            });
            change(dpi, 750, 540);
            let handles = || {
                CURRENT.with_borrow(|s| {
                    (1..=s.nodes.len())
                        .map(|id| child(hwnd, id))
                        .collect::<Vec<_>>()
                })
            };
            let before = handles();
            let limit = CURRENT.with_borrow(Scene::limit);
            let screen = GetDC(hwnd);
            let dc = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, px(750, dpi), px(540, dpi));
            let old = SelectObject(dc, bitmap);
            ReleaseDC(hwnd, screen);
            for (delta, expected) in [
                (120, 0),
                (-120, 74),
                (-32000, limit),
                (-120, limit),
                (120, limit - 74),
                (32000, 0),
            ] {
                let previous = position();
                ValidateRect(hwnd, null());
                ValidateRect(before[0], null());
                scroll::wheel(delta);
                assert_eq!(position(), expected);
                assert_eq!(before, handles());
                if previous == expected {
                    assert_eq!(GetUpdateRect(hwnd, null_mut(), 0), 0);
                }
                assert_eq!(GetUpdateRect(before[0], null_mut(), 0), 0);
                CURRENT.with_borrow(|s| {
                    for (id, n) in s.nodes.iter().enumerate() {
                        if n.rect.1 + n.rect.3 <= 0 || n.rect.1 >= 540 {
                            continue;
                        }
                        let h = before[id];
                        let mut r = RECT::default();
                        GetWindowRect(h, &mut r);
                        MapWindowPoints(null_mut(), hwnd, (&mut r as *mut RECT).cast(), 2);
                        assert_eq!(
                            (r.left, r.top, r.right - r.left, r.bottom - r.top),
                            scale::bounds(n.rect, dpi)
                        );
                        assert_eq!(content(h), n.name);
                    }
                });
                if expected == limit {
                    paint::render_into(hwnd, 0, dc);
                    assert_eq!(
                        GetPixel(dc, px(175, dpi), px(7, dpi)),
                        CURRENT.with_borrow(|s| paint::bgr(s.colors.bg))
                    );
                }
            }
            SelectObject(dc, old);
            DeleteObject(bitmap);
            DeleteDC(dc);
            scroll::ANIMATE.set(true);
            scroll::wheel(-120);
            assert_eq!(position(), 0);
            let now = std::time::Instant::now();
            scroll::frame(now + std::time::Duration::from_millis(32));
            assert!((1..74).contains(&position()));
            scroll::frame(now + std::time::Duration::from_millis(140));
            assert_eq!(position(), 74);
            scroll::wheel(-120);
            dispatch(Act::Nav(Page::Profiles));
            scroll::frame(now + std::time::Duration::from_secs(1));
            assert_eq!(position(), 0);
            scroll::ANIMATE.set(false);
            dispatch(Act::Edit(Dialog::Profile(0)));
            let field = edit();
            SetWindowTextW(field, w!("Studio"));
            SendMessageW(field, EM_SETSEL, 1, 4);
            scroll::wheel(-240);
            assert_eq!(field, edit());
            assert_eq!(content(field), "Studio");
            assert_eq!(SendMessageW(field, EM_GETSEL, 0, 0), 1 + (4 << 16));
            dispatch(Act::Cancel);
            dispatch(Act::Nav(Page::Settings));
            APP.with_borrow(|a| assert_eq!(a.as_ref().unwrap().jobs, 0));
        }
        // Exercise the real timer route as well as deterministic frame times.
        scroll::ANIMATE.set(true);
        let from = position();
        scroll::wheel(-120);
        let start = std::time::Instant::now();
        let mut message = MSG::default();
        while position() != from + 74 {
            assert!(start.elapsed().as_secs() < 3);
            if PeekMessageW(&mut message, hwnd, WM_TIMER, WM_TIMER, PM_REMOVE) != 0
                && message.wParam == scroll::TIMER
            {
                DispatchMessageW(&message);
            } else {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(
            PeekMessageW(&mut message, hwnd, WM_TIMER, WM_TIMER, PM_REMOVE) == 0
                || message.wParam != scroll::TIMER
        );
        scroll::ANIMATE.set(false);
        // The window must survive a failed exit and save the newest
        // synthetic options on a subsequent close.
        let root = store::test_root();
        let store = store::Store::isolated(root.path());
        std::fs::create_dir_all(store.file(false)).unwrap();
        let file = store.file(false);
        event(|a| {
            a.store = store;
            a.cfg.shortcuts = false;
            a.cfg.api = false;
            a.action(Act::Toggle("hide"))?;
            Ok(true)
        });
        SendMessageW(hwnd, FINISH, 0, 0);
        assert_ne!(IsWindow(hwnd), 0);
        assert_eq!(IsWindowVisible(hwnd), 0);
        APP.with_borrow(|app| assert!(app.as_ref().unwrap().error));
        std::fs::remove_dir(&file).unwrap();
        dispatch(Act::Toggle("showChangelogOnUpdate"));
        SendMessageW(hwnd, FINISH, 0, 0);
        assert_eq!(IsWindow(hwnd), 0);
        let a = APP.take().unwrap();
        assert_eq!(a.jobs, 0);
        assert_eq!(a.store.load(false).unwrap(), a.cfg);
        UnregisterClassW(class.lpszClassName, instance);
        DeleteObject(FONT.replace((null_mut(), 0)).0);
    }
}

#[test]
fn diagnostics_require_a_read_and_validate_codes_before_submission() {
    let mut a = simulated();
    a.action(Act::Nav(Page::Diagnostics)).unwrap();
    let actions = |a: &App| {
        Scene::compose(a, 750, 540)
            .nodes
            .into_iter()
            .filter(|n| n.enabled)
            .map(|n| n.action)
            .collect::<Vec<_>>()
    };
    assert!(!actions(&a).contains(&Act::Copy));
    for n in [16, 18, 96, 98] {
        assert!(actions(&a).contains(&Act::Inspect(Some(n))));
    }
    for (input, allowed) in [
        ("", false),
        ("0x04", false),
        ("0x73", false),
        ("0x13", false),
        ("256", false),
        ("96", true),
        ("0x10", true),
    ] {
        a.put(0, input);
        assert_eq!(actions(&a).contains(&Act::Manual), allowed);
        assert_eq!(a.jobs, 0);
    }
    a.action(Act::Inspect(None)).unwrap();
    wait(&mut a);
    let count = a.info.values.len();
    assert!(actions(&a).contains(&Act::Copy));
    assert!(actions(&a).contains(&Act::More));
    assert!(a.field(0).is_empty());
    a.put(0, "0x10");
    a.action(Act::Manual).unwrap();
    wait(&mut a);
    assert_eq!(a.info.values.len(), count);
    let first = a.selected;
    let second = (first + 1) % a.panels.len();
    a.action(Act::Select(second)).unwrap();
    assert!(a.info.values.is_empty());
    a.action(Act::Inspect(Some(0x10))).unwrap();
    wait(&mut a);
    assert_eq!(a.info.values.len(), 1);
    a.action(Act::Select(first)).unwrap();
    assert_eq!(a.info.values.len(), count);
    assert_eq!(a.jobs, 0);
    a.action(Act::More).unwrap();
    check_page(&a);
    a.panels[a.selected].blocked = true;
    assert!(!actions(&a).contains(&Act::Manual));
    assert!(!actions(&a).contains(&Act::Inspect(None)));
}

#[test]
fn direct_control_and_background_access_are_independent() {
    use engine::Job;
    let mut a = simulated();
    let (out, requests) = std::sync::mpsc::channel();
    let (_responses, incoming) = std::sync::mpsc::channel();
    a.worker.send = out;
    a.worker.receive = incoming;
    a.real = true;
    a.store.sandbox = false;
    a.cfg.api = false;
    a.cfg.shortcuts = false;
    a.read_only_start = true;
    a.allow_manual();
    assert!(a.set_level(0, 42).is_err());
    assert!(a.wheel(1, 120).is_err());
    a.read_only_start = false;
    a.allow_manual();
    assert!(a.can_write() && !a.can_automate());
    assert!(a.cli(&["--profile-id".into(), "notebook".into()]).is_err());
    assert!(requests.try_recv().is_err());
    a.set_level(0, 42).unwrap();
    assert!(
        matches!(requests.try_recv(),Ok(Job::Apply(items)) if items.len()==1 && items[0].levels==[Some(42),None,None])
    );
    a.wheel(1, 60).unwrap();
    assert!(requests.try_recv().is_err());
    a.wheel(1, 60).unwrap();
    assert!(
        matches!(requests.try_recv(),Ok(Job::Adjust(ids,0,5,None)) if ids == [a.current().id.clone()])
    );
    assert!(requests.try_recv().is_err());
}

#[test]
fn schedule_draft_preview_and_local_search_never_send_device_commands() {
    use planner::Action::{Clock, Find, Hour, Minute, Period, Place, Profile, Value};
    let mut a = simulated();
    a.action(Act::Nav(Page::Auto)).unwrap();
    a.edit(Dialog::Schedule(0));
    a.put(0, "Studio");
    let (p, loc, _) = a.preview_plan(0).unwrap();
    assert!(loc.is_none());
    assert_eq!(p.days, 31);
    assert_eq!(p.time, "08:00");
    assert_eq!(p.levels, [Some(50), None, None]);
    a.plan_action(Clock(false)).unwrap();
    a.plan_action(Hour(17)).unwrap();
    a.plan_action(Minute(20)).unwrap();
    a.plan_clock(false, 120).unwrap();
    check_page(&a);
    a.plan_action(Clock(false)).unwrap();
    a.plan_action(Period(96)).unwrap();
    a.plan_action(Value(1)).unwrap();
    a.plan_wheel(1, 60).unwrap();
    a.plan_wheel(1, 60).unwrap();
    let (p, _, _) = a.preview_plan(0).unwrap();
    assert_eq!(
        (p.time.as_str(), p.days, p.levels),
        ("17:21", 96, [Some(50), Some(55), None])
    );
    a.plan_action(Period(0)).unwrap();
    assert!(!a.preview_plan(0).unwrap().0.date.is_empty());
    a.plan_action(Period(127)).unwrap();
    a.plan_action(Profile(true)).unwrap();
    assert_eq!(a.preview_plan(0).unwrap().0.profile, a.cfg.profiles[0].id);
    a.plan_action(Profile(false)).unwrap();
    a.put(10, -1);
    assert_eq!(a.preview_plan(0).err(), Some("needLocation"));
    a.plan_action(Find).unwrap();
    a.plan_action(planner::Action::Page(true)).unwrap();
    a.put(planner::FIND, "Muenchen");
    check_page(&a);
    let s = Scene::compose(&a, 1120, 950);
    let city = s
        .nodes
        .iter()
        .find(|n| matches!(n.action, Act::Plan(Place(_))))
        .unwrap();
    assert!(city.name.starts_with("München"));
    a.action(city.action).unwrap();
    let (p, loc, when) = a.preview_plan(0).unwrap();
    assert!(loc.is_some() && !when.is_empty());
    assert_eq!(p.time, "17:21");
    assert!(a.cfg.location.is_none());
    a.action(Act::Save).unwrap();
    assert_eq!(a.cfg.plans[0].sun, -1);
    assert_eq!(a.cfg.location, loc);
    assert_eq!(a.jobs, 0);
}

#[test]
fn fades_across_midnight_conflict_only_on_shared_values() {
    let a = simulated();
    let first = workspace::Schedule {
        enabled: true,
        time: "23:50".into(),
        days: 127,
        levels: [Some(25), None, None],
        fade: 30,
        ..Default::default()
    };
    let mut second = workspace::Schedule {
        time: "00:05".into(),
        fade: 0,
        ..first.clone()
    };
    let hits =
        |p: &workspace::Schedule| calendar::overlaps(&a, &first, p, None, ("2027-01-01", 60));
    assert!(hits(&second));
    second.levels = [None, Some(60), None];
    assert!(!hits(&second));
    second.levels = first.levels;
    second.time = "00:21".into();
    assert!(!hits(&second));
}

#[test]
fn storage_change_can_be_found_by_the_new_file_name_in_every_language() {
    let mut a = simulated();
    a.action(Act::Nav(Page::News)).unwrap();
    for code in lang::NAMES {
        a.cfg.lang = code.into();
        a.put(0, "Settings.json");
        let scene = Scene::compose(&a, 750, 540);
        assert!(
            scene.shapes.iter().any(|s| matches!(s,
                view::Shape::CopyArea(_, text) if text.contains("Settings.json")
            )),
            "{code}"
        );
    }
}

#[test]
fn filtered_releases_keep_the_unfiltered_expansion_state() {
    let mut a = simulated();
    a.cfg.lang = "de".into();
    a.action(Act::Nav(Page::News)).unwrap();
    assert!(a.history_expanded(0));
    a.action(Act::HistoryEntry(0)).unwrap();
    a.put(0, "Farbmuster");
    assert!(a.history_expanded(0));
    let s = Scene::compose(&a, 1120, 756);
    assert_eq!(
        s.nodes
            .iter()
            .filter(|n| matches!(n.action, Act::HistoryEntry(_)))
            .count(),
        1
    );
    let joined = s
        .shapes
        .iter()
        .filter_map(|s| match s {
            view::Shape::Text(_, text, ..) => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ");
    assert!(joined.contains("Farbmuster") && !joined.contains("Automatik gibst"));
    assert!(!joined.contains("Sonnenaufgang"));
    a.action(Act::HistoryEntry(0)).unwrap();
    a.put(0, "Behoben");
    assert!(a.history_expanded(0));
    a.action(Act::ClearHistorySearch).unwrap();
    assert!(!a.history_expanded(0));
    assert_eq!(paint::match_spans("Ä Öö", "ö", 14, 400).len(), 2);
    assert!(paint::match_spans("Ä Öö", "", 14, 400).is_empty());
}
#[test]
fn fractional_wheel_movement_stays_with_its_device() {
    let mut a = simulated();
    a.wheel(1, 60).unwrap();
    a.selected = 1;
    a.wheel(1, 60).unwrap();
    assert_eq!(a.jobs, 0);
    a.wheel(1, 60).unwrap();
    assert_eq!(a.jobs, 1);
    wait(&mut a);
}

#[test]
fn report_excludes_user_strings_and_private_vcp_even_for_single_reads() {
    let mut a = simulated();
    a.action(Act::Nav(Page::Diagnostics)).unwrap();
    a.action(Act::Inspect(None)).unwrap();
    wait(&mut a);
    let id = a.current().id.clone();
    a.cfg
        .devices
        .get_mut(&id)
        .unwrap()
        .labels
        .insert(15, "PrivateLabel".into());
    a.panels[a.selected].unit_code = "TestSerial".into();
    a.panels[a.selected].model = "UserModel".into();
    a.info.record(96, Ok((15, 255)));
    for code in [0xbd, 0xc6, 0xc8, 0xde, 0xe0, 0xff] {
        a.info.codes.push(code);
        a.info.record(code, Ok((42422, 65535)));
    }
    a.info.record(0x12, Err(31));
    let report = a.report_text().unwrap();
    let data: serde_json::Value = serde_json::from_str(&report).unwrap();
    assert_eq!(data["readings"]["0x12"]["Err"], 31);
    assert_eq!(data["readings"]["0x60"]["Ok"][0], 15);
    for text in [
        id.as_str(),
        "PrivateLabel",
        "TestSerial",
        "UserModel",
        "42422",
        "0xBD",
        "0xC6",
        "0xC8",
        "0xDE",
        "0xE0",
        "0xFF",
    ] {
        assert!(!report.contains(text));
    }
    a.action(Act::Report).unwrap();
    check_page(&a);
    a.action(Act::Inspect(Some(0x12))).unwrap();
    wait(&mut a);
    assert!(a.info.errors.is_empty());
    assert!(a.info.batch);
    a.action(Act::Select(1)).unwrap();
    assert!(!a.report_open && a.report_text().is_none());
}
#[test]
fn late_read_does_not_restore_data_after_leaving_diagnostics() {
    let mut a = simulated();
    a.action(Act::Nav(Page::Diagnostics)).unwrap();
    a.action(Act::Inspect(None)).unwrap();
    a.action(Act::Nav(Page::Home)).unwrap();
    wait(&mut a);
    assert!(a.info.values.is_empty());
}

#[test]
fn cancelling_a_profile_is_side_effect_free() {
    let mut a = simulated();
    a.cfg.confirm = true;
    let before = a.cfg.clone();
    assert_eq!(a.action(Act::Run(1)), Err("declined"));
    assert_eq!(a.jobs, 0);
    assert_eq!(a.cfg, before);
}
#[test]
fn skipping_and_undoing_an_entry_roundtrip_the_exact_day() {
    let mut a = simulated();
    a.page = Page::Auto;
    a.cfg.plans.push(workspace::Schedule {
        name: "Test".into(),
        time: "08:00".into(),
        days: 127,
        enabled: true,
        levels: [Some(50), None, None],
        ..Default::default()
    });
    let before = a.cfg.clone();
    a.action(Act::Skip(0)).unwrap();
    let plan = &a.cfg.plans[0];
    assert!(plan.skip && workspace::valid_date(&plan.skip_date));
    let roundtrip: Config = serde_json::from_slice(&serde_json::to_vec(&a.cfg).unwrap()).unwrap();
    assert_eq!(roundtrip.plans[0], *plan);
    check_page(&a);
    a.action(Act::Skip(0)).unwrap();
    assert_eq!(a.cfg.plans, before.plans);
}

#[test]
fn xml_review_preserves_slots_duplicates_and_unsupported_commands() {
    let mut a = simulated();
    a.action(Act::Nav(Page::Profiles)).unwrap();
    a.action(Act::Xml).unwrap();
    check_page(&a);
    assert!(!a.xml_ready());
    a.preview_xml(br#"<settings ClickMonitorDDC="7.2"><set m_editbuffer0="Luma24 s HDMI1" m_editbuffer15="Test" m_editbuffer1="b 10" m_editbuffer4="2 s DP1" m_editbuffer5="s HDMI1"/></settings>"#).unwrap();
    check_page(&a);
    assert_eq!(a.field(1000), "demo-4");
    assert!(a.field(1001).is_empty() && a.field(1002).is_empty());
    assert!(a.field(3002).ends_with('5'));
    assert_eq!(a.xml_selection(), (0, false));
    assert!(a.action(Act::Key(2001)).is_err());
    a.action(Act::Key(2000)).unwrap();
    assert_eq!(a.xml_selection(), (1, true));
    a.action(Act::Save).unwrap();
    assert_eq!(a.cfg.profiles.len(), 4);
    assert_eq!(a.cfg.profiles[3].inputs["demo-4"], Some(17));
    assert!(a.notice.contains('1'));
    assert_eq!(a.jobs, 0);
}
#[test]
fn xml_mapping_requires_one_available_target() {
    let mut a = simulated();
    a.panels[2].model = a.panels[0].model.clone();
    a.panels[1].blocked = true;
    a.preview_xml(br#"<settings ClickMonitorDDC="7.2"><set m_editbuffer0="Nova27Q s HDMI1" m_editbuffer1="Vela24 s DP1"/></settings>"#).unwrap();
    assert!(a.field(1000).is_empty() && a.field(1001).is_empty());
    a.put(1001, "demo-2");
    assert_eq!(a.xml_selection(), (0, false));
    a.put(1000, "demo-1");
    assert_eq!(a.xml_selection(), (1, true));
    a.action(Act::Key(2000)).unwrap();
    assert_eq!(a.xml_selection(), (0, false));
    assert_eq!(a.jobs, 0);
}
#[test]
fn conflict_identifies_the_existing_plan_without_saving() {
    let mut a = simulated();
    a.action(Act::Nav(Page::Auto)).unwrap();
    a.edit(Dialog::Schedule(0));
    a.put(0, "Studio");
    let (plan, _, _) = a.preview_plan(0).unwrap();
    a.cfg.plans.push(plan);
    a.edit(Dialog::Schedule(1));
    a.put(0, "Office");
    assert_eq!(a.preview_plan(1), Err("scheduleOverlap"));
    let scene = Scene::compose(&a, 1120, 756);
    assert!(
        scene
            .shapes
            .iter()
            .any(|s| matches!(s,view::Shape::Text(_,text,..) if text.contains("Studio")))
    );
    assert_eq!(a.cfg.plans.len(), 1);
    assert_eq!(a.jobs, 0);
}

#[test]
fn bound_group_is_protected_and_confirmed_removal_disables_sync_and_plans() {
    let mut a = simulated();
    a.page = Page::Controls;
    a.tab = 1;
    a.cfg.groups.push(workspace::Group {
        id: "screens".into(),
        name: "Studio".into(),
        members: vec!["demo-2".into()],
    });
    a.cfg.sync = Some(("demo-1".into(), "screens".into()));
    a.cfg.plans.push(workspace::Schedule {
        name: "Test".into(),
        time: "08:00".into(),
        days: 127,
        levels: [Some(50), None, None],
        target: "screens".into(),
        enabled: true,
        ..Default::default()
    });
    a.cfg.target = "screens".into();
    a.cfg.middle = false;
    a.edit(Dialog::Group(0));
    check_page(&a);
    assert_eq!(a.action(Act::Remove), Err("groupUsed"));
    assert!(!a.delete_pending);
    a.cfg.target = "pointer".into();
    a.action(Act::Remove).unwrap();
    check_page(&a);
    a.action(Act::Cancel).unwrap();
    assert!(a.cfg.sync.is_some() && a.cfg.plans[0].enabled);
    a.action(Act::Remove).unwrap();
    a.action(Act::ConfirmRemove).unwrap();
    assert!(a.cfg.sync.is_none() && !a.cfg.plans[0].enabled);
    assert!(a.cfg.groups.is_empty());
    assert_eq!(a.cfg.plans[0].target, "screens");
    assert_eq!(a.jobs, 0);
}

#[test]
fn control_tabs_fit_their_labels_in_each_language() {
    let mut a = simulated();
    a.page = Page::Controls;
    for lang in ["de", "en", "fr", "es"] {
        a.cfg.lang = lang.into();
        for width in [750, 820, 960, 1020, 1021, 1120, 1550] {
            let s = Scene::compose(&a, width, 670);
            let tabs = s
                .nodes
                .iter()
                .filter(|n| matches!(n.action, Act::Tab(_)))
                .collect::<Vec<_>>();
            assert_eq!(tabs.len(), 4);
            for n in &tabs {
                assert!(n.rect.2 >= 25 + paint::label_width(&n.value, 13, 600));
                assert!(n.rect.0 + n.rect.2 <= s.x + s.w);
            }
            for pair in tabs.windows(2) {
                let (x, y, w, h) = pair[0].rect;
                let next = pair[1].rect;
                assert!(next.1 >= y + h || next.0 >= x + w);
            }
        }
    }
}

#[test]
fn vacation_dates_are_local_in_the_form_and_inclusive_in_storage() {
    use calendar::Day;
    use datepick::Action::*;
    for (lang, leap) in [
        ("de", "29.02.2096"),
        ("en", "02/29/2096"),
        ("fr", "29/02/2096"),
        ("es", "29/02/2096"),
    ] {
        let mut a = simulated();
        a.cfg.lang = lang.into();
        a.page = view::Page::Auto;
        let original = a.cfg.clone();
        a.edit(Dialog::Vacation);
        let now = Day::from(&today().0).unwrap();
        assert_eq!(a.draft_date(0), Some(now));
        assert_eq!(a.draft_date(1), Some(now.add(6)));
        assert_eq!(datepick::parse(lang, leap), Day::from("2096-02-29"));
        assert!(datepick::parse(lang, "2097-02-29").is_none());
        a.put(0, "2095-12-29");
        a.focus_date(0);
        a.date_action(MonthList).unwrap();
        check_page(&a);
        a.date_action(Move(1)).unwrap();
        a.date_action(Month(2)).unwrap();
        a.date_action(WholeMonth).unwrap();
        assert_eq!(a.field(1), leap);
        assert_eq!(a.vacation_dates().unwrap(), ["2096-02-01", "2096-02-29"]);
        a.date_action(Move(-2)).unwrap();
        a.date_action(Choose(Day::from("2095-12-31").unwrap()))
            .unwrap();
        assert_eq!(a.calendar.unwrap().field, 1);
        assert_eq!(
            a.date_action(Choose(Day::from("2095-12-30").unwrap())),
            Err("dateOrder")
        );
        a.date_action(Move(1)).unwrap();
        a.date_action(Choose(Day::from("2096-01-03").unwrap()))
            .unwrap();
        assert_eq!(a.cfg, original);
        a.action(Act::Save).unwrap();
        assert_eq!(a.cfg.vacation, ["2095-12-31", "2096-01-03"]);
        assert!(a.cfg.paused("2096-01-03"));
        assert!(!a.cfg.paused("2096-01-04"));
        check_page(&a);
        a.edit(Dialog::Vacation);
        a.put(1, "2095-12-30");
        assert_eq!(a.action(Act::Save), Err("dateOrder"));
        a.put(0, "2000-01-01");
        a.put(1, "2000-01-02");
        assert_eq!(a.action(Act::Save), Err("datePast"));
        a.action(Act::Cancel).unwrap();
        a.edit(Dialog::Vacation);
        assert_eq!(a.vacation_dates().unwrap(), ["2095-12-31", "2096-01-03"]);
        a.date_action(Clear).unwrap();
        assert_eq!(a.cfg.vacation, ["", ""]);
        a.edit(Dialog::Schedule(0));
        a.plan_action(planner::Action::Period(0)).unwrap();
        a.date_action(Open(2)).unwrap();
        check_page(&a);
        a.date_action(Choose(Day::from("2096-02-29").unwrap()))
            .unwrap();
        assert!(a.calendar.is_none());
        assert_eq!(a.field(2), leap);
        assert_eq!(a.preview_plan(0).unwrap().0.date, "2096-02-29");
        assert_eq!(a.jobs, 0);
    }
}

#[test]
fn program_picker_filters_without_changing_the_rule_until_chosen() {
    use program_list::{Action::*, Filter as By, SEARCH};
    for lang in ["de", "en", "fr", "es"] {
        let mut a = simulated();
        a.cfg.lang = lang.into();
        a.page = view::Page::Auto;
        let initial = a.cfg.clone();
        a.edit(Dialog::Rule(0));
        a.put(0, "editor.exe");
        a.put(1, a.cfg.profiles[0].id.clone());
        a.put(3, "1");
        let draft = a.fields.clone();
        a.action(Act::PickProgram).unwrap();
        check_page(&a);
        let rows = |a: &App| {
            Scene::compose(a, 1120, 756)
                .nodes
                .into_iter()
                .filter(|n| matches!(n.style, view::Style::Program(_)))
                .map(|n| n.value)
                .collect::<Vec<_>>()
        };
        assert_eq!(rows(&a).len(), 7);
        assert_eq!(rows(&a)[0], "atlas.exe");
        a.program_action(Wheel(-60)).unwrap();
        a.program_action(Wheel(-60)).unwrap();
        let current = Scene::compose(&a, 1120, 756)
            .nodes
            .into_iter()
            .find(|n| n.style == view::Style::Program(true))
            .unwrap();
        assert_eq!(current.value, "demo.exe");
        a.program_action(Page(1)).unwrap();
        assert_eq!(rows(&a).len(), 4);
        a.put(SEARCH, "  StUDio ");
        assert_eq!(rows(&a), ["studio.exe", "studio-agent.exe"]);
        a.program_action(Filter(By::Background)).unwrap();
        assert_eq!(rows(&a), ["studio-agent.exe"]);
        a.program_action(Refresh).unwrap();
        assert_eq!(rows(&a), ["studio-agent.exe"]);
        a.program_action(Filter(By::Windows)).unwrap();
        assert_eq!(rows(&a), ["studio.exe"]);
        a.put(SEARCH, "zzz");
        assert!(rows(&a).is_empty());
        check_page(&a);
        a.program_action(Accept).unwrap();
        assert!(a.program_list.is_some());
        a.action(Act::Cancel).unwrap();
        assert_eq!(a.fields, draft);
        a.action(Act::PickProgram).unwrap();
        a.put(SEARCH, "demo");
        a.program_action(Step(1)).unwrap();
        a.program_action(Accept).unwrap();
        assert!(a.program_list.is_none());
        assert_eq!(a.field(0), "demo-helper.exe");
        assert!(a.field(SEARCH).is_empty());
        assert_eq!(a.field(3), "1");
        assert_eq!(a.cfg, initial);
        a.action(Act::Save).unwrap();
        assert_eq!(a.cfg.rules[0].program, "demo-helper.exe");
        assert!(a.cfg.rules[0].maximized);
        assert_eq!(a.jobs, 0);
    }
}

#[test]
fn access_modes_gate_synchronization_and_external_profiles() {
    use engine::Job;
    let mut a = simulated();
    assert_eq!(a.mode_label(), "simulation");
    let (to_worker, jobs) = std::sync::mpsc::channel();
    let (_from_worker, replies) = std::sync::mpsc::channel();
    a.worker.send = to_worker;
    a.worker.receive = replies;
    a.store.sandbox = false;
    a.cfg.api = false;
    a.cfg.shortcuts = false;
    a.real = true;
    a.cfg.groups.push(workspace::Group {
        id: "screens".into(),
        name: "Studio".into(),
        members: vec!["demo-2".into()],
    });
    a.cfg.sync = Some((a.current().id.clone(), "screens".into()));
    let sync = || Job::Sync {
        source: "demo-1".into(),
        targets: vec!["demo-2".into()],
        group: "Studio".into(),
        restart: true,
    };
    a.read_only_start = true;
    a.allow_manual();
    assert_eq!(a.mode_label(), "readonly");
    assert!(a.action(Act::ManualMode).is_err());
    assert!(a.action(Act::Unlock).is_err());
    assert_eq!(a.send(sync()), Err("realNotice"));
    assert_eq!(a.set_level(0, 51), Err("realNotice"));
    assert!(jobs.try_recv().is_err());
    a.read_only_start = false;
    a.allow_manual();
    assert_eq!(a.mode_label(), "manualMode");
    a.action(Act::ManualMode).unwrap();
    assert!(!a.can_write() && !a.can_automate());
    a.action(Act::ManualMode).unwrap();
    assert_eq!(a.send(sync()), Err("realNotice"));
    a.set_level(0, 51).unwrap();
    assert!(
        matches!(jobs.try_recv(),Ok(Job::Apply(items)) if items.len()==1 && items[0].id=="demo-1")
    );
    a.unlocked = true;
    assert_eq!(a.mode_label(), "activeMode");
    a.set_level(0, 49).unwrap();
    assert!(
        matches!(jobs.try_recv(),Ok(Job::Apply(items)) if items.len()==2 && items[1].id=="demo-2")
    );
    a.cfg.pause = today().0;
    assert_eq!(a.send(sync()), Err("realNotice"));
    a.set_level(0, 55).unwrap();
    assert!(matches!(jobs.try_recv(),Ok(Job::Apply(items)) if items.len()==1));
    a.jobs = 0;
    a.action(Act::Unlock).unwrap();
    assert!(a.can_write() && !a.can_automate());
    a.action(Act::ModeSettings).unwrap();
    for lang in ["de", "en", "fr", "es"] {
        a.cfg.lang = lang.into();
        for (manual, unlocked, fixed) in [
            (true, false, false),
            (true, true, false),
            (false, false, false),
            (false, false, true),
        ] {
            a.manual = manual;
            a.unlocked = unlocked;
            a.read_only_start = fixed;
            check_page(&a);
            let scene = Scene::compose(&a, 750, 540);
            assert!(
                scene
                    .nodes
                    .iter()
                    .any(|n| n.action == Act::ModeSettings && n.value == a.t(a.mode_label()))
            );
            for act in [Act::ManualMode, Act::Unlock] {
                assert!(
                    scene
                        .nodes
                        .iter()
                        .any(|n| n.action == act && n.enabled != fixed)
                );
            }
        }
    }
    assert!(jobs.try_recv().is_err());
}

#[test]
fn rules_toggle_remove_and_disabled_sync_preserve_the_draft() {
    let mut a = simulated();
    a.page = Page::Auto;
    a.tab = 1;
    a.cfg.rules.push(workspace::Rule {
        program: "studio.exe".into(),
        enter: a.cfg.profiles[0].id.clone(),
        ..Default::default()
    });
    a.action(Act::EnableRule(0)).unwrap();
    assert!(a.cfg.rules[0].enabled);
    a.action(Act::EnableRule(0)).unwrap();
    assert!(!a.cfg.rules[0].enabled);
    a.action(Act::DeleteRule(0)).unwrap();
    assert!(a.delete_pending);
    a.action(Act::Cancel).unwrap();
    assert!(a.dialog.is_none() && a.cfg.rules.len() == 1);
    a.action(Act::DeleteRule(0)).unwrap();
    a.action(Act::ConfirmRemove).unwrap();
    assert!(a.cfg.rules.is_empty());
    a.cfg.groups.push(workspace::Group {
        id: "screens".into(),
        name: "Screens".into(),
        members: vec!["demo-2".into()],
    });
    a.cfg.sync = Some(("demo-3".into(), "screens".into()));
    a.edit(Dialog::Sync);
    a.put(2, 0);
    a.action(Act::Save).unwrap();
    assert!(a.cfg.sync.is_none());
    a.edit(Dialog::Sync);
    assert_eq!(
        (a.field(0), a.field(1), a.field(2)),
        ("demo-3", "screens", "0")
    );
    a.put(2, 1);
    a.action(Act::Save).unwrap();
    assert_eq!(a.cfg.sync, Some(("demo-3".into(), "screens".into())));
    assert!(a.cfg.saved_sync.is_none());
    assert_eq!(a.jobs, 0);
}

#[test]
fn activity_waits_for_matching_worker_responses_and_keeps_earlier_lines() {
    use engine::{Job, Reply};
    use workspace::Outcome;
    let mut a = simulated();
    a.page = Page::History;
    a.tab = 2;
    a.cfg.history.push("Studio · 08:15".into());
    let (out, _jobs) = std::sync::mpsc::channel();
    let (results, incoming) = std::sync::mpsc::channel();
    a.worker.send = out;
    a.worker.receive = incoming;
    a.send(Job::Scan(false)).unwrap();
    for partial in [true, false] {
        let id = a.cfg.record(activity::entry(
            today(),
            "onRun",
            "studio.exe",
            "Demo".into(),
            [None; 3],
        ));
        a.set_level(0, 50).unwrap();
        a.track(activity::Tracking {
            id,
            partial,
            continuing: false,
        });
    }
    results.send(Reply::Notice("")).unwrap();
    a.receive();
    assert!(a.cfg.events.iter().all(|e| e.outcome == Outcome::Waiting));
    results.send(Reply::Notice("sent")).unwrap();
    results.send(Reply::Notice("writeFailed")).unwrap();
    a.receive();
    assert_eq!(a.cfg.events[0].outcome, Outcome::Failed);
    assert_eq!(a.cfg.events[1].outcome, Outcome::Partial);
    assert_eq!(a.cfg.events[0].reason, "writeFailed");
    assert_eq!(a.cfg.history.len(), 1);
    a.record_sync("Studio", Ok(None));
    a.record_sync("Studio", Err("monitorMissing"));
    a.record_sync("Studio", Err("monitorMissing"));
    assert_eq!(a.cfg.events.len(), 3);
    a.record_sync("Studio", Ok(Some(false)));
    assert_eq!(a.cfg.events[0].outcome, Outcome::Success);
    for lang in ["de", "en", "fr", "es"] {
        a.cfg.lang = lang.into();
        check_page(&a);
    }
    assert_eq!(a.jobs, 0);
}

#[test]
fn copy_menu_respects_masks_scrolling_and_dialogs() {
    fn find(scene: &Scene, pattern: &str) -> Option<(i32, i32)> {
        scene.shapes.iter().find_map(|s| match s {
            view::Shape::CopyArea((x, y, w, h), text) if text.contains(pattern) => {
                Some((x + w / 2, y + h / 2))
            }
            _ => None,
        })
    }
    let mut a = simulated();
    a.action(Act::Nav(Page::Diagnostics)).unwrap();
    let scene = Scene::compose(&a, 1120, 756);
    assert_eq!(find(&scene, "DEMO-"), None);
    assert_eq!(find(&scene, "••••"), None);
    a.action(Act::Reveal).unwrap();
    let scene = Scene::compose(&a, 1120, 756);
    let (x, y) = find(&scene, "DEMO-").unwrap();
    assert_eq!(scene.copy_at(x, y).as_deref(), Some("DEMO-0001"));
    a.action(Act::Reveal).unwrap();
    assert!(Scene::compose(&a, 1120, 756).copy_at(x, y).is_none());
    a.action(Act::Nav(Page::Inputs)).unwrap();
    assert!(find(&Scene::compose(&a, 1120, 756), "DEMO-").is_none());
    a.action(Act::SourceSerial(0)).unwrap();
    let scene = Scene::compose(&a, 1120, 756);
    let (x, y) = find(&scene, "DEMO-").unwrap();
    assert!(scene.copy_at(x, y).unwrap().starts_with("DEMO-"));
    a.action(Act::Nav(Page::News)).unwrap();
    // Older entries can move out of the three initially expanded releases.
    for node in Scene::compose(&a, 1120, 620).nodes {
        if let Act::HistoryEntry(i) = node.action
            && !a.history_expanded(i)
        {
            a.action(node.action).unwrap();
        }
    }
    let owned = a.t("newsRunStatus").to_string();
    let text = owned.as_str();
    let layout = Scene::compose(&a, 1120, 620);
    a.scroll = (find(&layout, text).unwrap().1 - 360).max(0);
    let first = Scene::compose(&a, 1120, 620);
    let (x, y) = find(&first, text).unwrap();
    assert!((82..620).contains(&y));
    assert_eq!(first.copy_at(x, y).as_deref(), Some(text));
    a.scroll += 81;
    let scrolled = Scene::compose(&a, 1120, 620);
    assert_eq!(find(&scrolled, text), Some((x, y - 81)));
    assert_eq!(scrolled.copy_at(x, y - 81).as_deref(), Some(text));
    a.dialog = Some(Dialog::Templates);
    assert!(Scene::compose(&a, 1120, 620).copy_at(x, y - 81).is_none());
    a.dialog = None;
    a.cfg.lang = "en".into();
    let translated = Scene::compose(&a, 1120, 620);
    let line = a.t("newsRunStatus").split_whitespace().next().unwrap();
    assert!(
        translated
            .shapes
            .iter()
            .any(|s| matches!(s,view::Shape::Text(_,val,..) if val.starts_with(line)))
    );
    assert!(find(&translated, text).is_none());
    let narrow = Scene::compose(&a, 750, 620);
    assert!(narrow.bottom > translated.bottom);
    assert_eq!(a.jobs, 0);
}

#[test]
fn disconnected_pages_keep_saved_profiles_and_exclude_the_placeholder() {
    let mut a = simulated();
    let mut cfg = a.cfg.clone();
    cfg.devices.get_mut("demo-1").unwrap().name = "Station".into();
    a.cfg = cfg.clone();
    a.real = true;
    a.panels = App::waiting();
    a.selected = 0;
    a.manual = false;
    for lang in lang::NAMES {
        a.cfg.lang = lang.into();
        for (page, _, _) in view::PAGES {
            a.action(Act::Nav(page)).unwrap();
            let tabs = match page {
                Page::Auto => 2,
                Page::History => 3,
                Page::Controls => 4,
                _ => 1,
            };
            for tab in 0..tabs {
                a.action(Act::Tab(tab)).unwrap();
                check_page(&a);
                let scene = Scene::compose(&a, 750, 540);
                assert!(
                    scene
                        .nodes
                        .iter()
                        .all(|n| !n.enabled || a.offline_available(n.action))
                );
            }
        }
        a.action(Act::Nav(Page::Profiles)).unwrap();
        assert!(
            a.action(Act::Edit(Dialog::Profile(a.cfg.profiles.len())))
                .is_err()
        );
        a.action(Act::Edit(Dialog::Profile(0))).unwrap();
        check_page(&a);
        a.put(0, "Studio");
        a.action(Act::Save).unwrap();
        assert_eq!(a.cfg.profiles[0].inputs, cfg.profiles[0].inputs);
        assert!(a.action(Act::Identify).is_err());
        assert!(a.action(Act::Inspect(None)).is_err());
        assert!(!a.can_write() && !a.can_automate());
        assert_eq!(a.jobs, 0);
    }
    assert_eq!(a.cfg.devices, cfg.devices);
}

#[test]
fn refresh_keeps_known_inputs_except_on_the_inputs_page() {
    use engine::{Job, Reply};
    let mut a = simulated();
    a.real = true;
    a.read_only_start = true;
    let (to_worker, jobs) = std::sync::mpsc::channel();
    let (from_worker, replies) = std::sync::mpsc::channel();
    a.worker.send = to_worker;
    a.worker.receive = replies;
    a.cfg.devices.get_mut("demo-2").unwrap().ports.clear();
    a.action(Act::Refresh).unwrap();
    assert!(
        matches!(jobs.try_recv(),Ok(Job::Startup(ids)) if ids.contains(&"demo-1".into()) && !ids.contains(&"demo-2".into()))
    );
    from_worker.send(Reply::FindingPorts).unwrap();
    a.receive();
    assert_eq!(a.reading_status(), a.t("portsLoading"));
    from_worker.send(Reply::Panels(a.panels.clone())).unwrap();
    from_worker.send(Reply::Notice("")).unwrap();
    a.receive();
    assert!(!a.finding_ports && !a.busy);
    a.action(Act::Nav(Page::Inputs)).unwrap();
    a.action(Act::Refresh).unwrap();
    assert!(matches!(jobs.try_recv(), Ok(Job::Scan(true))));
    from_worker.send(Reply::ScanFailed).unwrap();
    from_worker.send(Reply::Notice("scanFailed")).unwrap();
    a.receive();
    assert!(a.offline());
    assert_eq!(a.page, Page::Inputs);
    assert!(!a.can_write());
    assert!(jobs.try_recv().is_err());
}

#[test]
fn partial_report_preserves_the_cancelled_read_and_locks_display_selection() {
    use engine::{Diagnostics, Reply};
    let mut a = simulated();
    let (to_worker, jobs) = std::sync::mpsc::channel();
    let (from_worker, replies) = std::sync::mpsc::channel();
    a.worker.send = to_worker;
    a.worker.receive = replies;
    a.action(Act::Nav(Page::Diagnostics)).unwrap();
    let id = a.current().id.clone();
    a.action(Act::Inspect(None)).unwrap();
    assert!(matches!(jobs.try_recv(), Ok(engine::Job::Inspect(_, None))));
    assert!(a.action(Act::Select(2)).is_err());
    let mut data = Diagnostics {
        id: id.clone(),
        batch: true,
        ..Default::default()
    };
    data.record(0x10, Ok((68, 100)));
    from_worker
        .send(Reply::Progress(data, engine::ReadStage::Basics))
        .unwrap();
    a.receive();
    let scene = Scene::compose(&a, 1120, 756);
    assert!(
        scene
            .nodes
            .iter()
            .any(|n| n.action == Act::StopBatch && n.enabled)
    );
    assert!(
        scene
            .nodes
            .iter()
            .all(|n| !matches!(n.action, Act::Select(_) | Act::Inspect(..)) || !n.enabled)
    );
    a.action(Act::StopBatch).unwrap();
    assert!(a.worker.stop.load(std::sync::atomic::Ordering::Acquire));
    from_worker.send(Reply::Notice("batchStopped")).unwrap();
    a.receive();
    assert!(a.info.stopped);
    assert_eq!(a.info.basics(), 1);
    assert!(a.report_text().unwrap().contains("0x10"));
    a.action(Act::Select(2)).unwrap();
    a.action(Act::Select(0)).unwrap();
    assert!(a.info.stopped);
    a.action(Act::ModeSettings).unwrap();
    assert!(a.report_text().is_none());
    assert!(jobs.try_recv().is_err());
}

#[test]
fn diagnostic_read_errors_clear_only_after_a_valid_read_of_the_same_feature() {
    use ddc::{DdcFailure, ReadFailure};
    let mut a = simulated();
    let id = a.current().id.clone();
    let issue = DdcFailure::Read {
        code: 0x10,
        attempts: 3,
        reason: ReadFailure::Invalid {
            current: 150,
            max: 100,
        },
    };
    a.problems.push((id.clone(), issue, true));
    let scene = Scene::compose(&a, 1120, 756);
    let pos = scene
        .nodes
        .iter()
        .find(|n| n.style == Style::ErrorCard)
        .unwrap()
        .rect;
    assert!(
        scene
            .copy_at(pos.0 + 62, pos.1 + 119)
            .unwrap()
            .contains("0x10")
    );
    a.action(Act::Nav(Page::Diagnostics)).unwrap();
    let mut sample = engine::Diagnostics::default();
    sample.record(0x10, Ok((150, 100)));
    assert_eq!(sample.basics(), 0);
    a.action(Act::Inspect(Some(0x12))).unwrap();
    wait(&mut a);
    assert_eq!(a.problems.len(), 1);
    a.action(Act::Inspect(Some(0x10))).unwrap();
    wait(&mut a);
    assert!(a.problems.is_empty());
    a.problems.push((
        id,
        DdcFailure::Write {
            code: 16,
            windows: 31,
        },
        false,
    ));
    a.action(Act::Inspect(None)).unwrap();
    wait(&mut a);
    assert_eq!(a.problems.len(), 1);
    a.panels[0].blocked = true;
    let scene = Scene::compose(&a, 750, 540);
    assert!(scene.nodes.iter().any(|n| n.action == Act::Refresh));
    assert!(
        !scene
            .nodes
            .iter()
            .any(|n| matches!(n.action, Act::Inspect(..)))
    );
}

#[test]
fn profiles_start_blank_or_capture_only_confirmed_sources() {
    let mut a = simulated();
    a.panels[0].input_requested = true;
    a.panels[1].blocked = true;
    let original = a.cfg.clone();
    a.action(Act::CaptureProfile).unwrap();
    assert_eq!(a.field(1), "0");
    assert_eq!(a.field(2), "0");
    assert_eq!(a.field(3), "15");
    assert_eq!(a.field(4), "17");
    a.action(Act::Cancel).unwrap();
    a.action(Act::Nav(Page::Profiles)).unwrap();
    a.action(Act::Edit(Dialog::Profile(a.cfg.profiles.len())))
        .unwrap();
    for j in 1..=4 {
        assert_eq!(a.field(j), "0");
    }
    assert_eq!(a.cfg, original);
    assert_eq!(a.jobs, 0);
}

#[test]
fn named_devices_survive_layout_language_and_disconnect() {
    let mut a = simulated();
    a.real = true;
    a.cfg.lang = "de".into();
    a.cfg.devices.get_mut("demo-1").unwrap().name = "Rechts".into();
    a.panels[3].y -= 17;
    assert!(a.merge_ports());
    assert_eq!(a.name(0), "Rechts");
    assert_eq!(a.name(3), "Rechts · 4");
    assert!(a.cfg.devices["demo-4"].automatic);
    assert!(!a.cfg.devices["demo-1"].automatic);
    a.cfg.lang = "en".into();
    assert_eq!(a.name(0), "Rechts");
    assert_eq!(a.name(3), "Right");
    a.merge_ports();
    a.action(Act::Nav(Page::Inputs)).unwrap();
    a.put(3 * SOURCE_FIELDS, "Studio");
    a.action(Act::CommitInputs(3)).unwrap();
    assert!(!a.cfg.devices["demo-4"].automatic);
    a.panels.remove(3);
    assert!(a.target_name("demo-4").contains("Studio"));
    assert_eq!(a.jobs, 0);
}

#[test]
fn refresh_relocks_when_a_display_disappears_even_without_a_windows_event() {
    use engine::Reply;
    let mut a = simulated();
    a.real = true;
    a.manual = true;
    a.unlocked = true;
    a.refreshing = true;
    let (from_worker, replies) = std::sync::mpsc::channel();
    a.worker.receive = replies;
    let mut displays = a.panels.clone();
    displays.pop();
    from_worker.send(Reply::Panels(displays)).unwrap();
    from_worker.send(Reply::Notice("")).unwrap();
    a.receive();
    assert!(!a.can_write() && !a.can_automate());
    assert_eq!(a.mode_label(), "readonly");
    assert_eq!(a.jobs, 0);
}

#[test]
fn one_diagnostic_button_reads_basics_and_all_supported_values() {
    let mut a = simulated();
    a.action(Act::Nav(Page::Diagnostics)).unwrap();
    for lang in lang::NAMES {
        a.cfg.lang = lang.into();
        let scene = Scene::compose(&a, 750, 540);
        let buttons: Vec<_> = scene
            .nodes
            .iter()
            .filter(|n| n.action == Act::Inspect(None))
            .collect();
        assert_eq!(buttons.len(), 1);
        assert!(buttons[0].enabled);
        assert_eq!(buttons[0].name, a.t("readAllVcp"));
        assert!(!scene.nodes.iter().any(|n| n.name == a.t("quickVcp")));
    }
    assert_eq!(a.jobs, 0);
    a.action(Act::Inspect(None)).unwrap();
    wait(&mut a);
    let total = a.info.values.len();
    assert_eq!(total, 19);
    assert!(a.info.batch);
    assert_eq!(a.info.basics(), 4);
    assert_eq!(a.info.additional_codes().len() + 4, total);
    assert!(a.info.codes.len() > total);
    assert!(a.info.usable(192));
    assert!(!a.info.values.contains_key(&4));
    let scene = Scene::compose(&a, 1120, 756);
    assert_eq!(
        scene
            .nodes
            .iter()
            .filter(|n| matches!(n.action, Act::Inspect(Some(_))))
            .count(),
        total
    );
    check_page(&a);
    a.action(Act::Inspect(Some(192))).unwrap();
    wait(&mut a);
    assert_eq!(a.info.values.len(), total);
    assert!(a.info.batch);
    a.info.codes = vec![16, 4, 0x52, 0xff];
    assert!(a.info.additional_codes().is_empty());
    assert!(Scene::compose(&a,750,756).shapes.iter().any(|s|matches!(s,view::Shape::Text(_,text,..) if a.t("noExtraVcp").starts_with(text) && !text.is_empty())));
}

#[test]
fn discovery_shows_completed_basics_without_waiting_for_more_readings() {
    use engine::{Diagnostics, ReadStage, Reply};
    let mut a = simulated();
    let (to_worker, jobs) = std::sync::mpsc::channel();
    let (from_worker, replies) = std::sync::mpsc::channel();
    a.worker.send = to_worker;
    a.worker.receive = replies;
    a.action(Act::Nav(Page::Diagnostics)).unwrap();
    a.action(Act::Inspect(None)).unwrap();
    assert!(matches!(jobs.try_recv(), Ok(engine::Job::Inspect(_, None))));
    assert_eq!(a.progress, Some(ReadStage::Basics));
    let mut data = Diagnostics {
        id: a.current().id.clone(),
        batch: true,
        ..Default::default()
    };
    for n in engine::BASICS {
        data.record(n, Ok((if n == 0x60 { 15 } else { 43 }, 100)));
    }
    from_worker
        .send(Reply::Progress(data.clone(), ReadStage::Features))
        .unwrap();
    a.receive();
    let scene = Scene::compose(&a, 1120, 756);
    assert!(
        scene
            .shapes
            .iter()
            .any(|s| matches!(s,view::Shape::Text(_,text,..) if text=="43 / 100"))
    );
    assert!(
        scene
            .shapes
            .iter()
            .any(|s| matches!(s,view::Shape::Text(_,text,..) if text==a.t("batchWaiting")))
    );
    assert!(
        scene
            .nodes
            .iter()
            .any(|n| n.action == Act::StopBatch && n.enabled)
    );
    data.codes = vec![0xc0];
    from_worker
        .send(Reply::Progress(data, ReadStage::Values(5)))
        .unwrap();
    a.receive();
    assert_eq!(a.vcp_result(192), a.t("notQueried"));
    a.action(Act::StopBatch).unwrap();
    from_worker.send(Reply::Notice("batchStopped")).unwrap();
    a.receive();
    assert_eq!(a.info.basics(), 4);
    assert!(a.info.stopped);
    assert!(a.progress.is_none());
    assert!(jobs.try_recv().is_err());
}
#[test]
fn input_limits_match_field_formats() {
    use edit::Limit::*;
    let mut a = simulated();
    for (d, i, expected) in [
        (Dialog::Profile(0), 0, Text(64)),
        (Dialog::Group(0), 0, Text(64)),
        (Dialog::Import, 3000, Text(48)),
        (Dialog::Rule(0), 0, Exact(96)),
        (Dialog::Schedule(0), 0, Text(64)),
        (Dialog::Schedule(0), 1, Exact(5)),
        (Dialog::Schedule(0), 2, Exact(10)),
        (Dialog::Schedule(0), 11, Exact(4)),
        (Dialog::Schedule(0), 12, Exact(3)),
        (Dialog::Vacation, 1, Exact(10)),
    ] {
        a.dialog = Some(d);
        assert_eq!(a.edit_limit(i), expected);
    }
    a.dialog = None;
    a.page = Page::Inputs;
    assert_eq!(a.edit_limit(SOURCE_FIELDS), Text(64));
    assert_eq!(a.edit_limit(SOURCE_FIELDS + 18), Text(64));
    assert_eq!(a.edit_limit(SOURCE_FIELDS + SOURCE_CODE), Exact(4));
    a.page = Page::Controls;
    assert_eq!(a.edit_limit(11), Exact(3));
    assert_eq!(a.edit_limit(13), Exact(7));
}

#[test]
fn history_clock_filters_the_selected_monitor_without_touching_controls() {
    use workspace::ChangeSource;
    let mut a = simulated();
    a.set_level(0, 68).unwrap();
    wait(&mut a);
    a.set_level(0, 68).unwrap();
    wait(&mut a);
    assert_eq!(a.cfg.changes.len(), 1);
    let first = &a.cfg.changes[0];
    assert_eq!(
        (first.before, first.after, first.source),
        (Some(56), 68, ChangeSource::Slider)
    );
    a.action(Act::Select(2)).unwrap();
    let id = a.current().id.clone();
    a.set_level(1, 81).unwrap();
    wait(&mut a);
    a.set_level(2, 24).unwrap();
    wait(&mut a);
    let labels = |a: &App| {
        Scene::compose(a, 750, 540)
            .shapes
            .into_iter()
            .filter_map(|s| {
                if let view::Shape::Text(_, text, ..) = s {
                    Some(text)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    for lang in lang::NAMES {
        a.cfg.lang = lang.into();
        a.action(Act::Nav(Page::Home)).unwrap();
        let home = Scene::compose(&a, 750, 540);
        let button = home
            .nodes
            .iter()
            .find(|n| n.action == Act::MonitorHistory)
            .unwrap();
        assert_eq!(button.icon, "history");
        assert!(button.name.contains(&a.name(2)));
        a.action(button.action).unwrap();
        assert_eq!((a.page, a.tab), (Page::History, 1));
        assert_eq!(a.timeline.device.as_ref(), Some(&id));
        assert!(labels(&a).iter().any(|s| s == "81 %"));
        assert!(!labels(&a).iter().any(|s| s == "68 %"));
        a.timeline.field = Some(2);
        assert!(labels(&a).iter().any(|s| s == "24 %"));
        assert!(!labels(&a).iter().any(|s| s == "81 %"));
        a.action(Act::Tab(2)).unwrap();
        assert!(!labels(&a).iter().any(|s| s == "24 %"));
        a.action(Act::Nav(Page::History)).unwrap();
        assert_eq!(a.tab, 0);
        assert!(a.timeline.device.is_none());
        assert!(labels(&a).iter().any(|s| s == "68 %"));
        check_page(&a);
    }
    assert_eq!(a.jobs, 0);
    assert_eq!(a.cfg.changes.len(), 3);
    assert_eq!(a.current().id, id);
}

#[test]
fn slider_scroll_and_diagnostics_do_not_mix_sources_or_record_reads() {
    use workspace::ChangeSource;
    let mut a = simulated();
    for _ in 0..3 {
        a.wheel(1, 120).unwrap();
    }
    wait(&mut a);
    assert_eq!(a.current().brightness, Some(71));
    assert!(a.cfg.changes.is_empty());
    a.set_level(0, 50).unwrap();
    wait(&mut a);
    assert_eq!(a.cfg.changes.len(), 2);
    let scroll = &a.cfg.changes[1];
    assert_eq!(
        (scroll.before, scroll.after, scroll.source),
        (Some(56), 71, ChangeSource::Wheel)
    );
    assert_eq!(a.cfg.changes[0].before, Some(71));
    a.action(Act::Nav(Page::Diagnostics)).unwrap();
    a.action(Act::Inspect(None)).unwrap();
    wait(&mut a);
    a.action(Act::Refresh).unwrap();
    wait(&mut a);
    assert_eq!(a.cfg.changes.len(), 2);
}

#[test]
fn sidebar_fits_above_the_footer_and_clock_has_its_own_hit_area() {
    let a = simulated();
    for (width, height) in [
        (750, 540),
        (921, 565),
        (1021, 600),
        (1120, 620),
        (1120, 756),
    ] {
        let scene = Scene::compose(&a, width, height);
        let rect = |act| scene.nodes.iter().find(|n| n.action == act).unwrap().rect;
        let (_, top, _, h) = rect(Act::Nav(Page::Settings));
        assert!(top + h < height - 125);
        let (left, _, w, _) = rect(Act::MonitorHistory);
        assert!(
            scene
                .nodes
                .iter()
                .any(|n| n.action == Act::Nav(Page::Diagnostics)
                    && n.style == Style::Icon
                    && n.rect.0 >= left + w)
        );
    }
}

#[test]
fn history_confirmation_uses_the_main_window_and_queues_one_request() {
    // Exercise Windows-mode permissions without giving the worker a real device.
    let mut a = simulated();
    let (out, requests) = std::sync::mpsc::channel();
    a.worker.send = out;
    a.real = true;
    a.manual = true;
    let id = a.panels[1].id.clone();
    a.cfg.record_change(workspace::ValueChange {
        date: "2020-03-05".into(),
        second: 120,
        device: id.clone(),
        name: "Studio".into(),
        field: 0,
        before: Some(31),
        after: 65,
        source: workspace::ChangeSource::Slider,
        restored: false,
        run: None,
    });
    a.action(Act::Nav(Page::History)).unwrap();
    let button = |a: &App, key: &str| {
        Scene::compose(a, 750, 540)
            .nodes
            .into_iter()
            .find(|n| n.enabled && n.value == a.t(key))
            .expect("answer the question directly in the main window")
            .action
    };
    for lang in ["de", "en"] {
        a.cfg.lang = lang.into();
        a.action(Act::RestoreValue(0)).unwrap();
        let cancel = button(&a, "cancel");
        a.action(cancel).unwrap();
        assert!(a.dialog.is_none() && requests.try_recv().is_err());
    }
    a.action(Act::RestoreValue(0)).unwrap();
    let confirm = button(&a, "proceed");
    assert!(requests.try_recv().is_err());
    // A pending wheel burst may take the first row while we are reading.
    let mut next = a.cfg.changes[0].clone();
    next.device = a.current().id.clone();
    next.before = Some(45);
    next.second += 1;
    a.cfg.record_change(next);
    a.action(confirm).unwrap();
    assert!(a.dialog.is_none());
    let engine::Job::Apply(ops) = requests.try_recv().unwrap() else {
        panic!("expected direct change")
    };
    assert_eq!(ops.len(), 1);
    assert_eq!(ops[0].id, id);
    assert_eq!(ops[0].levels, [Some(31), None, None]);
    assert!(ops[0].input.is_none());
    let _ = a.action(confirm);
    assert!(requests.try_recv().is_err());
    assert_eq!(a.jobs, 1);
}

fn power_args(target: &str, state: &str) -> [String; 3] {
    [target.into(), "power".into(), state.into()]
}
fn enable_power(a: &mut App, index: usize, cli: bool) {
    a.action(Act::Nav(Page::Settings)).unwrap();
    let generation = a.power_generation;
    a.action(Act::PowerPermission(index, false, generation))
        .unwrap();
    if cli {
        a.action(Act::PowerPermission(index, true, generation))
            .unwrap();
    }
    a.action(Act::Nav(Page::Home)).unwrap();
    assert_eq!(a.jobs, 0);
}

#[test]
fn power_permissions_are_individual_passive_and_excluded_from_restores() {
    let mut a = simulated();
    assert_eq!(a.cli(&power_args("1", "on")), Err("powerDisabled"));
    a.action(Act::Nav(Page::Settings)).unwrap();
    assert_eq!(
        a.action(Act::PowerPermission(0, true, 0)),
        Err("powerDisabled")
    );
    enable_power(&mut a, 0, false);
    assert_eq!(
        a.cli(&power_args("1", "standby")),
        Err("powerExternalDisabled")
    );
    assert_eq!(a.cli(&power_args("1", "off")), Err("powerExternalDisabled"));
    assert_eq!(a.cli(&power_args("2", "on")), Err("powerDisabled"));
    a.action(Act::Nav(Page::Settings)).unwrap();
    a.action(Act::PowerPermission(0, true, 0)).unwrap();
    let saved = serde_json::to_vec(&a.cfg).unwrap();
    let loaded: Config = serde_json::from_slice(&saved).unwrap();
    let key = a.current().id.clone();
    assert!(loaded.devices[&key].power && loaded.devices[&key].external_sleep);
    let restored = Config::restored(&saved).unwrap();
    assert!(!restored.devices[&key].power && !restored.devices[&key].external_sleep);
    a.action(Act::PowerPermission(0, false, 0)).unwrap();
    a.action(Act::PowerPermission(0, false, 0)).unwrap();
    assert!(!a.cfg.devices[&key].external_sleep);
    assert_eq!(a.jobs, 0);
}

#[test]
fn power_one_screen_absolute_commands_and_diagnostics_agree() {
    let mut a = simulated();
    enable_power(&mut a, 1, true);
    let name = a.name(1);
    for (selector, state, expected, key) in [
        ("2", "off", 4, "powerConfirmedOff"),
        ("Vela 24", "off", 4, "powerConfirmedOff"),
        (name.as_str(), "standby", 2, "powerConfirmedStandby"),
        ("2", "standby", 2, "powerConfirmedStandby"),
        ("2", "on", 1, "powerConfirmedOn"),
        ("2", "on", 1, "powerConfirmedOn"),
    ] {
        a.cli(&power_args(selector, state)).unwrap();
        assert_eq!((a.dialog, a.jobs), (Some(Dialog::Power), 0));
        assert!(a.power_question.as_ref().unwrap().label.contains("Vela 24"));
        assert!(a.action(Act::Select(2)).is_err());
        a.action(Act::ConfirmPower).unwrap();
        assert!(a.action(Act::ConfirmPower).is_err());
        assert_eq!(a.jobs, 1);
        assert_eq!(a.reading_status(), a.t("powerRequested"));
        wait(&mut a);
        assert!(!a.error && a.notice.contains(a.t(key)));
        assert_eq!(a.selected, 0);
        assert_eq!(a.panels[1].power, Some(expected));
        assert!(
            a.panels
                .iter()
                .enumerate()
                .all(|(i, d)| i == 1 || d.power == Some(1))
        );
        assert!(a.cfg.changes.is_empty());
        a.action(Act::Select(1)).unwrap();
        a.send(engine::Job::Inspect(a.current().id.clone(), Some(0xd6)))
            .unwrap();
        wait(&mut a);
        assert_eq!(a.info.values[&0xd6].unwrap().0, expected);
        a.action(Act::Select(0)).unwrap();
    }
}

#[test]
fn power_menu_cancellation_last_screen_and_tray_are_distinct() {
    use commands::{Power, PowerCommand::Set};
    let mut a = simulated();
    enable_power(&mut a, 0, false);
    for lang in lang::NAMES {
        a.cfg.lang = lang.into();
        let home = Scene::compose(&a, 750, 540);
        let power = home
            .nodes
            .iter()
            .find(|n| n.action == Act::PowerMenu)
            .unwrap();
        let clock = home
            .nodes
            .iter()
            .find(|n| n.action == Act::MonitorHistory)
            .unwrap();
        assert_eq!(power.icon, "power");
        assert!(power.name.contains(&a.name(0)));
        assert_eq!(
            (power.rect.0, power.rect.1),
            (clock.rect.0 + 38, clock.rect.1)
        );
        a.action(power.action).unwrap();
        let tray = popup::scene(&a);
        let quit = tray.nodes.iter().find(|n| n.action == Act::Quit).unwrap();
        assert_eq!(
            (quit.icon, quit.name.as_str()),
            ("log-out", a.t("trayQuitApp"))
        );
        assert!(quit.name.contains("DDCFlow") && vector::has_icon(quit.icon));
        assert!(
            !tray
                .nodes
                .iter()
                .any(|n| n.icon == "power" || n.action == Act::PowerMenu)
        );
        assert!(
            tray.nodes
                .iter()
                .any(|n| n.action == Act::Hide && n.icon == "x")
        );
        assert!(
            tray.nodes
                .iter()
                .any(|n| n.action == Act::Refresh && n.icon == "refresh-cw")
        );
        for mode in [Power::Standby, Power::Off] {
            a.single = true;
            a.request_power(0, Set(mode), None).unwrap();
            let scene = Scene::compose(&a, 750, 540);
            let confirm = scene
                .nodes
                .iter()
                .find(|n| n.action == Act::ConfirmPower)
                .unwrap();
            assert!(confirm.name.contains(a.t("powerLast")) && confirm.name.contains("DDC/CI"));
            check_page(&a);
            a.action(Act::Cancel).unwrap();
            assert!(a.power_question.is_none() && a.dialog.is_none());
            assert_eq!(a.jobs, 0);
        }
    }
    a.single = false;
    a.panels.truncate(1);
    a.request_power(0, Set(Power::Off), None).unwrap();
    assert!(
        a.power_question
            .as_ref()
            .unwrap()
            .warnings(&a)
            .contains(&"powerLast")
    );
    a.action(Act::Cancel).unwrap();
    a.request_power(0, Set(Power::On), None).unwrap();
    wait(&mut a);
    assert_eq!(a.current().power, Some(1));
}

#[test]
fn power_rechecks_after_confirmation_and_never_redirects() {
    for case in 0..12 {
        let mut a = simulated();
        enable_power(&mut a, 0, true);
        a.cli(&power_args("1", "off")).unwrap();
        let before = a.current().id.clone();
        match case {
            0 => a.panels.clear(),
            1 => a.panels.swap(0, 1),
            2 => a.panels[0].blocked = true,
            3 => a.panels[1].id = before,
            4 => a.panels[1].number = "1".into(),
            5 => a.cfg.devices.get_mut(&before).unwrap().external_sleep = false,
            6 => a.cfg.devices.get_mut(&before).unwrap().power = false,
            7 => a.read_only_start = true,
            8 => a.layout_dirty = true,
            9 => a.locked_save = true,
            10 => a.power_generation += 1,
            _ => a.panels[0].model = "Sample".into(),
        }
        assert!(a.action(Act::ConfirmPower).is_err());
        assert!(a.power_question.is_none());
        assert_eq!(a.jobs, 0);
    }
    let mut a = simulated();
    enable_power(&mut a, 0, false);
    a.request_power(
        0,
        commands::PowerCommand::Set(commands::Power::Standby),
        None,
    )
    .unwrap();
    a.selected = 1;
    assert!(a.action(Act::ConfirmPower).is_err());
    assert_eq!(a.jobs, 0);
}

#[test]
fn power_cli_has_no_implicit_or_ambiguous_targets_or_session_bypass() {
    let mut a = simulated();
    enable_power(&mut a, 0, true);
    for line in [
        "power off",
        "1 power toggle",
        "1 power 5",
        "1 power off 2 power on",
        "1 power off #",
        "all power on",
        "* power off",
        "9 power on",
        "1 b 30 1 power on",
    ] {
        assert!(
            a.cli(
                &line
                    .split_whitespace()
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            )
            .is_err()
        );
    }
    a.panels[1].model = a.panels[0].model.clone();
    assert_eq!(a.cli(&power_args("Nova 27Q", "off")), Err("cliMonitor"));
    a.read_only_start = true;
    assert!(a.cli(&power_args("1", "on")).is_err());
    a.cli(&power_args("1", "status")).unwrap();
    wait(&mut a);
    assert!(a.notice.contains(a.t("powerReadOn")));
    a.read_only_start = false;
    // Replace both endpoints before exercising real-mode policy with fake panels.
    let (tx, rx) = std::sync::mpsc::channel();
    a.worker.send = tx;
    a.real = true;
    a.manual = true;
    a.start_args = power_args("1", "off").into();
    a.finish_start();
    assert!(a.dialog.is_none() && !a.unlocked && a.error);
    a.unlocked = true;
    a.cli(&power_args("1", "off")).unwrap();
    a.unlocked = false;
    assert_eq!(a.action(Act::ConfirmPower), Err("realNotice"));
    assert!(rx.try_recv().is_err() && a.jobs == 0);
}

#[test]
fn power_simulator_handles_unsupported_and_lost_link_until_manual_recovery() {
    let mut a = simulated();
    enable_power(&mut a, 3, true);
    a.send(engine::Job::Test("demo-4".into(), Scenario::Partial))
        .unwrap();
    wait(&mut a);
    a.cli(&power_args("4", "standby")).unwrap();
    a.action(Act::ConfirmPower).unwrap();
    wait(&mut a);
    assert!(a.error && a.notice.contains(a.t("powerUnsupported")));
    assert_eq!(a.panels[3].power, Some(1));
    a.send(engine::Job::Test("demo-4".into(), Scenario::Normal))
        .unwrap();
    wait(&mut a);
    a.cli(&power_args("4", "off")).unwrap();
    a.action(Act::ConfirmPower).unwrap();
    wait(&mut a);
    assert!(a.error && a.notice.contains(a.t("powerSentUnreachable")));
    assert_eq!(a.panels[3].power, None);
    assert!(a.panels[3].blocked);
    assert!(a.cli(&power_args("4", "on")).is_err());
    assert_eq!(a.jobs, 0);
    a.send(engine::Job::Test("demo-4".into(), Scenario::Normal))
        .unwrap();
    wait(&mut a);
    assert_eq!(a.panels[3].power, Some(1));
}

#[test]
fn card_rows_align_sources_and_sparse_values_without_overlapping_actions() {
    use view::Shape;
    let mut a = simulated();
    a.action(Act::Nav(Page::Profiles)).unwrap();
    a.cfg.profiles.truncate(1);
    let p = &mut a.cfg.profiles[0];
    p.inputs.insert("demo-3".into(), Some(17));
    p.inputs.remove("demo-4");
    p.levels
        .insert("demo-1".into(), [Some(100), Some(80), Some(50)]);
    p.levels.insert("demo-3".into(), [Some(0), None, Some(70)]);
    p.levels.insert("demo-4".into(), [None, None, Some(10)]);
    p.levels.insert("absent".into(), [None, Some(42), None]);
    for lang in lang::NAMES {
        a.cfg.lang = lang.into();
        for theme in ["light", "dark"] {
            a.cfg.theme = theme.into();
            for w in [750, 1120, 1550] {
                let s = Scene::compose(&a, w, 756);
                let pos = |text: &str| {
                    s.shapes
                        .iter()
                        .find_map(|shape| match shape {
                            Shape::Text(rect, val, ..) if val == text => Some(*rect),
                            _ => None,
                        })
                        .unwrap()
                };
                let mut prev = 0;
                for i in a.order() {
                    let rect = pos(&a.name(i));
                    assert_eq!(rect.0, s.x + 21);
                    assert!(rect.1 >= prev);
                    prev = rect.1 + rect.3;
                }
                let arrows: Vec<_> = s
                    .shapes
                    .iter()
                    .filter_map(|shape| match shape {
                        Shape::Glyph(rect, "arrow-right", ..) => Some(*rect),
                        _ => None,
                    })
                    .collect();
                assert_eq!(arrows.len(), 3);
                assert!(arrows.iter().all(|rect| rect.0 == arrows[0].0));
                assert_eq!(pos("0 %").0, pos("100 %").0);
                assert_eq!(pos("80 %").0, pos("42 %").0);
                assert_eq!(pos("10 %").0, pos("70 %").0);
                assert_eq!(pos("50 %").0, pos("70 %").0);
                assert_eq!(pos("50 %").1, pos("100 %").1);
                assert_eq!(pos("50 %").1 > pos(&a.name(0)).1, w == 750);
                let action = |act| s.nodes.iter().find(|n| n.action == act).unwrap().rect;
                assert!(pos("50 %").0 + pos("50 %").2 < action(Act::Favorite(0)).0);
                assert!(pos("42 %").1 + 22 < action(Act::Shortcut(0)).1);
            }
        }
    }
    assert_eq!(a.jobs, 0);
}

#[test]
fn values_draft_is_passive_and_zero_is_a_target() {
    use assignments::Action::*;
    let mut a = simulated();
    let before = a.cfg.clone();
    a.edit(Dialog::Profile(3));
    a.put(0, "Moon");
    a.put(100, "Ctrl+Alt+F9");
    a.put(101, 1);
    a.action(Act::Profile(Expand(0))).unwrap();
    assert!(!a.profile_level(0, 0, 0).unwrap());
    assert_eq!(a.profile_draft(3), Err("profileInputNeeded"));
    a.action(Act::Profile(Toggle(0, 0))).unwrap();
    a.action(Act::Profile(Expand(1))).unwrap();
    a.action(Act::Profile(Toggle(1, 1))).unwrap();
    a.profile_level(0, 0, 0).unwrap();
    a.profile_level(1, 1, 100).unwrap();
    for lang in lang::NAMES {
        a.cfg.lang = lang.into();
        for theme in ["light", "dark"] {
            a.cfg.theme = theme.into();
            check_page(&a);
            let s = Scene::compose(&a, 750, 540);
            assert!(s.nodes.iter().all(|n| !matches!(n.action, Act::Slider(_))));
            for (j, k, v) in [(0, 0, 0), (1, 1, 100)] {
                assert!(s.nodes.iter().any(|n| n.action == Act::ProfileSlider(j, k)
                    && n.style == Style::Slider(Some(v))
                    && n.name.contains(a.t(LEVELS[k]))));
            }
        }
    }
    a.cfg.lang = before.lang.clone();
    a.cfg.theme = before.theme.clone();
    for invalid in ["", "-1", "101", "+3", "abc"] {
        a.put(assignments::field(1, 1), invalid);
        assert_eq!(a.profile_draft(3), Err("profileRange"));
    }
    a.action(Act::Profile(Toggle(1, 1))).unwrap();
    a.action(Act::Profile(Expand(0))).unwrap();
    assert!(!a.profile_level(0, 0, 42).unwrap());
    assert_eq!(a.cfg, before);
    a.action(Act::Save).unwrap();
    assert_eq!(a.jobs, 0);
    let p = &a.cfg.profiles[3];
    assert!(p.favorite && p.shortcut == "Ctrl+Alt+F9");
    assert_eq!(commands::profile_plan(p).len(), 1);
    assert_eq!(p.levels["demo-1"], [Some(0), None, None]);
    a.cfg.confirm = true;
    assert_eq!(a.action(Act::Run(3)), Err("declined"));
    assert_eq!(a.jobs, 0);
    a.cfg.confirm = false;
    a.action(Act::Run(3)).unwrap();
    wait(&mut a);
    assert_eq!(a.panels[0].input, Some(15));
    assert_eq!(a.panels[0].brightness, Some(0));
    assert_eq!(a.cfg.changes.len(), 1);
    assert_eq!(a.cfg.changes[0].source, workspace::ChangeSource::Profile);
    assert_eq!(a.cfg.changes[0].after, 0);
    a.cli(&["--profile".into(), "Moon".into()]).unwrap();
    wait(&mut a);
    assert_eq!(a.cfg.changes.len(), 1);
}

#[test]
fn capture_respects_categories_missing_values_and_the_selected_display() {
    use assignments::Action::*;
    let mut a = simulated();
    a.panels[0].volume = None;
    a.panels[1].blocked = true;
    a.panels[2].contrast = Some(0);
    a.panels[3].input_requested = true;
    let original = a.cfg.clone();
    a.action(Act::CaptureProfile).unwrap();
    a.put(0, "Moon");
    for k in [0, 1, 2, 3, 1] {
        a.action(Act::Profile(Category(k))).unwrap();
    }
    let p = a.profile_draft(3).unwrap();
    assert!(p.inputs.values().all(Option::is_none));
    assert_eq!(p.levels.len(), 3);
    assert_eq!(p.levels["demo-1"], [None, Some(60), None]);
    assert_eq!(p.levels["demo-3"], [None, Some(0), Some(45)]);
    a.action(Act::Profile(Expand(0))).unwrap();
    a.action(Act::Profile(Copy(0))).unwrap();
    assert_eq!(a.action(Act::Profile(Toggle(0, 2))), Err("cliControl"));
    let p = a.profile_draft(3).unwrap();
    assert_eq!(p.levels["demo-1"], [Some(56), Some(60), None]);
    assert_eq!(p.levels["demo-4"], [None, Some(62), Some(38)]);
    a.panels.swap(0, 2);
    assert_eq!(a.profile_draft(3), Err("monitorMissing"));
    a.action(Act::Cancel).unwrap();
    assert_eq!(a.cfg, original);
    assert_eq!(a.jobs, 0);
}

#[test]
fn saved_targets_survive_absence_remapping_and_reject_ambiguous_destinations() {
    use assignments::Action::*;
    let mut a = simulated();
    let p = &mut a.cfg.profiles[0];
    p.inputs.clear();
    p.levels.insert("demo-1".into(), [None, None, Some(0)]);
    p.levels.insert("absent".into(), [None, Some(30), None]);
    a.panels[0].volume = None;
    a.edit(Dialog::Profile(0));
    a.action(Act::Profile(Expand(0))).unwrap();
    a.action(Act::Profile(Copy(0))).unwrap();
    a.action(Act::Save).unwrap();
    assert_eq!(a.cfg.profiles[0].levels["demo-1"][2], Some(0));
    assert!(a.cfg.profiles[0].levels.contains_key("absent"));
    assert!(a.action(Act::Run(0)).is_err());
    a.edit(Dialog::Profile(0));
    a.action(Act::ForgetInput(0)).unwrap();
    a.action(Act::Save).unwrap();
    assert_eq!(a.action(Act::Run(0)), Err("cliControl"));
    a.panels[0].volume = Some(10);
    a.panels[1].id = "demo-1".into();
    assert_eq!(a.action(Act::Run(0)), Err("monitorMissing"));
    a.panels[1].id = "demo-2".into();
    a.preview_backup(&serde_json::to_vec(&a.cfg).unwrap())
        .unwrap();
    a.put(1000, "demo-2");
    a.put(1001, "demo-1");
    assert_eq!(
        a.remapped().unwrap().profiles[0].levels["demo-2"][2],
        Some(0)
    );
    assert_eq!(a.jobs, 0);
}

#[test]
fn mixed_profile_confirmation_and_external_guards_use_the_same_plan() {
    let mut a = simulated();
    let p = &mut a.cfg.profiles[2];
    let id = p.id.clone();
    p.levels.insert("demo-4".into(), [Some(0), None, Some(90)]);
    let expected = commands::profile_plan(p);
    let rows = a.switch_rows(&expected);
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|(name, _)| name == &a.name(3)));
    assert!(rows[0].1.contains("0 %") && rows[1].1.contains("90 %"));
    assert_eq!(rows[2].1, a.describe(3, 17, false));
    let (send, jobs) = std::sync::mpsc::channel();
    a.worker.send = send;
    a.real = true;
    a.manual = true;
    let args = ["--profile-id".into(), id];
    assert_eq!(a.cli(&args), Err("realNotice"));
    a.unlocked = true;
    a.read_only_start = true;
    assert_eq!(a.cli(&args), Err("realNotice"));
    assert_eq!(a.action(Act::Run(2)), Err("realNotice"));
    a.read_only_start = false;
    a.cfg.confirm = true;
    assert_eq!(a.cli(&args), Err("declined"));
    assert!(jobs.try_recv().is_err());
    a.cfg.confirm = false;
    a.cli(&args).unwrap();
    assert!(matches!(jobs.try_recv(),Ok(engine::Job::Apply(ops)) if ops==expected));
    assert!(jobs.try_recv().is_err());
}

#[test]
fn external_profiles_keep_one_required_decision_even_with_direct_switching() {
    let mut a = simulated();
    let p = &mut a.cfg.profiles[0];
    p.inputs.clear();
    p.levels.insert("demo-1".into(), [None, Some(0), None]);
    let id = p.id.clone();
    let name = a.profile_name(&a.cfg.profiles[0]);
    a.real = true;
    a.manual = true;
    assert_eq!(
        a.run_cli(&["--profile".into(), name.clone()], true),
        Err("realNotice")
    );
    a.unlocked = true;
    for confirm in [false, true] {
        a.cfg.confirm = confirm;
        assert_eq!(a.requested_profile(&id, true), Err("declined"));
        assert_eq!(
            a.run_cli(&["--profile".into(), name.clone()], true),
            Err("declined")
        );
        assert_eq!(
            a.run_cli(&["--profile-id".into(), id.clone()], true),
            Err("declined")
        );
        assert_eq!(a.jobs, 0);
        assert_eq!(a.cfg.confirm, confirm);
    }
    let old = api_protocol::Request::Activate {
        id: id.clone(),
        require_confirmation: false,
    };
    let wire = serde_json::to_value(old).unwrap();
    assert!(wire.get("require_confirmation").is_none());
    let decoded = serde_json::from_value(wire).unwrap();
    assert!(matches!(
        decoded,
        api_protocol::Request::Activate {
            require_confirmation: false,
            ..
        }
    ));
    assert_eq!(a.requested_profile(&id, false), Err("declined"));
    assert_eq!(a.jobs, 0);
}
