use std::{collections::BTreeMap, sync::LazyLock};
use windows_sys::Win32::System::SystemServices::{LANG_FRENCH, LANG_GERMAN, LANG_SPANISH};

#[cfg(test)]
thread_local! {
    pub static TEST_UI_LANGUAGE: std::cell::Cell<Option<u16>> = const { std::cell::Cell::new(Some(0x0407)) };
}

pub fn user_language() -> &'static str {
    #[cfg(not(test))]
    let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    #[cfg(test)]
    let id = TEST_UI_LANGUAGE
        .get()
        .expect("unexpected display language lookup");

    // PRIMARYLANGID keeps the low ten bits and discards the regional variant.
    match u32::from(id) & 0x03ff {
        LANG_GERMAN => "de",
        LANG_FRENCH => "fr",
        LANG_SPANISH => "es",
        _ => "en",
    }
}

pub const NAMES: [&str; 4] = ["de", "en", "fr", "es"];
pub const LANGS: [&str; 4] = ["Deutsch", "English", "Français", "Español"];
const PACKS: [&str; 4] = [
    include_str!("../language/de.tsv"),
    include_str!("../language/en.tsv"),
    include_str!("../language/fr.tsv"),
    include_str!("../language/es.tsv"),
];
static TABLE: LazyLock<[BTreeMap<&str, &str>; 4]> =
    LazyLock::new(|| PACKS.map(|p| p.lines().filter_map(|s| s.split_once('\t')).collect()));
pub fn t(lang: &str, key: &str) -> &'static str {
    let i = NAMES.iter().position(|&n| n == lang).unwrap_or_default();
    TABLE[i]
        .get(key)
        .or_else(|| TABLE[0].get(key))
        .copied()
        .unwrap_or("…")
}
pub fn port_key(n: u8) -> &'static str {
    match n {
        1 => "portVga1",
        2 => "portVga2",
        3 => "portDvi1",
        4 => "portDvi2",
        15 => "portDp1",
        16 => "portDp2",
        17 => "portHdmi1",
        18 => "portHdmi2",
        _ => "",
    }
}
#[test]
fn same_language_keys() {
    for (i, p) in TABLE.iter().enumerate() {
        assert_eq!(p.len(), PACKS[i].lines().count());
        assert!(p.keys().eq(TABLE[0].keys()));
        for (k, v) in p {
            assert_eq!(
                v.matches('{').count(),
                TABLE[0][k].matches('{').count(),
                "{k}"
            );
        }
    }
}

use super::{Check, store};

#[derive(Default)]
pub struct Languages {
    packs: BTreeMap<String, BTreeMap<String, String>>,
    pub partial: bool,
}
fn slots(text: &str) -> Vec<&str> {
    let mut keys: Vec<_> = text
        .split('{')
        .skip(1)
        .map(|p| p.split_once('}').map_or("", |(k, _)| k))
        .collect();
    keys.sort();
    keys
}
impl Languages {
    pub fn choices(&self) -> Vec<(String, String)> {
        NAMES
            .into_iter()
            .zip(LANGS)
            .map(|(id, name)| (name.to_string(), id.to_string()))
            .chain(self.packs.keys().map(|id| (id.to_uppercase(), id.clone())))
            .collect()
    }
    pub fn available(&self, lang: &str) -> bool {
        NAMES.contains(&lang) || self.packs.contains_key(lang)
    }
    pub fn label(&self, lang: &str) -> String {
        self.choices()
            .into_iter()
            .find(|(_, code)| code == lang)
            .map(|v| v.0)
            .unwrap_or_else(|| lang.to_uppercase())
    }
    pub fn lookup(&self, lang: &str, key: &str) -> &str {
        self.packs
            .get(lang)
            .and_then(|p| p.get(key))
            .map(String::as_str)
            .unwrap_or_else(|| t(if NAMES.contains(&lang) { lang } else { "en" }, key))
    }
    fn add(&mut self, code: &str, bytes: &[u8]) -> Check<()> {
        if NAMES.contains(&code) || self.packs.contains_key(code) {
            return Ok(());
        }
        let mut map: BTreeMap<String, String> =
            serde_json::from_slice(bytes).map_err(|_| "languageError")?;
        map.retain(|k, v| {
            TABLE[1].get(k.as_str()).is_some_and(|src| {
                !v.trim().is_empty()
                    && v.len() <= 2048
                    && !v.chars().any(|c| {
                        c.is_control()
                            || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
                    })
                    && slots(v) == slots(src)
                    && v.matches('}').count() == src.matches('}').count()
            })
        });
        self.partial |= map.len() != TABLE[1].len();
        self.packs.insert(code.to_string(), map);
        Ok(())
    }
    pub fn load(store: &store::Store, template: bool) -> Check<Self> {
        let mut all = Self::default();
        if store.sandbox {
            return Ok(all);
        }
        let dir = store.dir().join("language");
        if template && !dir.join("en.json").exists() {
            let bytes = serde_json::to_vec_pretty(&TABLE[1]).map_err(|_| "languageError")?;
            store::write(&dir.join("en.json"), &bytes, false).map_err(|_| "languageError")?;
        }
        if !dir.is_dir() {
            return Ok(all);
        }
        for entry in std::fs::read_dir(dir)
            .map_err(|_| "languageError")?
            .take(64)
            .flatten()
        {
            if !entry.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }
            let path = entry.path();
            let Some(name) = path
                .file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_suffix(".json"))
            else {
                continue;
            };
            if !monitor_core::workspace::language_code(name) || NAMES.contains(&name) {
                continue;
            }
            if store::limited(&path, 1)
                .and_then(|bytes| all.add(name, &bytes))
                .is_err()
            {
                all.partial = true;
            }
        }
        Ok(all)
    }
}
#[test]
fn translations_are_plain_data_with_matching_placeholders() {
    let mut l = Languages::default();
    l.add(
        "it",
        br#"{"groups":"Gruppi","connected":"{wrong}","custom":"abc"}"#,
    )
    .unwrap();
    assert_eq!(l.lookup("it", "groups"), "Gruppi");
    assert_eq!(l.lookup("it", "connected"), t("en", "connected"));
    assert_eq!(l.lookup("it", "custom"), "…");
    assert!(l.partial);
}
