// Copyright DokuKaefer
// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use programs::State;
use view::{Scene, Shape, Style::*};

pub const SEARCH: usize = 700;
const ROWS: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Windows,
    Background,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Filter(Filter),
    Clear,
    Refresh,
    Back,
    Choose(usize),
    Accept,
    Step(isize),
    Wheel(isize),
    Page(isize),
}

pub struct Picker {
    entries: Vec<(String, State)>,
    filter: Filter,
    cursor: usize,
    wheel: isize,
}

impl Picker {
    fn load(sandbox: bool) -> Check<Vec<(String, State)>> {
        use State::*;
        let apps = if sandbox {
            [
                ("atlas.exe", Window),
                ("demo.exe", Maximized),
                ("gallery.exe", Window),
                ("notes.exe", Window),
                ("studio.exe", Maximized),
                ("backup.exe", Background),
                ("cloud.exe", Background),
                ("demo-helper.exe", Background),
                ("service.exe", Background),
                ("studio-agent.exe", Background),
                ("sync.exe", Background),
            ]
            .into_iter()
            .map(|(name, state)| (name.to_owned(), state))
            .collect()
        } else {
            programs::snapshot().map_err(|_| "appReadError")?
        };
        let mut entries: Vec<_> = apps
            .into_iter()
            .filter(|(name, _)| {
                workspace::clean(name, workspace::PROGRAM_LIMIT) && !name.contains(['/', '\\'])
            })
            .collect();
        // Stable partition keeps the alphabetical order within both groups.
        entries.sort_by_key(|(_, state)| *state == Background);
        Ok(entries)
    }

    pub fn reset_cursor(&mut self) {
        self.cursor = 0;
        self.wheel = 0;
    }
    fn results(&self, query: &str, filter: Filter) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(i, (name, state))| {
                let visible = *state != State::Background;
                let include = match filter {
                    Filter::All => true,
                    Filter::Windows => visible,
                    Filter::Background => !visible,
                };
                (include && name.contains(&q)).then_some(i)
            })
            .collect()
    }
}

impl App {
    pub fn open_programs(&mut self) -> Check<()> {
        if !matches!(self.dialog, Some(Dialog::Rule(_))) {
            return Err("invalidChange");
        }
        let entries = Picker::load(self.store.sandbox)?;
        let selected = self.field(0).trim().to_lowercase();
        let cursor = entries
            .iter()
            .position(|(name, _)| name == &selected)
            .unwrap_or_default();
        self.program_list = Some(Picker {
            entries,
            filter: Filter::All,
            cursor,
            wheel: 0,
        });
        self.fields.remove(&SEARCH);
        self.scroll = 0;
        Ok(())
    }

    pub fn program_action(&mut self, action: Action) -> Check<()> {
        use Action::*;
        let query = self.field(SEARCH).to_owned();
        let list = self.program_list.as_mut().ok_or("invalidChange")?;
        match action {
            Back => (),
            Choose(_) | Accept => {
                let found = list.results(&query, list.filter);
                let idx = match action {
                    Choose(i) if found.contains(&i) => i,
                    Accept => {
                        let Some(i) = found.get(list.cursor) else {
                            return Ok(());
                        };
                        *i
                    }
                    _ => return Err("invalidChange"),
                };
                let name = list.entries[idx].0.clone();
                if self.field(0) != name {
                    self.put(0, name);
                    self.nav_dirty = true;
                }
            }
            Clear => {
                self.put(SEARCH, "");
                return Ok(());
            }
            Refresh => {
                list.entries = Picker::load(self.store.sandbox)?;
                list.reset_cursor();
                return Ok(());
            }
            Filter(filter) => {
                list.filter = filter;
                list.reset_cursor();
                return Ok(());
            }
            Step(_) | Page(_) | Wheel(_) => {
                let last = list.results(&query, list.filter).len().saturating_sub(1);
                list.cursor = match action {
                    Page(d) => {
                        (list.cursor / ROWS)
                            .saturating_add_signed(d)
                            .min(last / ROWS)
                            * ROWS
                    }
                    Step(d) => list.cursor.saturating_add_signed(d).min(last),
                    Wheel(delta) => {
                        list.wheel -= delta;
                        let lines = list.wheel / 120;
                        list.wheel %= 120;
                        list.cursor.saturating_add_signed(lines).min(last)
                    }
                    _ => unreachable!(),
                };
                return Ok(());
            }
        }
        self.fields.remove(&SEARCH);
        self.program_list = None;
        self.scroll = 0;
        Ok(())
    }
}

impl Scene {
    pub fn program_dialog(&mut self, a: &App, list: &Picker) {
        use self::Filter as By;
        use Action::*;
        let t = |k: &str| a.t(k);
        let c = self.colors;
        let width = (self.w - 32).min(598);
        let pitch = ((self.h - 261) / ROWS as i32).clamp(34, 48);
        let height = 227 + pitch * ROWS as i32;
        let left = (self.w - width) / 2;
        let top = ((self.h - height) / 2).max(12);
        let x = left + 24;
        let w = width - 48;
        let right = x + w;
        self.bottom = top + height;
        self.panel((left, top, width, height));
        self.words((x, top + 15, w - 42, 36), t("programList"), 19, 650, c.ink);
        self.button(
            (right - 34, top + 15, 34, 34),
            "",
            "x",
            Icon,
            Act::Programs(Back),
        )
        .name = t("back").into();

        let y = top + 64;
        let query = a.field(SEARCH);
        self.shapes
            .push(Shape::Panel((x, y, w - 47, 39), c.side, c.edge, 8));
        self.glyph((x + 10, y, 20, 39), "search", c.muted);
        let search = self.button(
            (x + 39, y + 8, w - 125, 23),
            query,
            "",
            Edit,
            Act::Field(SEARCH),
        );
        search.name = t("programSearch").into();
        search.cue = search.name.clone();
        self.button(
            (right - 39, y, 39, 39),
            "",
            "refresh-cw",
            Plain,
            Act::Programs(Refresh),
        )
        .name = t("refresh").into();
        if !query.is_empty() {
            self.button(
                (right - 82, y + 4, 30, 31),
                "",
                "x",
                Icon,
                Act::Programs(Clear),
            )
            .name = t("programClear").into();
        }

        let offset = w / 3;
        let all = list.results(query, By::All);
        let windows = all
            .iter()
            .take_while(|&&i| list.entries[i].1 != State::Background)
            .count();
        let total = all.len();
        let found = match list.filter {
            By::All => &all[..],
            By::Windows => &all[..windows],
            By::Background => &all[windows..],
        };
        for (i, (filter, key, count)) in [
            (By::All, "programAll", total),
            (By::Windows, "programWindows", windows),
            (By::Background, "programBackground", total - windows),
        ]
        .into_iter()
        .enumerate()
        {
            let bounds = (x + i as i32 * offset, y + 52, offset - 4, 33);
            self.button(
                bounds,
                format!("{} · {count}", t(key)),
                "",
                Tab(list.filter == filter),
                Act::Programs(Filter(filter)),
            );
        }

        let first = list.cursor / ROWS * ROWS;
        let end = (first + ROWS).min(found.len());
        let y = y + 97;
        if found.is_empty() {
            let center = y + pitch * ROWS as i32 / 2;
            self.shapes
                .push(Shape::Glyph((x, center - 57, w, 33), "search", 28, c.muted));
            self.shapes.push(Shape::Text(
                (x, center - 17, w, 30),
                t("programEmpty").into(),
                15,
                600,
                c.ink,
                DT_CENTER,
            ));
            self.shapes.push(Shape::Text(
                (x, center + 12, w, 36),
                t("programTry").into(),
                13,
                400,
                c.muted,
                DT_CENTER,
            ));
        } else {
            for (row, &i) in found.iter().skip(first).take(ROWS).enumerate() {
                let (name, state) = &list.entries[i];
                let (icon, status) = match state {
                    State::Window => ("app-window", "programWindow"),
                    State::Maximized => ("monitor", "programMax"),
                    State::Background => ("layers", "programBackground"),
                };
                let yy = y + row as i32 * pitch;
                let active = first + row == list.cursor;
                if row > 0 && !active && list.cursor + 1 != first + row {
                    self.line(x + 10, yy - 2, w - 20);
                }
                let n = self.button(
                    (x, yy, w, pitch - 3),
                    name,
                    icon,
                    Program(active),
                    Act::Programs(Choose(i)),
                );
                n.cue = t(status).into();
                n.name = format!("{name} · {}", t(status));
            }
        }
        let y = self.bottom - 53;
        self.line(x, y - 11, w);
        self.button(
            (x, y, 107, 35),
            t("back"),
            "chevron-left",
            Plain,
            Act::Programs(Back),
        );
        if found.len() <= ROWS {
            return;
        }
        self.button(
            (right - 130, y, 35, 35),
            "",
            "chevron-left",
            Icon,
            Act::Programs(Page(-1)),
        )
        .name = t("programPrev").into();
        self.nodes.last_mut().unwrap().enabled = first > 0;
        let page = format!("{}/{}", first / ROWS + 1, found.len().div_ceil(ROWS));
        self.shapes.push(Shape::Text(
            (right - 95, y, 60, 35),
            page,
            13,
            500,
            c.muted,
            DT_CENTER,
        ));
        self.button(
            (right - 35, y, 35, 35),
            "",
            "chevron-right",
            Icon,
            Act::Programs(Page(1)),
        )
        .name = t("programNext").into();
        self.nodes.last_mut().unwrap().enabled = end < found.len();
        self.shapes.push(Shape::Text(
            (x + 110, y, w - 244, 35),
            format!("{}–{} / {}", first + 1, end, found.len()),
            13,
            500,
            c.muted,
            DT_CENTER,
        ));
    }
}
