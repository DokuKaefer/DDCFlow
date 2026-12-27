//! Calendar navigation is local to the editor. Only Save commits the range.
use super::*;
use calendar::Day;
use view::{Shape, Style::*};

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];
const WEEK: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Open(usize),
    Move(i32),
    MonthList,
    Month(u16),
    Choose(Day),
    WholeMonth,
    Today,
    Clear,
}
#[derive(Clone, Copy)]
pub struct Cursor {
    pub field: usize,
    pub month: Day,
    pub overview: bool,
    wheel: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub edge: bool,
    pub inside: bool,
    pub today: bool,
    pub outside: bool,
}

fn local_date(lang: &str, day: Day) -> String {
    let (year, month, date) = day.parts();
    match lang {
        "de" => format!("{date:02}.{month:02}.{year}"),
        "fr" | "es" => format!("{date:02}/{month:02}/{year}"),
        "en" => format!("{month:02}/{date:02}/{year}"),
        _ => day.iso(),
    }
}
pub fn parse(lang: &str, s: &str) -> Option<Day> {
    let s = s.trim();
    if let Some(day) = Day::from(s) {
        return Some(day);
    }
    let mut parts = s.split(if lang == "de" { '.' } else { '/' });
    let first = parts.next()?;
    let second = parts.next()?;
    let year = parts.next()?;
    if parts.next().is_some()
        || first.len() > 2
        || second.len() > 2
        || year.len() != 4
        || ![first, second, year]
            .iter()
            .all(|v| v.bytes().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    let (m, d) = if lang == "en" {
        (first, second)
    } else {
        (second, first)
    };
    Day::from(&format!(
        "{year}-{:02}-{:02}",
        m.parse::<u8>().ok()?,
        d.parse::<u8>().ok()?
    ))
}
impl App {
    pub fn display_date(&self, iso: &str) -> String {
        Day::from(iso)
            .map(|d| local_date(&self.cfg.lang, d))
            .unwrap_or_default()
    }
    pub fn draft_date(&self, field: usize) -> Option<Day> {
        parse(&self.cfg.lang, self.field(field))
    }
    pub fn vacation_dates(&self) -> Check<[String; 2]> {
        let start = self.draft_date(0).ok_or("dateInvalid")?;
        let end = self.draft_date(1).ok_or("dateInvalid")?;
        if end < start {
            return Err("dateOrder");
        }
        if end.iso() < today().0 {
            return Err("datePast");
        }
        Ok([start.iso(), end.iso()])
    }
    pub fn begin_vacation(&mut self) {
        let now = today().0;
        let range = &self.cfg.vacation;
        let start = Day::from(&range[0]).filter(|_| range[1] >= now && range[0] <= range[1]);
        let end = Day::from(&range[1]);
        let Some(now) = Day::from(&now) else { return };
        let (start, end) = start.zip(end).unwrap_or((now, now.add(6)));
        self.put(0, local_date(&self.cfg.lang, start));
        self.put(1, local_date(&self.cfg.lang, end));
        self.calendar = Some(Cursor {
            field: 0,
            month: start.month_start(),
            overview: false,
            wheel: 0,
        });
    }
    pub fn date_field(&self, field: usize) -> bool {
        match self.dialog {
            Some(Dialog::Vacation) => field < 2,
            Some(Dialog::Schedule(_)) => field == 2 && self.field(planner::ONCE) == "1",
            _ => false,
        }
    }
    pub fn focus_date(&mut self, field: usize) {
        if !self.date_field(field) {
            return;
        }
        if let Some(month) = self
            .draft_date(field)
            .or_else(|| self.calendar.map(|c| c.month))
            .or_else(|| Day::from(&today().0))
        {
            self.calendar = Some(Cursor {
                field,
                month: month.month_start(),
                overview: false,
                wheel: 0,
            });
            if field == 2 {
                self.put(planner::PICKER, "");
            }
        }
    }
    pub fn calendar_turn(&mut self, delta: i32) -> Check<bool> {
        let Some(cur) = &mut self.calendar else {
            return Ok(false);
        };
        cur.wheel -= delta;
        let steps = cur.wheel / 120;
        cur.wheel %= 120;
        if steps == 0 {
            return Ok(false);
        }
        self.date_action(Action::Move(steps))?;
        Ok(true)
    }
    pub fn date_action(&mut self, act: Action) -> Check<()> {
        use Action::*;
        let vacation = self.dialog == Some(Dialog::Vacation);
        if let Open(n) = act {
            if !self.date_field(n) {
                return Err("invalidChange");
            }
            if n == 2 && self.calendar.is_some() {
                self.calendar = None;
            } else {
                self.focus_date(n);
            }
            return Ok(());
        }
        let mut cur = self
            .calendar
            .filter(|c| self.date_field(c.field))
            .ok_or("invalidChange")?;
        let now = Day::from(&today().0).ok_or("dateInvalid")?;
        match act {
            Move(n) => {
                if let Some(next) = cur
                    .month
                    .shifted_month(if cur.overview { n * 12 } else { n })
                {
                    cur.month = next;
                }
            }
            MonthList => cur.overview = !cur.overview,
            Month(month) if (1..=12).contains(&month) => {
                cur.month = cur
                    .month
                    .shifted_month(i32::from(month) - i32::from(cur.month.parts().1))
                    .ok_or("dateInvalid")?;
                cur.overview = false;
            }
            WholeMonth if vacation => {
                if cur.month.month_end() < now {
                    return Err("datePast");
                }
                self.put(0, local_date(&self.cfg.lang, cur.month));
                self.put(1, local_date(&self.cfg.lang, cur.month.month_end()));
                self.nav_dirty = true;
                cur.field = 0;
                cur.overview = false;
            }
            Choose(_) | Today => {
                let d = if let Choose(day) = act { day } else { now };
                if Day::from(&d.iso()).is_none() {
                    return Err("dateInvalid");
                }
                if cur.field == 1 {
                    if d < now {
                        return Err("datePast");
                    }
                    if self.draft_date(0).is_some_and(|from| d < from) {
                        return Err("dateOrder");
                    }
                }
                if cur.field == 2 && d < now {
                    return Err("datePast");
                }
                self.put(cur.field, local_date(&self.cfg.lang, d));
                self.nav_dirty = true;
                if !vacation {
                    self.calendar = None;
                    return Ok(());
                }
                if cur.field == 0 && self.draft_date(1).is_none_or(|end| end < d) {
                    self.put(1, local_date(&self.cfg.lang, d));
                }
                cur.field = 1 - cur.field;
                cur.month = d.month_start();
                cur.overview = false;
            }
            Clear if vacation => {
                let mut cfg = self.cfg.clone();
                cfg.vacation = Default::default();
                self.persist(cfg)?;
                self.reset();
                return Ok(());
            }
            _ => return Err("invalidChange"),
        }
        self.calendar = Some(cur);
        Ok(())
    }
}
impl Scene {
    pub fn date_entry(&mut self, a: &App, b: view::Rect, field: usize, label: &str) {
        let (x, y, w, h) = b;
        let c = self.colors;
        let on = a.calendar.is_some_and(|v| v.field == field);
        let edge = if on { c.key } else { c.edge };
        self.shapes.push(Shape::Panel(b, c.panel, edge, 8));
        let input = self.button(
            (x + 11, y + 7, w - 55, h - 14),
            a.field(field),
            "",
            Edit,
            Act::Field(field),
        );
        input.name = label.into();
        input.cue = a.t("dateExample").into();
        self.button(
            (x + w - 37, y + 3, 33, h - 6),
            "",
            "calendar-days",
            if on { Flat } else { Icon },
            Act::Date(Action::Open(field)),
        )
        .name = format!("{} · {}", a.t("calendarPick"), label);
    }
    pub fn vacation_editor(&mut self, a: &App, x: i32, mut y: i32, w: i32) -> i32 {
        let c = self.colors;
        let t = |k: &str| a.t(k);
        self.hint((x, y - 4, w, 43), t("vacationHint"));
        y += 49;
        let width = (w - 14) / 2;
        for (i, key) in ["startDate", "endDate"].iter().enumerate() {
            let bx = x + i as i32 * (width + 14);
            let active = a.calendar.is_some_and(|cur| cur.field == i);
            self.words(
                (bx, y, width, 21),
                t(key),
                13,
                600,
                if active { c.key } else { c.ink },
            );
            self.date_entry(a, (bx, y + 25, width, 38), i, t(key));
        }
        y += 76;
        y = self.month_grid(a, x, y, w);
        let valid = a.vacation_dates();
        let ok = valid.is_ok();
        let msg = match valid {
            Ok([_, end]) => {
                if let Some(next) = Day::from(&end)
                    .map(|d| d.add(1))
                    .filter(|d| d.parts().0 <= 9999)
                {
                    t("resumeDate").replace("{date}", &local_date(&a.cfg.lang, next))
                } else {
                    t("vacation").into()
                }
            }
            Err(k) => t(k).to_string(),
        };
        self.glyph(
            (x, y + 6, 21, 30),
            if ok {
                "calendar-check"
            } else {
                "triangle-alert"
            },
            if ok { c.key } else { c.warn },
        );
        self.words(
            (x + 29, y + 5, w - 29, 34),
            msg,
            13,
            500,
            if ok { c.muted } else { c.warn },
        );
        y + 39
    }

    pub fn month_grid(&mut self, a: &App, x: i32, y: i32, w: i32) -> i32 {
        use Action::*;
        let Some(cur) = a.calendar else { return y };
        let now = Day::from(&today().0);
        let c = self.colors;
        let t = |k: &str| a.t(k);
        let vacation = cur.field < 2;
        let (year, month, _) = cur.month.parts();
        let start = if vacation {
            a.draft_date(0)
        } else {
            a.draft_date(2)
        };
        let end = if vacation { a.draft_date(1) } else { start };
        let height = 317;
        self.calendar_area = Some((x, y, w, height));
        self.shapes
            .push(Shape::Panel((x, y, w, height), c.side, c.edge, 10));
        let title = if cur.overview {
            year.to_string()
        } else {
            format!("{} {}", t(MONTHS[month as usize - 1]), year)
        };
        self.button(
            (x + 55, y + 7, w - 110, 33),
            title,
            if cur.overview {
                "chevron-up"
            } else {
                "chevron-down"
            },
            Flat,
            Act::Date(MonthList),
        );
        for (dir, xx, icon, prev, next) in [
            (-1, x + 10, "chevron-left", "prevMonth", "prevYear"),
            (1, x + w - 44, "chevron-right", "nextMonth", "nextYear"),
        ] {
            let arrow = self.button((xx, y + 7, 34, 32), "", icon, Icon, Act::Date(Move(dir)));
            arrow.name = t(if cur.overview { next } else { prev }).into();
            arrow.enabled = cur
                .month
                .shifted_month(if cur.overview { dir * 12 } else { dir })
                .is_some();
        }
        let left = x + 12;
        let span = w - 24;
        if cur.overview {
            for (i, key) in MONTHS.into_iter().enumerate() {
                let bx = left + (i as i32 % 3) * span / 3;
                let by = y + 53 + (i as i32 / 3) * 53;
                let n = i as u16 + 1;
                self.button(
                    (bx + 3, by, span / 3 - 6, 43),
                    t(key),
                    "",
                    Tab(n == month),
                    Act::Date(Month(n)),
                )
                .name = format!("{} {year}", t(key));
            }
        } else {
            for (i, key) in WEEK.into_iter().enumerate() {
                let col = i as i32;
                self.shapes.push(Shape::Text(
                    (left + col * span / 7, y + 44, span / 7, 23),
                    t(key).into(),
                    12,
                    600,
                    c.muted,
                    DT_CENTER,
                ));
            }
            let first = cur.month.add(-cur.month.weekday());
            for i in 0..42 {
                let date = first.add(i);
                let (yr, m, d) = date.parts();
                if !(1970..=9999).contains(&yr) {
                    continue;
                }
                let edge = start == Some(date) || end == Some(date);
                let inside = start
                    .zip(end)
                    .is_some_and(|(lo, hi)| lo < date && date < hi);
                let cell = Cell {
                    edge,
                    inside,
                    today: now == Some(date),
                    outside: m != month,
                };
                let col = i % 7;
                let bx = left + col * span / 7;
                let by = y + 70 + (i / 7) * 32;
                let b = self.button(
                    (bx, by, left + (col + 1) * span / 7 - bx, 32),
                    d.to_string(),
                    "",
                    Style::DayTile(cell),
                    Act::Date(Choose(date)),
                );
                b.name = format!(
                    "{} · {}",
                    t(WEEK[col as usize]),
                    local_date(&a.cfg.lang, date)
                );
                b.enabled = (cur.field == 0 || Some(date) >= now)
                    && (cur.field != 1 || Some(date) >= start);
            }
        }
        self.line(left, y + 266, span);
        self.button(
            (left, y + 274, 104, 34),
            t("today"),
            "",
            Flat,
            Act::Date(Today),
        )
        .enabled = cur.field != 1 || start <= now;
        if vacation {
            self.button(
                (x + w - 193, y + 274, 181, 34),
                t("wholeMonth"),
                "calendar-range",
                Flat,
                Act::Date(WholeMonth),
            )
            .enabled = Some(cur.month.month_end()) >= now;
        } else {
            self.button(
                (x + w - 147, y + 274, 135, 34),
                t("close"),
                "x",
                Flat,
                Act::Date(Open(2)),
            );
        }
        y + height
    }
}
