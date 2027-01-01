//! Persistent user choices. Live readings, credentials and hardware identifiers stay out.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap as Map, HashSet};

pub const NAME_LIMIT: usize = 64;
pub const PROGRAM_LIMIT: usize = 96;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Symbol {
    pub color: Option<u32>,
    pub step: Option<u8>,
    pub pair: Option<[u8; 2]>,
    pub wheel: bool,
    pub middle: bool,
}
impl Default for Symbol {
    fn default() -> Self {
        Self {
            color: None,
            step: None,
            pair: None,
            wheel: true,
            middle: true,
        }
    }
}
impl Symbol {
    pub fn ink(&self, i: usize) -> u32 {
        self.color.unwrap_or([0xffc561, 0x87bcff, 0x62d9c6][i])
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    pub mods: u8,
    pub field: usize,
    pub target: String,
}
impl Binding {
    pub fn new(mods: u8, field: usize) -> Self {
        Self {
            mods,
            field,
            target: "pointer".into(),
        }
    }
}
pub type Check<T> = Result<T, &'static str>;
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Personalize {
    pub power: bool,
    pub external_sleep: bool,
    pub automatic: bool,
    pub extra: Vec<u8>,
    pub options: [Symbol; 3],
    pub name: String,
    pub labels: Map<u8, String>,
    pub ports: Vec<u8>,
    pub symbols: [bool; 3],
}
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub inputs: Map<String, Option<u8>>,
    // Absence means unchanged. A stored zero is an explicit target.
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub levels: Map<String, [Option<u8>; 3]>,
    pub shortcut: String,
    pub favorite: bool,
}
impl Profile {
    pub fn targets(&self) -> impl Iterator<Item = &String> {
        self.inputs.keys().chain(
            self.levels
                .keys()
                .filter(|id| !self.inputs.contains_key(*id)),
        )
    }
    pub fn has_changes(&self) -> bool {
        self.inputs.values().any(Option::is_some)
            || self.levels.values().flatten().any(Option::is_some)
    }
}
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub members: Vec<String>,
}
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Schedule {
    pub name: String,
    pub time: String,
    pub days: u8,
    pub date: String,
    pub enabled: bool,
    pub skip: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub skip_date: String,
    pub profile: String,
    pub target: String,
    pub levels: [Option<u8>; 3],
    pub fired: String,
    pub ask: bool,
    pub sun: i8,
    pub offset: i16,
    pub fade: u16,
}
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub program: String,
    pub enter: String,
    pub leave: String,
    pub maximized: bool,
    pub enabled: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Run>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<ValueChange>,
    pub version: u8,
    // Keep an absent choice distinguishable from every saved language.
    #[serde(default, deserialize_with = "read_language")]
    pub lang: String,
    pub theme: String,
    pub confirm: bool,
    pub hide: bool,
    pub pinned: bool,
    pub api: bool,
    pub profiles: Vec<Profile>,
    pub devices: Map<String, Personalize>,
    pub groups: Vec<Group>,
    pub steps: u8,
    pub other_steps: [Option<u8>; 2],
    pub bindings: [Vec<Binding>; 2],
    pub middle: bool,
    pub osd_theme: usize,
    pub sync_seconds: u32,
    pub toggle: [u8; 2],
    pub wheel: bool,
    pub tray_wheel: bool,
    pub target: String,
    pub field: usize,
    pub osd: bool,
    pub duration: u32,
    pub position: u8,
    pub plans: Vec<Schedule>,
    pub rules: Vec<Rule>,
    pub pause: String,
    pub vacation: [String; 2],
    pub history: Vec<String>,
    pub sync: Option<(String, String)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved_sync: Option<(String, String)>,
    pub location: Option<(f64, f64)>,
    pub shortcuts: bool,
    pub login: String,
    pub shutdown: String,
    pub global: bool,
    pub show_changes: bool,
    pub last_version: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Outcome {
    Waiting,
    Success,
    Partial,
    Skipped,
    Failed,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub id: u64,
    #[serde(default)]
    pub second: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<String>,
    pub due: (String, u16),
    pub recorded: (String, u16),
    pub trigger: String,
    pub name: String,
    pub target: String,
    pub values: [Option<u8>; 3],
    pub outcome: Outcome,
    pub reason: String,
}
impl Run {
    fn valid(&self) -> bool {
        [&self.due, &self.recorded]
            .iter()
            .all(|(d, m)| valid_date(d) && *m < 1440)
            && self.second < 60
            && self.targets.len() <= 128
            && self.targets.iter().all(|id| clean(id, 256))
            && clean(&self.name, 160)
            && (self.target.is_empty() || clean(&self.target, 160))
            && self.values.iter().flatten().all(|&v| v <= 100)
            && [&self.trigger, &self.reason]
                .iter()
                .all(|v| v.len() <= 48 && v.bytes().all(|c| c.is_ascii_alphanumeric()))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChangeSource {
    Slider,
    Wheel,
    MiddleClick,
    Profile,
    Automation,
    Sync,
    Command,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ValueChange {
    pub date: String,
    pub second: u32,
    pub device: String,
    pub name: String,
    pub field: usize,
    pub before: Option<u8>,
    pub after: u8,
    // Keep the original source readable by 0.3.12. It ignores the new marker.
    pub source: ChangeSource,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub restored: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<u64>,
}

impl ValueChange {
    pub fn same_control(&self, other: &Self) -> bool {
        self.device == other.device && self.field == other.field
    }

    fn valid(&self) -> bool {
        valid_date(&self.date)
            && self.second < 86400
            && clean(&self.device, 256)
            && clean(&self.name, NAME_LIMIT)
            && self.field < 3
            && self.after <= 100
            && self.before.is_none_or(|v| v <= 100 && v != self.after)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            lang: "en".into(),
            theme: "dark".into(),
            confirm: true,
            hide: false,
            pinned: false,
            api: false,
            profiles: vec![],
            devices: Map::new(),
            groups: vec![],
            steps: 5,
            other_steps: [None; 2],
            bindings: [
                vec![Binding::new(0, 0), Binding::new(1, 1), Binding::new(2, 2)],
                vec![Binding::new(5, 0)],
            ],
            middle: true,
            osd_theme: 0,
            sync_seconds: 30,
            toggle: [30, 80],
            wheel: true,
            tray_wheel: false,
            target: "pointer".into(),
            field: 0,
            osd: true,
            duration: 1500,
            position: 7,
            plans: vec![],
            rules: vec![],
            pause: String::new(),
            vacation: Default::default(),
            history: vec![],
            events: vec![],
            changes: vec![],
            sync: None,
            saved_sync: None,
            location: None,
            shortcuts: false,
            login: String::new(),
            shutdown: String::new(),
            global: false,
            show_changes: true,
            last_version: String::new(),
        }
    }
}
pub fn clean(value: &str, limit: usize) -> bool {
    !value.trim().is_empty()
        && value.chars().count() <= limit
        && !value.chars().any(char::is_control)
}
pub fn clock_time(t: &str) -> Option<u16> {
    let (h, m) = t.split_once(':')?;
    if h.len() > 2 || m.len() != 2 {
        return None;
    }
    let h = h.parse::<u16>().ok()?;
    let m = m.parse::<u16>().ok()?;
    if h < 24 && m < 60 {
        Some(h * 60 + m)
    } else {
        None
    }
}
pub fn valid_date(date: &str) -> bool {
    let v: Vec<_> = date
        .split('-')
        .filter_map(|s| s.parse::<usize>().ok())
        .collect();
    if let [y, m, d] = v.as_slice()
        && date == format!("{y:04}-{m:02}-{d:02}")
        && (1970..=9999).contains(y)
        && (1..=12).contains(m)
    {
        let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
        (1..=[
            31,
            if leap { 29 } else { 28 },
            31,
            30,
            31,
            30,
            31,
            31,
            30,
            31,
            30,
            31,
        ][m - 1])
            .contains(d)
    } else {
        false
    }
}
fn read_language<'de, D: serde::Deserializer<'de>>(data: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(data)?.unwrap_or_default())
}

pub fn missing_language(settings: &serde_json::Value) -> bool {
    settings["lang"].is_null() || settings["lang"] == ""
}

pub fn language_code(code: &str) -> bool {
    let (main, region) = code.split_once('-').unwrap_or((code, ""));
    (2..=3).contains(&main.len())
        && main.bytes().all(|c| c.is_ascii_lowercase())
        && (main == code || (region.len() == 2 && region.bytes().all(|c| c.is_ascii_alphabetic())))
}
impl Config {
    pub fn on_vacation(&self, date: &str) -> bool {
        !self.vacation[0].is_empty()
            && self.vacation[0].as_str() <= date
            && date <= self.vacation[1].as_str()
    }
    pub fn paused(&self, date: &str) -> bool {
        self.pause == date || self.on_vacation(date)
    }
    pub fn demo() -> Self {
        let mut cfg = Self {
            confirm: false,
            ..Self::default()
        };
        for (i, key) in ["notebook", "desktop", "console"].iter().enumerate() {
            let mut profile = Profile {
                id: key.to_string(),
                favorite: i < 2,
                ..Profile::default()
            };
            for num in 1..=4 {
                let input = match i {
                    0 => Some(15),
                    1 => Some(17),
                    _ => {
                        if num == 4 {
                            Some(17)
                        } else {
                            None
                        }
                    }
                };
                profile.inputs.insert(format!("demo-{num}"), input);
            }
            cfg.profiles.push(profile);
        }
        cfg
    }
    pub fn step(&self, k: usize) -> u8 {
        if k == 0 {
            self.steps
        } else {
            self.other_steps[k - 1].unwrap_or(self.steps)
        }
    }
    pub fn check(&self) -> Check<()> {
        if self
            .other_steps
            .iter()
            .flatten()
            .any(|v| !(1..=100).contains(v))
            || self.osd_theme > 2
            || !(5..=3600).contains(&self.sync_seconds)
        {
            return Err("wheelRange");
        }
        for (i, rows) in self.bindings.iter().enumerate() {
            let mut used = HashSet::new();
            for b in rows {
                if b.mods > 7 || b.mods < i as u8 || b.field >= 3 || !used.insert(b.mods) {
                    return Err("wheelRange");
                }
            }
        }
        for d in self.devices.values() {
            if d.extra.contains(&0) || d.extra.len() > 255 {
                return Err("invalidCode");
            }
            for s in &d.options {
                if s.color.is_some_and(|c| c > 0xffffff)
                    || s.step.is_some_and(|n| n == 0 || n > 100)
                    || s.pair.is_some_and(|[a, b]| a == b || a > 100 || b > 100)
                {
                    return Err("wheelRange");
                }
            }
        }
        if self.version != 1
            || !language_code(&self.lang)
            || !matches!(self.theme.as_str(), "dark" | "light" | "system")
            || self.profiles.len() > 128
            || self.groups.len() > 64
            || self.plans.len() > 128
            || self.rules.len() > 64
            || self.devices.len() > 128
            || self
                .saved_sync
                .iter()
                .any(|(source, group)| !clean(source, 256) || !clean(group, 256))
            || self.history.len() + self.events.len() > 100
            || self.events.iter().any(|e| !e.valid())
            || self.changes.len() > 100
            || self.changes.iter().any(|v| !v.valid())
            || self.history.iter().any(|v| !clean(v, 320))
            || self.field >= 3
            || self.position > 8
            || !(400..=10000).contains(&self.duration)
            || self.steps == 0
            || self.steps > 100
            || self.toggle[0] == self.toggle[1]
            || self.toggle.iter().any(|v| *v > 100)
            || self.location.is_some_and(|(a, b)| {
                !(-90.0..=90.0).contains(&a) || !(-180.0..=180.0).contains(&b)
            })
        {
            return Err("backupInvalid");
        }
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        let mut hotkeys = HashSet::new();
        for p in &self.profiles {
            if !clean(&p.id, 96)
                || !ids.insert(&p.id)
                || (!clean(&p.name, NAME_LIMIT)
                    && !(p.name.is_empty()
                        && matches!(p.id.as_str(), "notebook" | "desktop" | "console")))
                || !names.insert(if p.name.is_empty() {
                    p.id.clone()
                } else {
                    p.name.to_lowercase()
                })
            {
                return Err("duplicate");
            }
            if !p.shortcut.is_empty()
                && (parse_shortcut(&p.shortcut).is_none()
                    || !hotkeys.insert(parse_shortcut(&p.shortcut)))
            {
                return Err("profileWarn");
            }
            if p.targets().count() > 64
                || p.inputs.values().flatten().any(|n| *n == 0)
                || p.levels
                    .iter()
                    .any(|(id, values)| !clean(id, 96) || values.iter().flatten().any(|v| *v > 100))
                || !p.has_changes()
            {
                return Err("needValue");
            }
        }
        for g in &self.groups {
            if !clean(&g.id, 96)
                || !ids.insert(&g.id)
                || !clean(&g.name, NAME_LIMIT)
                || g.members.is_empty()
                || g.members.len() > 64
                || g.members.iter().collect::<HashSet<_>>().len() != g.members.len()
            {
                return Err("groupRequired");
            }
        }
        for d in self.devices.values() {
            if (!d.name.is_empty() && !clean(&d.name, NAME_LIMIT))
                || d.labels.values().any(|v| !clean(v, NAME_LIMIT))
                || d.ports.contains(&0)
            {
                return Err("invalidChange");
            }
        }
        for p in &self.plans {
            if !clean(&p.name, NAME_LIMIT)
                || clock_time(&p.time).is_none()
                || (!p.skip_date.is_empty() && !valid_date(&p.skip_date))
                || p.days > 127
                || (p.date.is_empty() && p.days == 0)
                || (!p.date.is_empty() && !valid_date(&p.date))
                || !(-1..=1).contains(&p.sun)
                || !(-720..=720).contains(&p.offset)
                || p.fade > 720
                || p.levels.iter().flatten().any(|n| *n > 100)
                || (p.profile.is_empty() && !p.levels.iter().any(Option::is_some))
            {
                return Err("planInvalid");
            }
        }
        if self.rules.iter().any(|r| {
            !clean(&r.program, PROGRAM_LIMIT)
                || !r.program.to_ascii_lowercase().ends_with(".exe")
                || r.program.contains(['\\', '/'])
                || r.enter.is_empty()
        }) {
            return Err("ruleInvalid");
        }
        Ok(())
    }
    pub fn restored(data: &[u8]) -> Check<Self> {
        let mut cfg = Self::for_review(data, "en")?;
        cfg.disable_automation();
        Ok(cfg)
    }
    pub fn for_review(data: &[u8], fallback_language: &str) -> Check<Self> {
        if data.len() > 8 * 1024 * 1024 {
            return Err("backupInvalid");
        }
        let mut value: serde_json::Value =
            serde_json::from_slice(data).map_err(|_| "backupInvalid")?;
        if value["version"] != 1 || !value["profiles"].is_array() || !value["devices"].is_object() {
            return Err("backupInvalid");
        }
        if missing_language(&value) {
            value["lang"] = fallback_language.into();
        }
        let mut cfg: Self = if crate::migration::compatible(&value) {
            crate::migration::convert(value)?
        } else {
            serde_json::from_value(value).map_err(|_| "backupInvalid")?
        };
        cfg.check()?;
        cfg.api = false;
        cfg.shortcuts = false;
        cfg.global = false;
        cfg.confirm = true;
        // A backup cannot grant permission to darken a connected screen.
        for device in cfg.devices.values_mut() {
            device.power = false;
            device.external_sleep = false;
        }
        cfg.tray_wheel = false;
        Ok(cfg)
    }
    pub fn disable_automation(&mut self) {
        if self.sync.is_some() {
            self.saved_sync = self.sync.take();
        }
        self.login.clear();
        self.shutdown.clear();
        for r in &mut self.rules {
            r.enabled = false;
        }
        for p in &mut self.plans {
            p.enabled = false;
        }
    }
    pub fn record_change(&mut self, mut change: ValueChange) {
        // A scheduled fade may send dozens of steps to the same control.
        if change.run.is_some()
            && let Some(i) = self
                .changes
                .iter()
                .position(|v| v.run == change.run && v.same_control(&change))
        {
            change.before = self.changes.remove(i).before;
        }
        if change.valid() {
            let at = self
                .changes
                .partition_point(|v| (&v.date, v.second) > (&change.date, change.second));
            self.changes.insert(at, change);
            self.changes.truncate(100);
        }
    }
    pub fn record(&mut self, mut entry: Run) -> u64 {
        let id = self.events.first().map_or(1, |e| e.id.wrapping_add(1));
        entry.id = id;
        self.events.insert(0, entry);
        self.events.truncate(100);
        self.history.truncate(100 - self.events.len());
        id
    }
    pub fn finish_run(
        &mut self,
        id: u64,
        outcome: Outcome,
        reason: &str,
        at: (String, u32),
    ) -> bool {
        if let Some(e) = self
            .events
            .iter_mut()
            .find(|e| e.id == id && e.outcome == Outcome::Waiting)
        {
            e.outcome = outcome;
            e.reason = reason.into();
            e.recorded = (at.0, (at.1 / 60) as u16);
            e.second = (at.1 % 60) as u16;
            true
        } else {
            false
        }
    }
    pub fn interrupt_runs(&mut self) {
        for entry in self
            .events
            .iter_mut()
            .filter(|e| e.outcome == Outcome::Waiting)
        {
            entry.outcome = Outcome::Skipped;
            entry.reason = "interrupted".to_owned();
        }
    }
    pub fn has_binding(&self, id: &str) -> bool {
        self.bindings.iter().flatten().any(|b| b.target == id) || self.target == id
    }
    pub fn uses(&self, id: &str) -> bool {
        self.plans.iter().any(|p| p.profile == id || p.target == id)
            || self.rules.iter().any(|r| r.enter == id || r.leave == id)
            || self.login == id
            || self.shutdown == id
            || self.has_binding(id)
            || self.sync.as_ref().is_some_and(|(_, group)| group == id)
    }
}
pub fn parse_shortcut(s: &str) -> Option<(u32, u32)> {
    let s = s.to_ascii_uppercase();
    let mut parts: Vec<_> = s.split('+').map(str::trim).collect();
    let k = parts.pop()?;
    let key = if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() {
        k.as_bytes()[0] as u32
    } else {
        let f = k.strip_prefix('F')?.parse::<u32>().ok()?;
        if !(1..=24).contains(&f) {
            return None;
        }
        111 + f
    };
    let mut mods = 0;
    for v in parts {
        let m = match v {
            "CTRL" | "STRG" => 2,
            "ALT" => 1,
            "SHIFT" | "UMSCHALT" => 4,
            _ => return None,
        };
        if mods & m != 0 {
            return None;
        }
        mods |= m
    }
    (mods != 0).then_some((mods, key))
}
// NOAA fractional-year approximation. Return no event during polar day/night.
pub fn solar(day: u16, loc: (f64, f64), sun: i8, zone: i32) -> Option<u16> {
    let g = std::f64::consts::TAU / 365.0 * (day as f64 - 1.);
    let eq = 229.18
        * (0.000075 + 0.001868 * g.cos()
            - 0.032077 * g.sin()
            - 0.014615 * (2. * g).cos()
            - 0.040849 * (2. * g).sin());
    let decl = 0.006918 - 0.399912 * g.cos() + 0.070257 * g.sin() - 0.006758 * (2. * g).cos()
        + 0.000907 * (2. * g).sin()
        - 0.002697 * (3. * g).cos()
        + 0.00148 * (3. * g).sin();
    let lat = loc.0.to_radians();
    let hour = (90.833f64.to_radians().cos() / (lat.cos() * decl.cos()) - lat.tan() * decl.tan())
        .acos()
        .to_degrees();
    hour.is_finite().then(|| {
        (720. - 4. * loc.1 - eq + sun as f64 * hour * 4. + zone as f64)
            .round()
            .rem_euclid(1440.) as u16
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar() {
        assert!(valid_date("2028-02-29"));
        assert!(!valid_date("2027-02-29"));
        assert!(clock_time("24:00").is_none());
        assert!(solar(172, (89., 0.), 1, 0).is_none());
    }
    #[test]
    fn safe_restore() {
        let mut c = Config::demo();
        c.shortcuts = true;
        c.api = true;
        c.global = true;
        let bytes = serde_json::to_vec(&c).unwrap();
        let restored = Config::restored(&bytes).unwrap();
        assert!(!restored.shortcuts && !restored.api && !restored.global && restored.confirm);
        assert!(Config::restored(b"{}").is_err());
    }
    #[test]
    fn shortcuts() {
        assert_eq!(parse_shortcut("Strg+Alt+3"), Some((3, 51)));
        assert_eq!(parse_shortcut("Ctrl+F24"), Some((2, 135)));
        assert_eq!(parse_shortcut("F1"), None);
    }
}

#[test]
fn activity_roundtrip_and_limit_include_existing_history() {
    let mut cfg = Config::default();
    cfg.history.push("Studio · 17:00".into());
    let stamp = ("2032-04-15".to_string(), 450);
    let run = Run {
        id: 0,
        targets: vec![],
        second: 0,
        due: stamp.clone(),
        recorded: stamp.clone(),
        trigger: "onRun".into(),
        name: "Studio".into(),
        target: "Demo".into(),
        values: [None; 3],
        outcome: Outcome::Waiting,
        reason: String::new(),
    };
    let id = cfg.record(run.clone());
    let mut copy: Config = serde_json::from_slice(&serde_json::to_vec(&cfg).unwrap()).unwrap();
    assert_eq!(copy, cfg);
    let stamp = (stamp.0, u32::from(stamp.1) * 60);
    assert!(copy.finish_run(id, Outcome::Success, "", stamp.clone()));
    assert!(!copy.finish_run(id, Outcome::Failed, "writeFailed", stamp));
    cfg.interrupt_runs();
    assert_eq!(cfg.events[0].outcome, Outcome::Skipped);
    assert_eq!(cfg.events[0].reason, "interrupted");
    for _ in 0..106 {
        cfg.record(run.clone());
    }
    assert!(cfg.history.is_empty());
    assert_eq!(cfg.events.len(), 100);
    assert!(cfg.check().is_ok());
}
