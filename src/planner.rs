//! Schedule editor. Changes stay in the local draft until Save.
use super::*;
use calendar::Location;
use std::sync::LazyLock;
use view::{Shape, Style::*};
use workspace::Schedule;
pub const PICKER: usize = 30;
pub const FIND: usize = 31;
const PROFILE: usize = 32;
pub const ONCE: usize = 33;
const LAT: usize = 34;
const LON: usize = 35;
const REMAINDER: usize = 40;
const DAYS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Period(u8),
    Profile(bool),
    Value(usize),
    Clock(bool),
    Hour(u16),
    Minute(u16),
    Step(i32),
    Find,
    Place(usize),
    Page(bool),
    Today(i32),
}
struct Place {
    title: String,
    lookup: String,
    alias: String,
    lat: f64,
    lon: f64,
}
fn normal(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .replace(['ä', 'á', 'à', 'â', 'ã'], "a")
        .replace(['é', 'è', 'ê', 'ë'], "e")
        .replace(['ö', 'ô', 'ó', 'ø'], "o")
        .replace(['ü', 'ú', 'û'], "u")
        .replace('ß', "ss")
        .replace('ç', "c")
        .replace("ue", "u")
        .replace("oe", "o")
        .replace("ae", "a")
}
// Public GeoNames city centres at hundredth-degree precision. Attribution
// and changes are documented in licenses/Dependencies.md.
static PLACES: LazyLock<Vec<Place>> = LazyLock::new(|| {
    include_str!("cities.tsv")
        .lines()
        .filter_map(|s| {
            let mut row = s.split('\t');
            let name = row.next()?;
            let region = row.next()?;
            let (name, alias) = match (region, name) {
                ("DE", "Munich") => ("München", name),
                ("DE", "Nuremberg") => ("Nürnberg", name),
                ("AT", "Vienna") => ("Wien", name),
                ("DE", "Köln") => (name, "Cologne"),
                ("CH", "Zürich") => (name, "Zurich"),
                ("CH", "Geneva") => ("Genève", "Genf Geneva"),
                ("CH", "Basel") => (name, "Bâle"),
                ("DE", "Aachen") => (name, "Aix-la-Chapelle"),
                _ => (name, ""),
            };
            Some(Place {
                alias: normal(alias),
                title: format!("{name} · {region}"),
                lookup: normal(name),
                lat: row.next()?.parse::<i32>().ok()? as f64 / 100.,
                lon: row.next()?.parse::<i32>().ok()? as f64 / 100.,
            })
        })
        .collect()
});
fn places(query: &str) -> Vec<usize> {
    let key = normal(query);
    let mut list = PLACES
        .iter()
        .enumerate()
        .filter(|(_, city)| city.lookup.contains(&key) || city.alias.contains(&key))
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    if !key.is_empty() {
        list.sort_by_key(|&i| {
            let city = &PLACES[i];
            (
                city.lookup != key && city.alias != key,
                !city.lookup.starts_with(&key) && !city.alias.starts_with(&key),
            )
        });
    }
    list
}
fn time(n: u16) -> String {
    format!("{:02}:{:02}", n / 60, n % 60)
}
impl App {
    pub fn begin_plan(&mut self, i: usize) {
        let p = self.cfg.plans.get(i).cloned().unwrap_or_else(|| Schedule {
            time: "08:00".into(),
            days: 31,
            enabled: true,
            ask: true,
            levels: [Some(50), None, None],
            ..Default::default()
        });
        self.put(PROFILE, u8::from(!p.profile.is_empty()));
        self.put(ONCE, u8::from(!p.date.is_empty()));
        self.put(0, p.name);
        self.put(1, p.time);
        self.put(2, self.display_date(&p.date));
        self.put(3, p.profile);
        self.put(4, p.target);
        for (k, v) in p.levels.into_iter().enumerate() {
            if let Some(n) = v {
                self.put(5 + k, n)
            }
        }
        self.put(8, u8::from(p.ask));
        self.put(9, u8::from(p.enabled));
        self.put(10, p.sun);
        self.put(11, p.offset);
        self.put(12, p.fade);
        for n in 0..7 {
            self.put(20 + n, u8::from(p.days & (1 << n) != 0));
        }
        if let Some((lat, lon)) = self.cfg.location {
            self.put(LAT, lat);
            self.put(LON, lon);
        }
    }
    fn coords(&self) -> (usize, usize) {
        if self.dialog == Some(Dialog::Location) {
            (0, 1)
        } else {
            (LAT, LON)
        }
    }
    fn position(&self) -> Location {
        let (lat, lon) = self.coords();
        let parse = |k| self.field(k).trim().replace(',', ".").parse::<f64>().ok();
        let (x, y) = (parse(lat)?, parse(lon)?);
        ((-90.0..=90.0).contains(&x) && (-180.0..=180.0).contains(&y)).then_some((x, y))
    }
    fn day_mask(&self) -> u8 {
        (0..7).fold(0, |mask, k| {
            mask | (u8::from(self.field(20 + k) == "1") << k)
        })
    }
    pub fn preview_plan(&self, i: usize) -> Check<(Schedule, Location, String)> {
        self.review_plan(i, &mut None)
    }
    fn review_plan<'a>(
        &'a self,
        i: usize,
        conflict: &mut Option<&'a str>,
    ) -> Check<(Schedule, Location, String)> {
        let f = |k| self.field(k).trim();
        let sun = f(10).parse::<i8>().map_err(|_| "planInvalid")?;
        let location = if sun != 0 {
            Some(self.position().ok_or("needLocation")?)
        } else {
            self.cfg.location
        };
        let once = f(ONCE) == "1";
        let profile = f(PROFILE) == "1";
        let mut p = Schedule {
            name: f(0).into(),
            time: if sun == 0 {
                time(workspace::clock_time(f(1)).ok_or("needTime")?)
            } else {
                time(workspace::clock_time(f(1)).unwrap_or(480))
            },
            date: if once {
                self.draft_date(2).ok_or("dateInvalid")?.iso()
            } else {
                String::new()
            },
            days: self.day_mask(),
            profile: if profile { f(3).into() } else { String::new() },
            target: if profile { String::new() } else { f(4).into() },
            ask: f(8) == "1",
            enabled: f(9) == "1",
            sun,
            offset: if sun == 0 {
                0
            } else {
                f(11).parse().map_err(|_| "planInvalid")?
            },
            fade: if profile {
                0
            } else {
                f(12).parse().map_err(|_| "planInvalid")?
            },
            ..Default::default()
        };
        if !once && p.days == 0 {
            return Err("needDays");
        }
        if once && !workspace::valid_date(&p.date) {
            return Err("needTime");
        }
        if profile && p.profile.is_empty() {
            return Err("needProfile");
        }
        if !profile {
            for (k, v) in p.levels.iter_mut().enumerate() {
                if !f(5 + k).is_empty() {
                    *v = Some(f(5 + k).parse().map_err(|_| "planInvalid")?)
                }
            }
            if p.levels.iter().all(Option::is_none) {
                return Err("needValue");
            }
        }
        if p.fade > 720
            || !(-720..=720).contains(&p.offset)
            || p.levels.iter().flatten().any(|v| *v > 100)
        {
            return Err("planInvalid");
        }
        if !self.schedule_ready(&p) {
            return Err("missingTarget");
        }
        if let Some(old) = self.cfg.plans.get(i)
            && old.date == p.date
            && old.sun == p.sun
            && (sun != 0 || old.time == p.time)
            && old.offset == p.offset
        {
            p.skip = old.skip;
            p.skip_date.clone_from(&old.skip_date);
            p.fired = old.fired.clone();
        }
        let (date, minute, ..) = today();
        let now = (date.as_str(), minute);
        let (day, at) = calendar::next(&p, location, now, None).ok_or("needTime")?;
        if let Some((_, other)) = self
            .cfg
            .plans
            .iter()
            .enumerate()
            .find(|(j, q)| *j != i && calendar::overlaps(self, &p, q, location, now))
        {
            *conflict = Some(&other.name);
            return Err("scheduleOverlap");
        }
        let next = if p.skip || !self.cfg.pause.is_empty() || !self.cfg.vacation[0].is_empty() {
            calendar::next(&p, location, now, Some(&self.cfg))
                .map(|(d, t)| calendar::label(self, &date, d, t))
                .unwrap_or_else(|| self.t("noUpcoming").into())
        } else {
            calendar::label(self, &date, day, at)
        };
        Ok((p, location, next))
    }
    pub fn plan_action(&mut self, step: Action) -> Check<()> {
        use Action::*;
        if !matches!(self.dialog, Some(Dialog::Schedule(_) | Dialog::Location)) {
            return Err("invalidChange");
        }
        let at = workspace::clock_time(self.field(1)).unwrap_or(480);
        if matches!(step, Period(_) | Clock(_) | Find | Today(_)) {
            self.calendar = None;
        }
        match step {
            Period(mask) => {
                self.put(ONCE, u8::from(mask == 0));
                if mask == 0 {
                    if self.field(2).is_empty() {
                        self.plan_action(Today(1))?;
                    }
                } else {
                    for k in 0..7 {
                        self.put(20 + k, u8::from(mask & (1 << k) != 0));
                    }
                }
            }
            Profile(on) => {
                self.put(PROFILE, u8::from(on));
                if on
                    && self.field(3).is_empty()
                    && let Some(p) = self.cfg.profiles.first()
                {
                    self.put(3, p.id.clone());
                }
                if !on && (5..8).all(|k| self.field(k).is_empty()) {
                    self.put(5, 50);
                }
            }
            Value(k) if k < 3 => self.put(
                k + 5,
                if self.field(k + 5).is_empty() {
                    "50"
                } else {
                    ""
                },
            ),
            Value(_) => return Err("invalidChange"),
            Clock(_) => self.put(
                PICKER,
                if self.field(PICKER) == "time" {
                    ""
                } else {
                    "time"
                },
            ),
            Step(n) => self.put(1, time((i32::from(at) + n).rem_euclid(1440) as u16)),
            Hour(h) => self.put(1, time(h * 60 + at % 60)),
            Minute(m) => self.put(1, time(at / 60 * 60 + m)),
            Find => {
                self.put(
                    PICKER,
                    if self.field(PICKER) == "city" {
                        ""
                    } else {
                        "city"
                    },
                );
                self.put(FIND, "");
                self.put(36, 0);
            }
            Page(forward) => {
                let first = self.field(36).parse::<usize>().unwrap_or_default();
                self.put(
                    36,
                    if forward {
                        first + 4
                    } else {
                        first.saturating_sub(4)
                    },
                );
            }
            Place(i) => {
                let place = PLACES.get(i).ok_or("needLocation")?;
                let (x, y) = self.coords();
                self.put(x, place.lat);
                self.put(y, place.lon);
                self.put(PICKER, "");
            }
            Today(delta) => {
                let day = calendar::Day::from(&today().0).ok_or("needTime")?;
                self.put(2, self.display_date(&day.add(delta).iso()));
            }
        }
        self.nav_dirty = true;
        Ok(())
    }
    pub fn plan_level(&mut self, k: usize, v: u8) -> Check<bool> {
        if !matches!(self.dialog, Some(Dialog::Schedule(_)))
            || k >= 3
            || self.field(PROFILE) == "1"
            || self.field(k + 5).is_empty()
        {
            return Ok(false);
        }
        self.put(k + 5, v.min(100));
        self.nav_dirty = true;
        Ok(true)
    }
    fn scroll_ticks(&mut self, k: usize, delta: isize) -> i32 {
        let part = self.field(REMAINDER + k).parse::<i32>().unwrap_or_default()
            + delta.clamp(-2400, 2400) as i32;
        self.put(REMAINDER + k, part % 120);
        part / 120
    }
    pub fn plan_wheel(&mut self, k: usize, delta: isize) -> Check<bool> {
        let step = self.scroll_ticks(k, delta);
        let current = self.field(k + 5).parse::<i32>().unwrap_or(0);
        self.plan_level(
            k,
            (current + step * i32::from(self.cfg.step(k))).clamp(0, 100) as u8,
        )
    }
    pub fn plan_clock(&mut self, hour: bool, delta: isize) -> Check<bool> {
        let ticks = self.scroll_ticks(3, delta);
        self.plan_action(Action::Step(ticks * if hour { 60 } else { 1 }))?;
        Ok(true)
    }
    pub fn pick_target(&self, current: &str, wheel: bool) -> Option<String> {
        let mut rows: Vec<(String, Option<String>)> = Vec::new();
        if wheel {
            rows.extend(
                [("underPointer", "pointer"), ("primaryScreen", "primary")]
                    .map(|(k, id)| (self.t(k).into(), Some(id.into()))),
            );
        }
        rows.push((self.t("allScreens").into(), Some(String::new())));
        if !self.cfg.groups.is_empty() {
            rows.push((self.t("groups").into(), None));
            rows.extend(
                self.cfg
                    .groups
                    .iter()
                    .map(|g| (g.name.clone(), Some(g.id.clone()))),
            );
        }
        rows.push((self.t("overview").into(), None));
        for j in self.order() {
            let d = &self.panels[j];
            if !d.blocked {
                rows.push((self.name(j), Some(d.id.clone())))
            }
        }
        for (id, m) in &self.cfg.devices {
            if !self.panels.iter().any(|d| d.id == *id && !d.blocked) && !m.name.is_empty() {
                rows.push((
                    format!("{} · {}", m.name, self.t("offline")),
                    Some(id.clone()),
                ));
            }
        }
        let headings = rows
            .iter()
            .enumerate()
            .filter_map(|(i, r)| r.1.is_none().then_some(i))
            .collect::<Vec<_>>();
        let marked = rows.iter().position(|v| v.1.as_deref() == Some(current));
        let labels = rows.iter().map(|v| v.0.clone()).collect::<Vec<_>>();
        let index = dropdown::decorated(
            self.hwnd,
            &labels,
            &headings,
            marked,
            dropdown::Decoration::Headings,
        )?;
        rows.get(index)?.1.clone()
    }
}

impl Scene {
    pub fn city_search(&mut self, a: &App, x: i32, mut y: i32, w: i32) -> i32 {
        let t = |k: &str| a.t(k);
        let open = a.field(PICKER) == "city";
        let current = a.position().and_then(|(lat, lon)| {
            PLACES
                .iter()
                .find(|city| (lat - city.lat).abs() < 0.00001 && (lon - city.lon).abs() < 0.00001)
        });
        let caption = current
            .map(|v| v.title.as_str())
            .unwrap_or_else(|| t("cityPick"));
        if open {
            self.entry((x, y, w - 134, 36), a, FIND, t("cityQuery"));
            self.nodes.last_mut().unwrap().cue = t("cityQuery").into();
            self.button(
                (x + w - 128, y, 36, 36),
                "",
                "chevron-left",
                Icon,
                Act::Plan(Action::Page(false)),
            )
            .name = t("previousPage").into();
            self.button(
                (x + w - 84, y, 36, 36),
                "",
                "chevron-right",
                Icon,
                Act::Plan(Action::Page(true)),
            )
            .name = t("nextPage").into();
            self.button(
                (x + w - 39, y, 36, 36),
                "",
                "x",
                Icon,
                Act::Plan(Action::Find),
            )
            .name = t("close").into();
            let ids = places(a.field(FIND));
            let start = a
                .field(36)
                .parse::<usize>()
                .unwrap_or_default()
                .min(ids.len().saturating_sub(1) / 4 * 4);
            let len = self.nodes.len();
            self.nodes[len - 3].enabled = start > 0;
            self.nodes[len - 2].enabled = start + 4 < ids.len();
            y += 42;
            if ids.is_empty() {
                self.hint((x, y, w, 34), t("cityEmpty"));
            }
            for (j, &i) in ids.iter().skip(start).take(4).enumerate() {
                let p = &PLACES[i];
                let r = (
                    x + j as i32 % 2 * (w / 2 + 3),
                    y + j as i32 / 2 * 38,
                    w / 2 - 3,
                    33,
                );
                self.button(r, &p.title, "map-pin", Plain, Act::Plan(Action::Place(i)));
            }
            y += 80;
        } else {
            self.button(
                (x, y, w, 36),
                caption,
                "map-pin",
                Plain,
                Act::Plan(Action::Find),
            )
            .name = format!("{} · {caption}", t("cityPick"));
            y += 43;
        }
        y
    }
    fn clock_picker(&mut self, a: &App, x: i32, y: i32) -> i32 {
        let c = self.colors;
        let t = |k: &str| a.t(k);
        let value = workspace::clock_time(a.field(1)).unwrap_or(480);
        self.shapes
            .push(Shape::Panel((x, y, 500, 219), c.side, c.edge, 10));
        self.glyph((x + 12, y + 7, 20, 28), "clock", c.key);
        self.words((x + 39, y + 7, 116, 28), t("clockHours"), 13, 600, c.key);
        self.entry((x + 168, y + 6, 91, 32), a, 1, t("clockTime"));
        self.button(
            (x + 372, y + 6, 116, 32),
            t("timeDone"),
            "check",
            Tab(true),
            Act::Plan(Action::Clock(false)),
        );
        for i in 0..24 {
            let r = (x + 12 + (i % 12) * 40, y + 45 + i / 12 * 34, 36, 30);
            self.button(
                r,
                format!("{i:02}"),
                "",
                Tab(value / 60 == i as u16),
                Act::Plan(Action::Hour(i as u16)),
            )
            .name = format!("{} {i:02}", t("clockHours"));
        }
        self.line(x + 12, y + 118, 476);
        self.words(
            (x + 13, y + 126, 147, 36),
            t("clockMinutes"),
            13,
            600,
            c.key,
        );
        for (i, d) in [-1, 1].into_iter().enumerate() {
            self.button(
                (x + 330 + i as i32 * 81, y + 125, 76, 32),
                if d < 0 { "− 1" } else { "+ 1" },
                "",
                Plain,
                Act::Plan(Action::Step(d)),
            )
            .name = format!("{} {d:+}", t("clockMinutes"));
        }
        for i in 0..12 {
            let m = i * 5;
            self.button(
                (x + 12 + i * 40, y + 169, 36, 32),
                format!("{m:02}"),
                "",
                Tab(value % 60 == m as u16),
                Act::Plan(Action::Minute(m as u16)),
            )
            .name = format!("{} {m:02}", t("clockMinutes"));
        }
        y + 232
    }
    pub fn schedule_editor(&mut self, a: &App, i: usize, x: i32, mut y: i32) -> i32 {
        let c = self.colors;
        let t = |k: &str| a.t(k);
        let r = x + 500;
        let solar = a.field(10) != "0";
        let profile = a.field(PROFILE) == "1";
        let once = a.field(ONCE) == "1";
        let trigger = match a.field(10) {
            "-1" => "sunrise",
            "1" => "sunset",
            _ => "clockTime",
        };
        let tw = (paint::label_width(t(trigger), 13, 500) + 50).clamp(92, 185);
        let bx = r - tw - if solar { 0 } else { 105 };
        self.words((x, y, bx - x - 78, 25), t("planName"), 13, 600, c.ink);
        self.counter(a, 0, bx - 10, y);
        self.entry((x, y + 28, bx - x - 10, 38), a, 0, t("planName"));
        self.nodes.last_mut().unwrap().cue = t("planExample").into();
        self.words((bx, y, tw, 25), t("trigger"), 13, 600, c.ink);
        self.button(
            (bx, y + 28, tw, 38),
            t(trigger),
            "",
            Drop,
            Act::Choice("trigger"),
        );
        if !solar {
            self.words((r - 95, y, 95, 25), t("clockTime"), 13, 600, c.ink);
            self.button(
                (r - 95, y + 28, 95, 38),
                a.field(1),
                "clock",
                ClockPart,
                Act::Plan(Action::Clock(false)),
            )
            .name = format!("{} · {}", t("timePick"), a.field(1));
        }
        y += 81;
        if solar {
            self.hint((x, y - 5, 500, 36), t("cityInfo"));
            y = self.city_search(a, x, y + 34, 500);
            for (j, (key, id)) in [("latitude", LAT), ("longitude", LON), ("solarOffset", 11)]
                .into_iter()
                .enumerate()
            {
                let b = x + 170 * j as i32;
                self.words((b, y, 164, 22), t(key), 13, 600, c.ink);
                self.entry((b, y + 24, 160, 36), a, id, t(key));
            }
            y += 76;
        } else if a.field(PICKER) == "time" {
            y = self.clock_picker(a, x, y);
        }
        let mask = if once { 0 } else { a.day_mask() };
        for (n, (k, m)) in [
            ("weekdays", 31),
            ("weekend", 96),
            ("everyDay", 127),
            ("onlyOnce", 0),
        ]
        .into_iter()
        .enumerate()
        {
            let xx = x + n as i32 * 126;
            self.button(
                (xx, y, 122, 30),
                t(k),
                "",
                Tab(mask == m && (m != 0 || once)),
                Act::Plan(Action::Period(m)),
            );
        }
        y += 37;
        if once {
            self.words((x, y, 76, 36), t("planDate"), 13, 600, c.ink);
            self.date_entry(a, (x + 81, y, 179, 36), 2, t("planDate"));
            for (d, k) in ["today", "nextDay"].into_iter().enumerate() {
                self.button(
                    (x + 268 + d as i32 * 119, y, 113, 36),
                    t(k),
                    "",
                    Plain,
                    Act::Plan(Action::Today(d as i32)),
                );
            }
            if a.calendar.is_some() {
                y = self.month_grid(a, x, y + 44, 500) - 35;
            }
            y += 6;
        } else {
            for (k, key) in DAYS.iter().enumerate() {
                self.button(
                    (x + 72 * k as i32, y, 68, 30),
                    t(key),
                    "",
                    Tab(a.field(20 + k) == "1"),
                    Act::Key(20 + k),
                );
            }
        }
        self.line(x, y + 42, 500);
        y += 57;
        for (j, (key, icon)) in [
            ("planProfile", "layers"),
            ("planValues", "sliders-horizontal"),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                (x + j as i32 * 252, y, 248, 36),
                t(key),
                icon,
                Tab(profile == (j == 0)),
                Act::Plan(Action::Profile(j == 0)),
            );
        }
        y += 48;
        if profile {
            self.button(
                (x, y, 500, 38),
                a.profile_label(a.field(3)),
                "",
                Drop,
                Act::Choice("planProfile"),
            )
            .enabled = !a.cfg.profiles.is_empty();
            self.words((x, y + 48, 415, 36), t("askFirst"), 13, 600, c.ink);
            self.button(
                (r - 51, y + 48, 51, 36),
                t("askFirst"),
                "",
                Toggle(a.field(8) == "1"),
                Act::Key(8),
            );
            y += 94;
            if a.field(8) != "1" {
                self.words((x, y, 500, 44), t("silentWarning"), 13, 400, c.warn);
                y += 49;
            }
        } else {
            self.words((x, y, 152, 38), t("wheelTarget"), 13, 600, c.ink);
            self.button(
                (x + 160, y, 340, 38),
                a.target_name(a.field(4)),
                "",
                Drop,
                Act::Choice("wheelTarget"),
            );
            y += 47;
            for (k, key) in LEVELS.iter().enumerate() {
                let v = a.field(k + 5).parse::<u8>().ok();
                self.button(
                    (x, y, 132, 30),
                    t(key),
                    "",
                    CheckBox(v.is_some()),
                    Act::Plan(Action::Value(k)),
                );
                self.button(
                    (x + 137, y, 301, 30),
                    t(key),
                    "",
                    Slider(v),
                    Act::PlanSlider(k),
                )
                .enabled = v.is_some();
                self.shapes.push(Shape::Level((r - 58, y, 58, 30), k, true));
                y += 30;
            }
            y += 10;
            self.words((x, y, 408, 37), t("fadeDuration"), 13, 600, c.ink);
            self.entry((r - 84, y, 84, 37), a, 12, t("fadeDuration"));
            y += 49;
        }
        let mut conflict = None;
        let preview = a.review_plan(i, &mut conflict);
        let conflict = conflict.map(|name| t("planConflict").replace("{name}", name));
        let warning = preview
            .as_ref()
            .ok()
            .and_then(|(p, _, _)| match a.plan_targets(p) {
                Err(k) => Some(k),
                Ok(result) if result.partial => Some("partialPlan"),
                _ => None,
            });
        let detail = preview
            .as_ref()
            .map(|(p, ..)| {
                if profile {
                    return a.profile_label(&p.profile);
                }
                let mut info = vec![a.target_name(&p.target)];
                for (n, v) in p.levels.iter().enumerate() {
                    if let Some(v) = v {
                        info.push(format!("{} {v} %", t(LEVELS[n])));
                    }
                }
                if p.fade > 0 {
                    info.push(t("fadeMinutes").replace("{n}", &p.fade.to_string()));
                }
                info.join(" · ")
            })
            .unwrap_or_default();
        let lines = paint::lines(&detail, 448);
        let extra = (lines.len().saturating_sub(1) as i32) * 18;
        let h = if let Some(msg) = &conflict {
            (paint::lines(msg, 448).len() as i32 * 20 + 24).max(65)
        } else if profile && preview.is_ok() {
            94
        } else {
            65
        } + extra
            + if warning.is_some() { 42 } else { 0 };
        self.shapes
            .push(Shape::Panel((x, y, 500, h), c.side, c.side, 9));
        self.glyph((x + 10, y + 6, 23, 29), "eye", c.key);
        match preview {
            Err(key) => self.words(
                (x + 38, y + 12, 450, h - 21),
                conflict.as_deref().unwrap_or(t(key)),
                13,
                500,
                c.warn,
            ),
            Ok((p, _, when)) => {
                self.words(
                    (x + 38, y + 7, 451, 27),
                    format!("{} · {}", t("planPreview"), when),
                    13,
                    600,
                    c.key,
                );
                if profile && let Some(selected) = a.cfg.profiles.iter().find(|v| v.id == p.profile)
                {
                    let targets = a
                        .order()
                        .iter()
                        .filter_map(|&j| {
                            selected
                                .inputs
                                .get(&a.panels[j].id)
                                .copied()
                                .flatten()
                                .map(|n| format!("{} → {}", a.name(j), a.port(j, n)))
                        })
                        .collect::<Vec<_>>();
                    self.hint(
                        (x + 38, y + 53 + extra, 450, 38),
                        if targets.is_empty() {
                            t("offline").into()
                        } else {
                            targets.join(" · ")
                        },
                    );
                }
                for (j, line) in lines.into_iter().enumerate() {
                    self.hint((x + 38, y + 32 + j as i32 * 18, 452, 23), line);
                }
            }
        }
        if let Some(key) = warning {
            self.words((x + 38, y + h - 45, 450, 40), t(key), 13, 500, c.warn);
        }
        y + h
    }
}
