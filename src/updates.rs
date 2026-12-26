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

// Rendered only as plain text. Collapse whitespace and remove invisible
// direction overrides even from the locally cached preview.
fn preview(text: &str) -> String {
    let mut clean = String::new();
    let mut gap = false;
    for c in text.chars() {
        if c.is_whitespace() || c.is_control() {
            gap = !clean.is_empty();
        } else if !matches!(c, '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
        {
            if gap {
                clean.push(' ');
                gap = false;
            }
            clean.push(c);
            if clean.len() > MAX_NOTES * 4 {
                break;
            }
        }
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
    fn plain_preview_is_bounded_and_cached_as_data_only() {
        let mut value: serde_json::Value = serde_json::from_slice(&sample("v1.0.0")).unwrap();
        value["body"] =
            format!("  <b>Text</b>\n\0\u{202e}[Link](file) {}", "é".repeat(2000)).into();
        let entry = parse_response(200, &serde_json::to_vec(&value).unwrap()).unwrap();
        assert_eq!(entry.notes.chars().count(), MAX_NOTES + 1);
        assert!(entry.notes.starts_with("<b>Text</b> [Link](file) é"));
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
