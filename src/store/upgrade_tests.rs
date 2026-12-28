use super::*;

fn start(root: &Path) -> Check<Store> {
    let mut store = Store::isolated(root);
    store.prepare()?;
    Ok(store)
}

fn put(folder: &Path, name: &str, data: &[u8]) {
    write(&folder.join(name), data, false).unwrap();
}

fn config(lang: &str) -> Vec<u8> {
    let mut cfg = Config::demo();
    cfg.lang = lang.into();
    serde_json::to_vec(&cfg).unwrap()
}

fn backup(dir: &Path) -> PathBuf {
    let folders: Vec<_> = fs::read_dir(dir.join("backups"))
        .unwrap()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("before-migration-")
        })
        .collect();
    assert_eq!(folders.len(), 1);
    folders[0].path()
}

#[test]
fn fresh_install_saves_separate_files_under_the_new_names() {
    let tmp = test_root();
    let mut store = start(tmp.path()).unwrap();
    assert!(!store.windows() && !store.portable);
    store.save(&Config::default(), true).unwrap();
    store.save(&Config::demo(), false).unwrap();
    let folder = tmp.path().join("DDCFlow");
    assert!(folder.join("Settings.json").is_file());
    assert!(folder.join("simulator.json").is_file());
    assert!(!folder.join("backups").exists());
    store.switch(&Config::default(), true, false).unwrap();
    assert!(tmp.path().join("DDCFlow.data/Settings.json").is_file());
}

#[test]
fn upgrade_backs_up_both_copies_and_never_resurrects_old_preferences() {
    let tmp = test_root();
    let old = tmp.path().join("DDCFlow-Rust");
    let new = tmp.path().join("DDCFlow");
    put(&old, ".windows", b"1");
    put(&old, "windows.json", &config("fr"));
    put(&new, "windows.json", &config("de"));
    put(&old, "simulator.json", &config("es"));
    put(&old, "window.json", b"{}");
    put(&old, "updates.json", b"{}");
    put(&old, "language/it.json", b"{}");
    let store = start(tmp.path()).unwrap();
    assert!(store.windows());
    assert_eq!(store.load(true).unwrap().lang, "fr");
    assert_eq!(store.load(false).unwrap().lang, "es");
    let saved = backup(&new);
    for name in [
        "windows.json",
        "simulator.json",
        ".windows",
        "window.json",
        "updates.json",
        "language/it.json",
    ] {
        let bytes = fs::read(old.join(name)).unwrap();
        assert_eq!(fs::read(saved.join("source").join(name)).unwrap(), bytes);
        let active = if name == "windows.json" {
            "Settings.json"
        } else {
            name
        };
        assert_eq!(fs::read(new.join(active)).unwrap(), bytes);
    }
    assert_eq!(
        fs::read(saved.join("destination/windows.json")).unwrap(),
        config("de")
    );
    assert_eq!(fs::read(new.join("windows.json")).unwrap(), config("de"));
    store.choose(false).unwrap();
    store.save(&Config::default(), true).unwrap();
    let reopened = start(tmp.path()).unwrap();
    assert!(!reopened.windows());
    assert_eq!(reopened.load(true).unwrap(), Config::default());
    assert_eq!(backup(&new), saved);
}

#[test]
fn copied_file_alone_does_not_grant_windows_access() {
    let tmp = test_root();
    let new = tmp.path().join("DDCFlow");
    put(&new, "windows.json", &config("es"));
    let store = start(tmp.path()).unwrap();
    assert_eq!(store.load(true).unwrap().lang, "es");
    assert!(!store.windows());
    assert_eq!(
        fs::read(backup(&new).join("destination/windows.json")).unwrap(),
        config("es")
    );
}

#[test]
fn older_format_is_preserved_for_explicit_import_even_after_a_native_upgrade() {
    let tmp = test_root();
    let new = tmp.path().join("DDCFlow");
    let old = tmp.path().join("DDCFlow-Rust");
    let mut source = serde_json::json!({"version":1,"lang":"es","showChangelogOnUpdate":true});
    source["profiles"] = serde_json::json!([]);
    source["devices"] = serde_json::json!({});
    let bytes = serde_json::to_vec(&source).unwrap();
    put(&new, "settings.json", &bytes);
    put(&old, "windows.json", &config("fr"));
    let store = start(tmp.path()).unwrap();
    assert_eq!(store.load(true).unwrap().lang, "fr");
    assert_eq!(
        fs::read(new.join("backups/legacy/settings.json")).unwrap(),
        bytes
    );
    assert_eq!(store.import_settings().unwrap().lang, "es");
    assert_eq!(store.load(true).unwrap().lang, "es");
}

#[test]
fn sandbox_never_migrates_or_activates_a_legacy_portable_folder() {
    let tmp = test_root();
    let old = tmp.path().join("DDCFlow-Rust.data");
    put(&old, ".portable", b"1");
    put(&old, ".windows", b"1");
    put(&old, "windows.json", &config("fr"));
    let mut store = Store::isolated(tmp.path());
    store.sandbox = true;
    store.prepare().unwrap();
    assert!(!store.portable && !store.windows());
    assert!(!tmp.path().join("DDCFlow.data").exists());
    assert!(!tmp.path().join("DDCFlow").exists());
}

#[test]
fn existing_native_settings_win_without_reactivating_windows_monitors() {
    let tmp = test_root();
    let new = tmp.path().join("DDCFlow");
    let old = tmp.path().join("DDCFlow-Rust");
    put(&new, "Settings.json", &config("fr"));
    put(&old, "windows.json", &config("de"));
    put(&old, ".windows", b"1");
    let store = start(tmp.path()).unwrap();
    assert_eq!(store.load(true).unwrap().lang, "fr");
    assert!(!store.windows());
    assert_eq!(fs::read(new.join("Settings.json")).unwrap(), config("fr"));
}

#[test]
fn portable_upgrade_and_switch_back_ignore_obsolete_marker_on_restart() {
    let tmp = test_root();
    let old = tmp.path().join("DDCFlow-Rust.data");
    put(&old, ".portable", b"1");
    put(&old, "windows.json", &config("es"));
    put(
        &tmp.path().join("DDCFlow-Rust"),
        "windows.json",
        &config("fr"),
    );
    let mut store = start(tmp.path()).unwrap();
    assert!(store.portable);
    assert_eq!(store.load(true).unwrap().lang, "es");
    assert!(tmp.path().join("DDCFlow.data/.portable").is_file());
    assert!(store.destination().has_config(true).unwrap());
    assert!(!tmp.path().join("DDCFlow").exists());
    let saved = store.switch(&Config::default(), true, true).unwrap();
    assert_eq!(saved.lang, "fr");
    assert!(old.join(".portable").is_file());
    let reopened = start(tmp.path()).unwrap();
    assert!(!reopened.portable);
    assert_eq!(reopened.load(true).unwrap().lang, "fr");
}

#[test]
fn legacy_only_conversion_has_a_backup_and_keeps_simulation_selected() {
    let tmp = test_root();
    let new = tmp.path().join("DDCFlow");
    let mut source = serde_json::json!({"version":1,"lang":"es","showChangelogOnUpdate":true});
    source["profiles"] = serde_json::json!([]);
    source["devices"] = serde_json::json!({});
    let bytes = serde_json::to_vec(&source).unwrap();
    put(&new, "settings.json", &bytes);
    let store = start(tmp.path()).unwrap();
    assert!(!store.windows());
    assert_eq!(store.load(true).unwrap().lang, "es");
    assert_eq!(
        fs::read(backup(&new).join("destination/settings.json")).unwrap(),
        bytes
    );
    assert_eq!(
        fs::read(new.join("backups/legacy/settings.json")).unwrap(),
        bytes
    );
}

#[test]
fn malformed_destination_is_never_replaced_even_if_it_has_a_legacy_key() {
    let tmp = test_root();
    let new = tmp.path().join("DDCFlow");
    let old = tmp.path().join("DDCFlow-Rust");
    let invalid = br#"{"scheduler":true}"#;
    put(&new, "Settings.json", invalid);
    put(&old, "windows.json", &config("es"));
    assert!(start(tmp.path()).is_err());
    assert_eq!(fs::read(new.join("Settings.json")).unwrap(), invalid);
    assert!(!new.join(".migrated-v1").exists());
}

#[test]
fn identical_manual_copy_and_active_file_keep_mode_and_one_verified_snapshot() {
    let tmp = test_root();
    let new = tmp.path().join("DDCFlow");
    let old = tmp.path().join("DDCFlow-Rust");
    let bytes = config("en");
    put(&old, ".windows", b"1");
    put(&old, "windows.json", &bytes);
    put(&new, "windows.json", &bytes);
    let store = start(tmp.path()).unwrap();
    assert!(store.windows());
    let saved = backup(&new);
    for path in [
        old.join("windows.json"),
        new.join("windows.json"),
        new.join("Settings.json"),
        saved.join("source/windows.json"),
        saved.join("destination/windows.json"),
    ] {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
    assert!(start(tmp.path()).unwrap().windows());
    assert_eq!(saved, backup(&new));
}

#[test]
fn interrupted_commit_rolls_back_and_can_be_retried() {
    let tmp = test_root();
    let old = tmp.path().join("DDCFlow-Rust");
    let new = tmp.path().join("DDCFlow");
    put(&old, ".windows", b"1");
    put(&old, "windows.json", &config("fr"));
    put(&old, "simulator.json", &config("de"));
    // Another writer created the simulator file after the initial snapshot.
    put(&new, "simulator.json", &config("en"));
    let mut pending = std::collections::BTreeMap::new();
    pending.insert(".windows".into(), b"1".to_vec());
    pending.insert("Settings.json".into(), config("fr"));
    pending.insert("simulator.json".into(), config("de"));
    assert!(upgrade::commit(&new, &Default::default(), pending).is_err());
    for name in [".windows", ".migrated-v1", "Settings.json"] {
        assert!(!new.join(name).exists());
    }
    let store = start(tmp.path()).unwrap();
    assert_eq!(store.load(true).unwrap().lang, "fr");
    assert_eq!(store.load(false).unwrap().lang, "en");
    assert!(store.windows());
}

#[test]
fn ordinary_startup_does_not_depend_on_optional_translation_files() {
    let tmp = test_root();
    let new = tmp.path().join("DDCFlow");
    put(&new, "Settings.json", &config("en"));
    put(&new, "language", b"unavailable");
    let store = start(tmp.path()).unwrap();
    assert_eq!(store.load(true).unwrap().lang, "en");
    assert!(!new.join("backups").exists());
}

#[test]
fn invalid_source_or_blocked_backup_cannot_commit_a_partial_upgrade() {
    for blocked in [true, false] {
        let tmp = test_root();
        let old = tmp.path().join("DDCFlow-Rust");
        let new = tmp.path().join("DDCFlow");
        let bytes = if blocked {
            config("de")
        } else {
            b"{}".to_vec()
        };
        put(&old, "windows.json", &bytes);
        put(&old, ".windows", b"1");
        if blocked {
            put(&new, "backups", b"blocked");
        }
        assert!(start(tmp.path()).is_err());
        assert_eq!(fs::read(old.join("windows.json")).unwrap(), bytes);
        for name in [".windows", ".migrated-v1", "Settings.json"] {
            assert!(!new.join(name).exists());
        }
    }
}
