use super::*;
use lang::TEST_UI_LANGUAGE;

fn open(root: &Path) -> Store {
    let mut store = Store::isolated(root);
    store.prepare().unwrap();
    store
}

#[test]
fn first_start_uses_the_display_language_in_each_mode() {
    let root = test_root();
    let mut store = open(root.path());
    for (id, expected) in [
        (0x0807, "de"), // Switzerland
        (0x0c07, "de"), // Austria
        (0x0409, "en"), // United States
        (0x0809, "en"), // United Kingdom
        (0x040c, "fr"), // France
        (0x0c0c, "fr"), // Canada
        (0x0c0a, "es"), // Spain
        (0x080a, "es"), // Mexico
        (0x0411, "en"), // Unsupported
        (0, "en"),      // Unavailable
    ] {
        TEST_UI_LANGUAGE.set(Some(id));
        let demo = store.load(false).unwrap();
        let windows = store.load(true).unwrap();
        assert_eq!(demo.lang, expected, "{id:#06x}");
        assert_eq!(windows.lang, expected, "{id:#06x}");
        assert!(!demo.profiles.is_empty() && windows.profiles.is_empty());
    }
    assert!(!store.dir().exists());
    store.sandbox = true;
    TEST_UI_LANGUAGE.set(Some(0x0c0c));
    let mut app = App::with_store(null_mut(), store);
    assert_eq!(app.t("settings"), lang::t("fr", "settings"));
    app.acknowledge_update();
    assert!(!app.store.dir().exists() && app.jobs == 0);
}

#[test]
fn first_start_and_manual_choices_survive_restarts_in_separate_files() {
    let root = test_root();
    TEST_UI_LANGUAGE.set(Some(0x0c0c));
    let mut app = App::with_store(null_mut(), open(root.path()));
    assert!(!app.real);
    app.acknowledge_update();
    assert_eq!(app.cfg.lang, "fr");
    drop(app);

    TEST_UI_LANGUAGE.set(Some(0x080a));
    let mut app = App::with_store(null_mut(), open(root.path()));
    assert_eq!(app.cfg.lang, "fr");
    let mut choice = app.cfg.clone();
    choice.lang = "de".into();
    app.preference(choice, false).unwrap();
    assert_eq!(app.jobs, 0);
    assert_eq!(app.store.load(true).unwrap().lang, "es");
    app.store.choose(true).unwrap();
    drop(app);

    // Only load the Windows configuration. Never start discovery.
    let mut app = App::with_store(null_mut(), open(root.path()));
    assert!(app.real && app.offline());
    let mut choice = app.cfg.clone();
    choice.lang = "pt-BR".into();
    app.preference(choice, false).unwrap();
    app.store.flush().unwrap();
    assert_eq!(app.jobs, 0);
    drop(app);

    TEST_UI_LANGUAGE.set(None); // A saved choice must not query Windows.
    let store = open(root.path());
    assert!(store.windows());
    assert_eq!(store.load(true).unwrap().lang, "pt-BR");
    assert_eq!(store.load(false).unwrap().lang, "de");
}

#[test]
fn missing_language_is_resolved_without_replacing_other_settings() {
    let root = test_root();
    let store = open(root.path());
    TEST_UI_LANGUAGE.set(Some(0x080a));
    for real in [false, true] {
        let file = store.file(real);
        for bytes in [
            br#"{"version":1,"theme":"light","pinned":true}"#.as_slice(),
            br#"{"lang":null,"theme":"light","pinned":true}"#,
            br#"{"lang":"","theme":"light","pinned":true}"#,
        ] {
            write(&file, bytes, true).unwrap();
            let cfg = store.load(real).unwrap();
            assert!(cfg.pinned && cfg.theme == "light");
            assert_eq!(cfg.lang, "es");
            assert_eq!(fs::read(&file).unwrap(), bytes);
        }
        let invalid = br#"{"lang":42}"#;
        write(&file, invalid, true).unwrap();
        assert!(store.load(real).is_err());
        assert_eq!(fs::read(file).unwrap(), invalid);
    }
}

fn backup_without_choice(legacy: bool) -> Vec<u8> {
    let mut source = serde_json::json!({"version": 1});
    source["profiles"] = serde_json::json!([]);
    source["devices"] = serde_json::json!({});
    if legacy {
        source["showChangelogOnUpdate"] = true.into();
    }
    serde_json::to_vec(&source).unwrap()
}

#[test]
fn legacy_upgrade_without_a_language_uses_the_same_default() {
    let root = test_root();
    let file = Store::isolated(root.path()).file(true);
    write(&file, &backup_without_choice(true), false).unwrap();
    TEST_UI_LANGUAGE.set(Some(0x0c0c));
    let store = open(root.path());
    TEST_UI_LANGUAGE.set(None);
    assert_eq!(store.load(true).unwrap().lang, "fr");

    let mut choice = store.load(true).unwrap();
    choice.lang = "de".into();
    store.save(&choice, true).unwrap();
    assert_eq!(store.import_settings().unwrap().lang, "de");
}

#[test]
fn backup_without_language_keeps_the_current_choice() {
    let mut app = App::new(null_mut(), true);
    app.cfg.lang = "es".into();
    TEST_UI_LANGUAGE.set(None);
    for legacy in [false, true] {
        app.preview_backup(&backup_without_choice(legacy)).unwrap();
        assert_eq!(app.remapped().unwrap().lang, "es");
        assert_eq!(app.jobs, 0);
    }
}
