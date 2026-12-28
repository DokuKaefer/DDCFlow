use super::*;
use winreg::{RegKey, RegValue, enums::REG_BINARY};

// Each test gets a file-backed Windows hive, never the user's startup entries.
thread_local! {
    static HIVE: (RegKey, tempfile::TempDir) = {
        let dir = tempfile::tempdir().unwrap();
        let key = RegKey::load_app_key(dir.path().join("startup.dat"), true).unwrap();
        (key, dir)
    };
}
pub(super) fn current_user() -> RegKey {
    HIVE.with(|(key, _)| key.create_subkey("TestUser").unwrap().0)
}

fn keys() -> (RegKey, RegKey) {
    let hkcu = current_user();
    let key = |path: &str| hkcu.create_subkey(path).unwrap().0;
    (
        key(r"Software\Microsoft\Windows\CurrentVersion\Run"),
        key(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"),
    )
}

fn approval(key: &RegKey, state: u8) {
    let mut bytes = vec![0; 12];
    bytes[0] = state;
    if state == 3 {
        bytes[4..].copy_from_slice(&123456789u64.to_le_bytes());
    }
    key.set_raw_value(
        "DDCFlow-RustPreview",
        &RegValue {
            vtype: REG_BINARY,
            bytes: bytes.into(),
        },
    )
    .unwrap();
}

#[test]
fn task_manager_can_disable_and_reenable_a_registered_command() {
    let (run, approved) = keys();
    run.set_value(RUN, &login_command().unwrap()).unwrap();
    assert!(registered());
    for (state, enabled) in [(3, false), (2, true), (7, false), (6, true)] {
        approval(&approved, state);
        assert_eq!(registered(), enabled, "state {state}");
        assert_eq!(approved.get_raw_value(RUN).unwrap().bytes[0], state);
    }
}

#[test]
fn explicit_enable_repairs_an_old_block_with_or_without_a_run_entry() {
    let (run, approved) = keys();
    approved.set_value("Other", &42u32).unwrap();
    for present in [false, true] {
        if present {
            run.set_value(RUN, &login_command().unwrap()).unwrap();
        }
        approval(&approved, 3);
        set_run(true).unwrap();
        assert_eq!(
            run.get_value::<String, _>(RUN).unwrap(),
            login_command().unwrap()
        );
        assert!(
            approved
                .get_raw_value(RUN)
                .is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
        );
        assert!(registered());
        assert_eq!(approved.get_value::<u32, _>("Other").unwrap(), 42);
        set_run(false).unwrap();
        assert!(
            run.get_raw_value(RUN)
                .is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
        );
        assert!(!registered());
    }
}

#[test]
fn another_installations_command_and_approval_are_protected() {
    let (run, approved) = keys();
    run.set_value(RUN, &"other.exe --login").unwrap();
    approval(&approved, 3);
    for on in [true, false] {
        assert_eq!(set_run(on), Err("loginConflict"));
        assert_eq!(
            run.get_value::<String, _>(RUN).unwrap(),
            "other.exe --login"
        );
        assert_eq!(approved.get_raw_value(RUN).unwrap().bytes[0], 3);
    }
}

#[test]
fn fresh_account_can_enable_without_existing_registry_keys() {
    assert!(!registered());
    set_run(true).unwrap();
    assert!(registered());
    let dir = test_root();
    let mut app = App::with_store(null_mut(), Store::isolated(dir.path()));
    assert!(app.autostart);
    let (run, _) = keys();
    run.delete_value(RUN).unwrap();
    app.action(Act::Edit(Dialog::Session)).unwrap();
    assert!(!app.autostart);
    set_run(true).unwrap();
    assert!(app.timer().unwrap() && app.autostart);
}

#[test]
fn unknown_windows_state_is_neither_enabled_nor_overwritten() {
    let (run, approved) = keys();
    run.set_value(RUN, &login_command().unwrap()).unwrap();
    approved.set_value(RUN, &"unexpected").unwrap();
    assert!(!registered());
    let dir = test_root();
    let mut app = App::with_store(null_mut(), Store::isolated(dir.path()));
    assert_eq!(app.action(Act::Toggle("auto")), Err("autostartError"));
    assert!(!app.autostart);
    assert_eq!(approved.get_value::<String, _>(RUN).unwrap(), "unexpected");
}

#[test]
fn settings_follow_external_changes_without_rewriting_them() {
    let (run, approved) = keys();
    let dir = test_root();
    let mut app = App::with_store(null_mut(), Store::isolated(dir.path()));
    run.set_value(RUN, &login_command().unwrap()).unwrap();
    app.action(Act::Nav(Page::Settings)).unwrap();
    assert!(app.autostart);
    for (state, on) in [(3, false), (2, true), (3, false)] {
        approval(&approved, state);
        assert!(app.timer().unwrap());
        for language in ["de", "en"] {
            app.cfg.lang = language.into();
            let scene = Scene::compose(&app, 1120, 756);
            assert!(
                scene
                    .nodes
                    .iter()
                    .any(|node| node.action == Act::Toggle("auto")
                        && matches!(node.style, Style::Toggle(value) if value == on))
            );
        }
        assert_eq!(approved.get_raw_value(RUN).unwrap().bytes[0], state);
    }
    app.action(Act::Toggle("auto")).unwrap();
    assert!(app.autostart && registered());
    app.action(Act::Toggle("auto")).unwrap();
    assert!(!app.autostart && !registered());
    assert_eq!(app.jobs, 0);
}
