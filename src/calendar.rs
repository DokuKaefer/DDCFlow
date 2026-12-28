//! Use Windows local calendar rules for future occurrences, including daylight saving.
use super::*;
use windows_sys::Win32::System::Time::*;
use workspace::Schedule;
const MINUTE: u64 = 600_000_000;
pub type Location = Option<(f64, f64)>;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day(i32);
fn stamp(t: &SYSTEMTIME) -> Option<i64> {
    let mut f = FILETIME::default();
    // SAFETY: both structures live through the synchronous conversion.
    (unsafe { SystemTimeToFileTime(t, &mut f) } != 0)
        .then_some((((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) / MINUTE) as i64)
}
impl Day {
    pub fn from(s: &str) -> Option<Self> {
        if !workspace::valid_date(s) {
            return None;
        }
        let mut v = s.split('-').map(|s| s.parse::<u16>().ok());
        let t = SYSTEMTIME {
            wYear: v.next()??,
            wMonth: v.next()??,
            wDay: v.next()??,
            ..Default::default()
        };
        Some(Self((stamp(&t)? / 1440) as i32))
    }
    pub fn add(self, n: i32) -> Self {
        Self(self.0 + n)
    }
    pub fn weekday(self) -> i32 {
        self.0.rem_euclid(7)
    }
    pub fn month_start(self) -> Self {
        self.add(1 - self.fields().wDay as i32)
    }
    pub fn shifted_month(self, shift: i32) -> Option<Self> {
        let t = self.fields();
        let months = i32::from(t.wYear) * 12 + i32::from(t.wMonth) - 1 + shift;
        let year = months.div_euclid(12);
        let month = months.rem_euclid(12) + 1;
        Self::from(&format!("{year:04}-{month:02}-01"))
    }
    pub fn month_end(self) -> Self {
        self.shifted_month(1)
            .map(|d| d.add(-1))
            .unwrap_or_else(|| self.month_start().add(30))
    }
    pub fn parts(self) -> (u16, u16, u16) {
        let t = self.fields();
        (t.wYear, t.wMonth, t.wDay)
    }
    fn fields(self) -> SYSTEMTIME {
        let n = self.0 as u64 * 1440 * MINUTE;
        let f = FILETIME {
            dwLowDateTime: n as u32,
            dwHighDateTime: (n >> 32) as u32,
        };
        let mut t = SYSTEMTIME::default();
        unsafe {
            FileTimeToSystemTime(&f, &mut t);
        }
        t
    }
    pub fn iso(self) -> String {
        let t = self.fields();
        format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay)
    }
    fn zone(self, minute: u16) -> Option<i32> {
        let local = SYSTEMTIME {
            wHour: minute / 60,
            wMinute: minute % 60,
            ..self.fields()
        };
        let mut utc = SYSTEMTIME::default();
        let mut check = SYSTEMTIME::default();
        // Round-trip so that a missing spring hour cannot become a different event.
        unsafe {
            if TzSpecificLocalTimeToSystemTime(null(), &local, &mut utc) == 0
                || SystemTimeToTzSpecificLocalTime(null(), &utc, &mut check) == 0
                || stamp(&check)? != stamp(&local)?
            {
                return None;
            }
        }
        Some((stamp(&local)? - stamp(&utc)?) as i32)
    }
    pub fn at(self, p: &Schedule, loc: Location) -> Option<u16> {
        if if p.date.is_empty() {
            p.days & (1 << self.0.rem_euclid(7)) == 0
        } else {
            self.iso() != p.date
        } {
            return None;
        }
        if p.sun == 0 {
            let at = workspace::clock_time(&p.time)?;
            self.zone(at)?;
            return Some(at);
        }
        let jan = SYSTEMTIME {
            wMonth: 1,
            wDay: 1,
            ..self.fields()
        };
        let day = (self.0 as i64 - stamp(&jan)? / 1440 + 1) as u16;
        let zone = self.zone(720)?;
        let at = workspace::solar(day, loc?, p.sun, zone)?;
        let actual_zone = self.zone(at).unwrap_or(zone);
        Some((at as i32 + actual_zone - zone + p.offset as i32).rem_euclid(1440) as u16)
    }
}

pub fn next(
    p: &Schedule,
    loc: Location,
    now: (&str, u16),
    cfg: Option<&Config>,
) -> Option<(Day, u16)> {
    let start = Day::from(now.0)?;
    let once = !p.date.is_empty();
    let mut day = if once { Day::from(&p.date)? } else { start };
    let mut skip = p.skip && p.skip_date.is_empty() && cfg.is_some();
    for _ in 0..=370 {
        let key = day.iso();
        if key.as_str() >= now.0
            && key > p.fired
            && let Some(at) = day.at(p, loc)
            && (day > start || at > now.1)
        {
            let paused = cfg.is_some_and(|c| c.paused(&key));
            if !paused && !skip && !(cfg.is_some() && p.skip && p.skip_date == key) {
                return Some((day, at));
            }
            skip = false;
        }
        if once {
            break;
        }
        if let Some(end) = cfg
            .filter(|c| c.on_vacation(&key))
            .and_then(|c| Day::from(&c.vacation[1]))
        {
            day = end;
            skip = false;
        }
        day = day.add(1);
    }
    None
}
pub fn skip_pending(p: &Schedule, loc: Location, now: (&str, u16)) -> bool {
    if !p.skip {
        return false;
    }
    if p.skip_date.is_empty() {
        return next(p, loc, now, None).is_some();
    }
    p.skip_date > p.fired
        && p.skip_date.as_str() >= now.0
        && Day::from(&p.skip_date)
            .and_then(|d| d.at(p, loc))
            .is_some_and(|t| p.skip_date.as_str() > now.0 || t > now.1)
}
pub fn show_time(p: &Schedule, cfg: &Config, now: (&str, u16)) -> Option<u16> {
    if p.sun == 0 {
        return workspace::clock_time(&p.time);
    }
    next(p, cfg.location, now, Some(cfg))
        .or_else(|| next(p, cfg.location, now, None))
        .map(|(_, m)| m)
        .or_else(|| Day::from(if p.date.is_empty() { now.0 } else { &p.date })?.at(p, cfg.location))
}
pub fn date_label(lang: &str, iso: &str) -> String {
    if !workspace::valid_date(iso) {
        return iso.to_owned();
    }
    let year = &iso[..4];
    let month = &iso[5..7];
    let day = &iso[8..];
    let short = |v: &str| v.parse::<u8>().unwrap_or_default();
    match lang {
        "de" => format!("{}.{}.{year}", short(day), short(month)),
        "en" => format!("{}/{}/{year}", short(month), short(day)),
        "fr" => format!("{day}/{month}/{year}"),
        "es" => format!("{}/{}/{year}", short(day), short(month)),
        _ => iso.to_owned(),
    }
}
pub fn label(a: &App, date: &str, day: Day, at: u16) -> String {
    let offset = day.0 - Day::from(date).map_or(0, |v| v.0);
    let when = match offset {
        0 => a.t("today").to_string(),
        1 => a.t("nextDay").to_string(),
        2..=6 => a
            .t(["mon", "tue", "wed", "thu", "fri", "sat", "sun"][day.0.rem_euclid(7) as usize])
            .to_string(),
        _ => date_label(&a.cfg.lang, &day.iso()),
    };
    format!("{} · {:02}:{:02}", when, at / 60, at % 60)
}

fn shared(a: &App, p: &Schedule, q: &Schedule) -> bool {
    let overlaps = |l: [Option<u8>; 3], r: [Option<u8>; 3]| {
        l.iter().zip(r).any(|(x, y)| x.is_some() && y.is_some())
    };
    if p.profile.is_empty() && q.profile.is_empty() {
        return overlaps(p.levels, q.levels)
            && (p.target.is_empty()
                || q.target.is_empty()
                || a.members(&p.target)
                    .iter()
                    .any(|id| a.members(&q.target).contains(id)));
    }
    let changes = |s: &Schedule| {
        a.cfg
            .profiles
            .iter()
            .find(|v| v.id == s.profile)
            .map(commands::profile_plan)
            .unwrap_or_default()
    };
    if p.profile.is_empty() || q.profile.is_empty() {
        let (value, profile) = if p.profile.is_empty() { (p, q) } else { (q, p) };
        let members = a.members(&value.target);
        return changes(profile).iter().any(|op| {
            (value.target.is_empty() || members.contains(&op.id))
                && overlaps(value.levels, op.levels)
        });
    }
    let other = changes(q);
    p.ask && q.ask
        || changes(p).iter().any(|l| {
            other.iter().any(|r| {
                l.id == r.id
                    && (l.input.is_some() && r.input.is_some() || overlaps(l.levels, r.levels))
            })
        })
}
pub fn overlaps(a: &App, p: &Schedule, q: &Schedule, loc: Location, now: (&str, u16)) -> bool {
    if !p.enabled || !q.enabled || !shared(a, p, q) {
        return false;
    }
    let Some(start) = Day::from(now.0) else {
        return false;
    };
    let specific = Day::from(&p.date).or_else(|| Day::from(&q.date));
    let anchor = specific.unwrap_or(start);
    let duration = |s: &Schedule| {
        if s.profile.is_empty() {
            s.fade as i32
        } else {
            0
        }
    };
    for d in -1..if specific.is_some() { 2 } else { 15 } {
        let day = anchor.add(d);
        let Some(left) = day.at(p, loc) else { continue };
        for shift in -1..=1 {
            let Some(right) = day.add(shift).at(q, loc) else {
                continue;
            };
            let x = left as i32;
            let y = right as i32 + 1440 * shift;
            if (day.0 - start.0) * 1440 + x.max(y) > now.1 as i32
                && x <= y + duration(q)
                && y <= x + duration(p)
            {
                return true;
            }
        }
    }
    false
}
#[test]
fn calendar_boundaries_and_daily_skip() {
    assert_eq!(Day::from("2028-02-28").unwrap().add(1).iso(), "2028-02-29");
    let p = Schedule {
        time: "08:00".into(),
        days: 31,
        skip: true,
        ..Default::default()
    };
    let when = ("2027-12-31", 7 * 60);
    assert_eq!(next(&p, None, when, None).unwrap().0.iso(), "2027-12-31");
    assert_eq!(
        next(&p, None, when, Some(&Config::default()))
            .unwrap()
            .0
            .iso(),
        "2028-01-03"
    );
}

#[test]
fn display_dates_do_not_change_storage_format() {
    for (lang, shown) in [
        ("de", "9.4.2030"),
        ("en", "4/9/2030"),
        ("fr", "09/04/2030"),
        ("es", "9/4/2030"),
    ] {
        assert_eq!(date_label(lang, "2030-04-09"), shown);
    }
    assert_eq!(date_label("de", ""), "");
}
