use monitor_core::Source;
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    De,
    En,
}
impl Lang {
    fn dictionary(self) -> &'static str {
        match self {
            Self::De => include_str!("../language/de.txt"),
            Self::En => include_str!("../language/en.txt"),
        }
    }
    pub fn t(self, key: &str) -> &'static str {
        self.dictionary()
            .lines()
            .filter_map(|line| line.split_once('='))
            .find(|(k, _)| *k == key)
            .map(|(_, value)| value)
            .unwrap_or("…")
    }
    pub fn source(self, s: Source) -> &'static str {
        self.t(match s {
            Source::DisplayPort => "dp",
            Source::Hdmi => "hdmi",
        })
    }
}
#[test]
fn same_keys_and_placeholders() {
    let keys = |lang: Lang| {
        lang.dictionary()
            .lines()
            .map(|line| {
                let (key, value) = line.split_once('=').unwrap();
                assert!(!value.is_empty());
                (key, value.matches("{n}").count())
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let de = keys(Lang::De);
    assert_eq!(de.len(), Lang::De.dictionary().lines().count());
    assert_eq!(de, keys(Lang::En));
}
