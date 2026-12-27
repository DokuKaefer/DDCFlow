//! Local policy for anonymous release checks. No transport or device access.
use serde::{Deserialize, Serialize};
use std::fmt;

pub const MAX_RESPONSE: usize = 256 * 1024;
const MAX_NOTES: usize = 900;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Version([u32; 3]);

impl Version {
    fn parse(value: &str) -> Option<Self> {
        let mut parts = value.split('.');
        let mut numbers = [0; 3];
        for n in &mut numbers {
            let part = parts.next()?;
            if !part.bytes().all(|b| b.is_ascii_digit())
                || (part.starts_with('0') && part.len() > 1)
            {
                return None;
            }
            *n = part.parse().ok()?;
        }
        parts.next().is_none().then_some(Self(numbers))
    }

    pub fn page(self) -> String {
        format!("https://github.com/DokuKaefer/DDCFlow/releases/tag/v{self}")
    }
}
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch] = self.0;
        write!(f, "{major}.{minor}.{patch}")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub struct Release {
    pub version: Version,
    pub notes: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq, PartialEq)]
pub enum Failure {
    Connection,
    Invalid,
    Busy,
}

// Read labels only. Release notes never supply a destination, icon or action.
fn plain_line(line: &str) -> String {
    let mut label = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '!' if chars.peek() == Some(&'[') => {
                // Omit image descriptions as well as the image itself.
                while chars.peek().is_some_and(|c| *c != ']') {
                    chars.next();
                }
            }
            ']' if chars.peek() == Some(&'(') => {
                chars.next();
                let mut depth = 1;
                for ch in chars.by_ref() {
                    match ch {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        break;
                    }
                }
            }
            '<' if chars
                .peek()
                .is_some_and(|c| c.is_alphabetic() || "/!".contains(*c)) =>
            {
                for ch in chars.by_ref() {
                    if ch == '>' {
                        break;
                    }
                }
            }
            '[' | ']' | '*' | '`' | '~' => {}
            _ => label.push(c),
        }
    }
    label
        .replace("__", "")
        .split_whitespace()
        .filter(|word| {
            let lower = word.to_ascii_lowercase();
            !lower.contains("://")
                && !lower.starts_with("www.")
                && !lower.starts_with("mailto:")
                && !lower.starts_with("javascript:")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// Preserve a short introduction and the first change list as bounded plain
// text. Apply the same rules to a fresh response and a saved preview.
fn preview(text: &str) -> String {
    let mut source: String = text
        .chars()
        .take(MAX_NOTES * 4)
        .filter(|c| {
            !matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
        })
        .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
        .collect();
    // Versions through 0.4.2 collapsed the whole note into one line.
    if !source.contains('\n')
        && (source.contains("**") || source.contains("##") || source.contains(" | "))
    {
        for marker in ["- ", "* ", "• ", "## ", "### ", "| "] {
            source = source.replace(&format!(" {marker}"), &format!("\n{marker}"));
        }
    }
    let mut clean = String::new();
    let mut in_list = false;
    for line in source.lines().map(str::trim).filter(|s| !s.is_empty()) {
        if line.starts_with(['|', '>'])
            || line.starts_with("```")
            || line == "---"
            || line.matches('|').count() >= 2
        {
            break;
        }
        let item = ["- ", "* ", "+ ", "• "]
            .iter()
            .find_map(|m| line.strip_prefix(m));
        if in_list && item.is_none() {
            break;
        }
        if line.starts_with('#') {
            continue;
        }
        let plain = plain_line(item.unwrap_or(line));
        if plain.is_empty() {
            continue;
        }
        if !clean.is_empty() {
            clean.push('\n');
        }
        if item.is_some() {
            in_list = true;
            clean.push_str("• ");
        }
        clean.push_str(&plain);
    }
    if let Some((cut, _)) = clean.char_indices().nth(MAX_NOTES) {
        clean.truncate(cut);
        clean.push('…');
    }
    clean
}

pub fn parse_response(status: u32, bytes: &[u8]) -> Result<Release, Failure> {
    #[derive(Deserialize)]
    struct Latest {
        tag_name: String,
        draft: bool,
        prerelease: bool,
        body: Option<String>,
    }
    if matches!(status, 403 | 429) {
        return Err(Failure::Busy);
    }
    if status != 200 || bytes.len() > MAX_RESPONSE {
        return Err(Failure::Invalid);
    }
    let entry: Latest = serde_json::from_slice(bytes).map_err(|_| Failure::Invalid)?;
    if entry.draft || entry.prerelease {
        return Err(Failure::Invalid);
    }
    let version = entry
        .tag_name
        .strip_prefix('v')
        .and_then(Version::parse)
        .ok_or(Failure::Invalid)?;
    Ok(Release {
        version,
        notes: preview(entry.body.as_deref().unwrap_or_default()),
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Interval {
    #[default]
    Daily,
    Weekly,
    ThirtyDays,
}
impl Interval {
    pub const ALL: [Self; 3] = [Self::Daily, Self::Weekly, Self::ThirtyDays];
    fn seconds(self) -> u64 {
        match self {
            Self::Daily => 86_400,
            Self::Weekly => 7 * 86_400,
            Self::ThirtyDays => 30 * 86_400,
        }
    }
}

// One file per storage location, independent of device mode, backups and imports.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub automatic: bool,
    pub interval: Interval,
    pub last: Option<u64>,
    pub failure: Option<Failure>,
    latest: Option<Release>,
    skipped: Option<Version>,
    later: bool,
}

impl State {
    pub fn load(bytes: &[u8]) -> Self {
        let Ok(mut state) = serde_json::from_slice::<Self>(bytes) else {
            return Self::default();
        };
        if let Some(entry) = &mut state.latest {
            entry.notes = preview(&entry.notes);
        }
        state
    }

    pub fn due(&self, now: u64) -> bool {
        self.automatic
            && self
                .last
                .is_none_or(|last| now.saturating_sub(last) >= self.interval.seconds())
    }

    pub fn record(&mut self, now: u64, result: Result<Release, Failure>) {
        self.last = Some(now);
        match result {
            Ok(release) => {
                self.failure = None;
                self.latest = Some(release);
                self.later = false;
            }
            Err(error) => self.failure = Some(error),
        }
    }

    /// Only advertise a successful result, never a downgrade or stale error.
    pub fn checked_version(&self) -> Option<Version> {
        self.last?;
        let version = self.latest.as_ref()?.version;
        let installed = Version::parse(env!("CARGO_PKG_VERSION"))?;
        (self.failure.is_none() && version >= installed).then_some(version)
    }

    pub fn newer(&self) -> Option<&Release> {
        let installed = Version::parse(env!("CARGO_PKG_VERSION"))?;
        self.latest.as_ref().filter(|r| r.version > installed)
    }

    pub fn skipped(&self, version: Version) -> bool {
        self.skipped == Some(version)
    }

    pub fn notice(&self) -> Option<&Release> {
        self.newer()
            .filter(|r| !self.later && !self.skipped(r.version))
    }

    pub fn dismiss(&mut self, version: Version, skip: bool) {
        if self.newer().is_some_and(|r| r.version == version) {
            if skip {
                self.skipped = Some(version);
            } else {
                self.later = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(tag: &str) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({
            "tag_name": tag, "prerelease": false, "draft": false,
            "body": "Example", "html_url": "https://example.invalid/", "assets": []
        }))
        .unwrap()
    }
    fn release(tag: &str) -> Release {
        parse_response(200, &sample(tag)).unwrap()
    }

    #[test]
    fn only_canonical_stable_versions_are_candidates() {
        assert!(release("v1.10.0").version > release("v1.9.99").version);
        assert!(release("v2.0.0").version > release("v1.99.99").version);
        assert!(release("v0.1.10").version > release("v0.1.9").version);
        let mut state = State::default();
        for tag in ["v0.0.0", concat!("v", env!("CARGO_PKG_VERSION"))] {
            state.record(123, Ok(release(tag)));
            assert!(state.newer().is_none());
            assert_eq!(state.checked_version().is_some(), tag != "v0.0.0");
        }
        for tag in [
            "1.0.2",
            "V1.0.2",
            "v0.04.1",
            "v1.0",
            "v.1.0",
            "v+1.0.0",
            "v1.0.0.1",
            "v1.0.2-beta",
            "v1.0.0+build",
            "v1.0.2 ",
            "v1.0.2\n",
            "v1.0.3/../",
            "v1.0.2?x",
            "v１.2.3",
            "v4294967296.0.0",
        ] {
            assert_eq!(parse_response(200, &sample(tag)), Err(Failure::Invalid));
        }
        assert_eq!(
            release("v2.3.4").version.page(),
            "https://github.com/DokuKaefer/DDCFlow/releases/tag/v2.3.4"
        );
    }

    #[test]
    fn reject_bad_status_ambiguous_json_drafts_and_excess_data() {
        let bytes = sample("v5.0.1");
        for status in [204, 301, 302, 307, 401, 403, 404, 429, 500] {
            assert!(parse_response(status, &bytes).is_err());
        }
        for bytes in [
            b"".as_slice(),
            b"<html>",
            b"\xff",
            br#"{"tag_name":"v3.0.1"}"#,
            br#"{"tag_name":"v3.0.1","draft":true,"prerelease":false}"#,
            br#"{"tag_name":"v3.0.1","draft":false,"prerelease":true}"#,
            br#"{"tag_name":"v3.0.1","draft":false,"draft":true,"prerelease":false}"#,
            br#"{"tag_name":"v3.0.1","draft":false,"prerelease":false,"body":[]}"#,
        ] {
            assert_eq!(parse_response(200, bytes), Err(Failure::Invalid));
        }
        let mut padded = bytes;
        padded.resize(MAX_RESPONSE, b' ');
        assert!(parse_response(200, &padded).is_ok());
        padded.push(b' ');
        assert!(parse_response(200, &padded).is_err());
    }

    #[test]
    fn update_notes_keep_changes_and_omit_downloads_even_from_an_old_cache() {
        let body = "**New controls**\r\n\r\n- One **click**.\r\n- See [changes](https://example.invalid/path).\r\n\r\n### Downloads\r\n| File | Link |\r\n| --- | --- |";
        let expected = "New controls\n• One click.\n• See changes.";
        assert_eq!(preview(body), expected);
        let mut state = State::default();
        let mut cached = release("v99.0.0");
        cached.notes = body.split_whitespace().collect::<Vec<_>>().join(" ");
        state.record(123, Ok(cached));
        for _ in 0..2 {
            state = State::load(&serde_json::to_vec(&state).unwrap());
            assert_eq!(state.notice().unwrap().notes, expected);
        }
    }

    #[test]
    fn update_notes_are_text_only_even_for_untrusted_markup() {
        let text = "## Highlights\n* <b>One</b> [click](javascript:void(0))\n* Two\u{202e} https://example.invalid/file\n\n| Asset | Target |";
        assert_eq!(preview(text), "• One click\n• Two");
        assert_eq!(preview("![image](https://example.invalid/image)"), "");
        assert_eq!(preview("### Downloads\n| App | Download |"), "");
        assert_eq!(preview("A & B: 10% - 20%"), "A & B: 10% - 20%");
    }

    #[test]
    fn plain_preview_is_bounded_and_cached_as_data_only() {
        let mut value: serde_json::Value = serde_json::from_slice(&sample("v1.0.0")).unwrap();
        value["body"] =
            format!("  <b>Text</b>\n\0\u{202e}[Link](file) {}", "é".repeat(2000)).into();
        let entry = parse_response(200, &serde_json::to_vec(&value).unwrap()).unwrap();
        assert_eq!(entry.notes.chars().count(), MAX_NOTES + 1);
        assert!(entry.notes.starts_with("Text\nLink é"));
        assert!(entry.notes.ends_with('…'));
        assert_eq!(preview(&entry.notes), entry.notes);
        value["body"] = serde_json::Value::Null;
        assert!(
            parse_response(200, &serde_json::to_vec(&value).unwrap())
                .unwrap()
                .notes
                .is_empty()
        );
    }

    #[test]
    fn no_opt_in_from_defaults_or_broken_data_and_errors_obey_the_interval() {
        for state in [
            State::default(),
            State::load(b"oops"),
            State::load(br#"{"automatic":true}"#),
        ] {
            assert_eq!(state.interval, Interval::Daily);
            assert!(!state.due(u64::MAX));
        }
        let mut state = State {
            automatic: true,
            ..Default::default()
        };
        assert!(state.due(12));
        state.record(12, Err(Failure::Connection));
        for (interval, days) in Interval::ALL.into_iter().zip([1, 7, 30]) {
            state.interval = interval;
            assert!(!state.due(11));
            assert!(!state.due(11 + days * 86400));
            assert!(state.due(12 + days * 86400));
        }
        state.automatic = false;
        assert!(!state.due(u64::MAX));
    }

    #[test]
    fn later_and_skip_survive_restart_and_only_apply_to_the_shown_release() {
        let mut state = State::default();
        let next = release("v99.0.0");
        state.record(1, Ok(next.clone()));
        state.dismiss(next.version, false);
        assert!(state.notice().is_none());
        let reload = |state: &State| State::load(&serde_json::to_vec(state).unwrap());
        state = reload(&state);
        assert!(state.notice().is_none());
        state.record(2, Ok(next.clone()));
        assert_eq!(state.notice(), Some(&next));
        state.record(3, Err(Failure::Connection));
        assert_eq!(state.notice(), Some(&next));
        state.dismiss(next.version, true);
        state = reload(&state);
        state.record(4, Ok(next.clone()));
        assert!(state.notice().is_none());
        let newer = release("v99.0.1");
        state.record(5, Ok(newer.clone()));
        state.dismiss(next.version, true);
        assert_eq!(state.notice(), Some(&newer));
        assert_eq!(state.failure, None);
    }
}
