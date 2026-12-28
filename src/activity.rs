// Copyright DokuKaefer
// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use view::{Scene, Shape};
use workspace::{Outcome, Run};

#[derive(Clone, Copy)]
pub struct Tracking {
    pub id: u64,
    pub partial: bool,
    pub continuing: bool,
}
impl Tracking {
    pub fn success(self) -> Outcome {
        if self.partial {
            Outcome::Partial
        } else {
            Outcome::Success
        }
    }
}
pub fn entry(
    due: (String, u16),
    trigger: &str,
    name: &str,
    target: String,
    values: [Option<u8>; 3],
) -> Run {
    let (date, seconds) = timestamp();
    Run {
        id: 0,
        second: (seconds % 60) as u16,
        targets: Vec::new(),
        due,
        recorded: (date, (seconds / 60) as u16),
        trigger: trigger.into(),
        name: name.chars().take(160).collect(),
        target: target.chars().take(160).collect(),
        values,
        outcome: Outcome::Waiting,
        reason: String::new(),
    }
}

impl App {
    // Every queued operation completes with exactly one Notice, even on failure.
    pub fn track(&mut self, receipt: Tracking) {
        if let Some(current) = self.job_runs.back_mut() {
            if let Some(run) = self.cfg.events.iter_mut().find(|r| r.id == receipt.id) {
                for id in &current.targets {
                    if !run.targets.contains(id) {
                        run.targets.push(id.clone());
                    }
                }
            }
            current.run = Some(receipt);
        }
    }
    pub fn complete_runs(&mut self, status: &str) {
        let Some(batch) = self.job_runs.pop_front() else {
            return;
        };
        let mut changed = false;
        if let Some(receipt) = batch.run {
            let success = matches!(status, "sent" | "");
            if success && receipt.continuing {
                return;
            }
            if !success {
                self.fading
                    .retain(|f| f.run.is_none_or(|e| e.id != receipt.id));
            }
            changed |= self.cfg.finish_run(
                receipt.id,
                if success {
                    receipt.success()
                } else if status == "profilePartial" {
                    Outcome::Partial
                } else {
                    Outcome::Failed
                },
                if success { "" } else { status },
                timestamp(),
            );
        }
        if changed && self.store.save(&self.cfg, self.real).is_err() {
            self.notify("storageWriteError", true);
        }
    }
    pub fn interrupt_fades(&mut self, ids: &[String], field: Option<usize>, reason: &str) {
        let mut changed = false;
        self.fading.retain(|f| {
            let overlaps = field.is_none_or(|k| {
                f.final_values[k].is_some()
                    && f.initial
                        .iter()
                        .any(|m| ids.contains(&m.id) && m.levels[k].is_some())
            });
            if overlaps && let Some(receipt) = f.run {
                changed |= self
                    .cfg
                    .finish_run(receipt.id, Outcome::Skipped, reason, timestamp());
            }
            !overlaps
        });
        if changed && self.store.save(&self.cfg, self.real).is_err() {
            self.notify("storageWriteError", true);
        }
    }
    pub fn record_sync(&mut self, group: &str, result: Check<Option<bool>>) {
        let error = result.err();
        if error.is_some() && error == self.sync_error {
            return;
        }
        self.sync_error = error;
        let mut entry = entry(today(), "syncRule", group, String::new(), [None; 3]);
        entry.outcome = match result {
            Ok(None) => return,
            Ok(Some(true)) => {
                entry.reason = "monitorMissing".into();
                Outcome::Partial
            }
            Ok(Some(false)) => Outcome::Success,
            Err(key) => {
                entry.reason = key.into();
                Outcome::Failed
            }
        };
        if let Some(job) = self.job_runs.front() {
            entry.targets.clone_from(&job.targets);
        }
        self.cfg.record(entry);
        if self.store.save(&self.cfg, self.real).is_err() {
            self.notify("storageWriteError", true);
        }
    }
    fn activity_text(&self, run: &Run) -> String {
        let mut labels = Vec::new();
        if !run.trigger.is_empty() {
            labels.push(self.t(&run.trigger).to_owned());
        }
        if !run.target.is_empty() {
            labels.push(run.target.clone());
        }
        for (v, key) in run.values.iter().zip(LEVELS) {
            if let Some(value) = v {
                labels.push(format!("{} {value} %", self.t(key)));
            }
        }
        labels.join(" · ")
    }
}

enum Row<'a> {
    Run(&'a Run),
    Value(usize, &'a workspace::ValueChange),
}

impl Row<'_> {
    fn time(&self) -> (&str, u32) {
        match self {
            Self::Run(r) => (
                &r.recorded.0,
                u32::from(r.recorded.1) * 60 + u32::from(r.second),
            ),
            Self::Value(_, v) => (&v.date, v.second),
        }
    }
}

impl Scene {
    fn activity_stamp(&mut self, a: &App, y: i32, row: &Row<'_>) -> i32 {
        let c = self.colors;
        let (date, at) = row.time();
        let clock = format!("{:02}:{:02}:{:02}", at / 3600, at / 60 % 60, at % 60);
        let (icon, bg, fg) = match row {
            Row::Run(_) => ("calendar-clock", c.side, c.muted),
            Row::Value(_, v) => (["sun", "contrast", "volume-2"][v.field], c.soft, c.key),
        };
        let col = self.x + if self.w >= 740 { 154 } else { 124 };
        self.words((self.x + 20, y + 13, 100, 23), clock, 14, 600, c.ink);
        self.hint((self.x + 20, y + 37, 100, 22), a.display_date(date));
        self.shapes
            .push(Shape::Panel((col, y + 19, 36, 36), bg, bg, 9));
        self.shapes
            .push(Shape::Glyph((col, y + 19, 36, 36), icon, 19, fg));
        col
    }

    fn value_row(&mut self, a: &App, y: i32, index: usize, v: &workspace::ValueChange) -> i32 {
        use workspace::ChangeSource::*;
        let (x, w, c) = (self.x, self.w, self.colors);
        let source = a.t(if v.restored {
            "changeRestore"
        } else {
            match v.source {
                Slider => "changeSlider",
                Wheel => "wheel",
                MiddleClick => "middleClick",
                Profile => "changeProfile",
                Automation => "schedules",
                Sync => "changeSync",
                Command => "changeCommand",
            }
        });
        let col = self.activity_stamp(a, y, &Row::Value(index, v));
        let right = x + w - 20;
        let span = right - col - 49 - 185;
        self.words(
            (col + 49, y + 13, span, 23),
            a.t(LEVELS[v.field]),
            14,
            600,
            c.ink,
        );
        self.hint((col + 49, y + 37, span, 22), &v.name);
        if let Some(old) = v.before {
            let button = self.button(
                (right - 176, y + 9, 83, 30),
                format!("{old} %"),
                "undo-2",
                Style::Plain,
                Act::RestoreValue(index),
            );
            button.surface = c.panel;
            button.enabled = a.restore_target(v).is_ok();
            button.name = a
                .t("restoreValueLabel")
                .replace("{field}", a.t(LEVELS[v.field]))
                .replace("{value}", &old.to_string())
                .replace("{monitor}", &a.history_name(&v.device));
        } else {
            self.shapes.push(Shape::Text(
                (right - 157, y + 12, 63, 25),
                "—".into(),
                14,
                500,
                c.muted,
                DT_RIGHT,
            ));
        }
        self.glyph((right - 87, y + 12, 19, 25), "arrow-right", c.muted);
        self.shapes.push(Shape::Text(
            (right - 64, y + 12, 64, 25),
            format!("{} %", v.after),
            16,
            600,
            c.key,
            DT_RIGHT,
        ));
        self.shapes.push(Shape::Text(
            (right - 172, y + 37, 172, 22),
            source.into(),
            13,
            400,
            c.muted,
            DT_RIGHT,
        ));
        y + 74
    }

    pub fn activity_history(&mut self, a: &App) {
        let t = |k: &str| a.t(k);
        let c = self.colors;
        let (x, w) = (self.x, self.w);
        let device = a.timeline.device.as_deref();
        let monitor = device.map_or_else(|| t("allScreens").to_string(), |id| a.history_name(id));
        let width = (w / 2).min(255);
        self.button(
            (x + w - width, self.top(), width, 36),
            &monitor,
            "",
            Style::Drop,
            Act::HistoryMonitor,
        )
        .name = t("historyMonitor").replace("{monitor}", &monitor);
        let mut y = self.tabs(
            a,
            &["allActivity", "valueChanges", "automationRuns"],
            self.row_start(),
        ) + self.gap();
        if a.tab == 1 {
            let value = t(a.timeline.field.map_or("allValues", |k| LEVELS[k]));
            self.button((x, y, 210, 35), value, "", Style::Drop, Act::HistoryField)
                .name = t("historyField").replace("{value}", value);
            if !a.cfg.changes.is_empty() {
                let clear = self.button(
                    (x + w - 215, y, 215, 35),
                    t("clearValues"),
                    "trash-2",
                    Style::Muted,
                    Act::ClearValues,
                );
                clear.enabled = a.jobs == 0 && !a.locked_save;
            }
            y += 35 + self.gap();
        }
        let mut rows = Vec::new();
        if a.tab != 2 {
            rows.extend(
                a.cfg
                    .changes
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| {
                        device.is_none_or(|id| id == v.device)
                            && a.timeline.field.is_none_or(|k| v.field == k)
                    })
                    .map(|(index, v)| Row::Value(index, v)),
            );
        }
        if a.tab != 1 {
            rows.extend(
                a.cfg
                    .events
                    .iter()
                    .filter(|run| {
                        device.is_none_or(|id| run.targets.iter().any(|target| target == id))
                    })
                    .map(Row::Run),
            );
        }
        rows.sort_by(|a, b| b.time().cmp(&a.time()));
        let older = device.is_none() && a.tab != 1;
        let limit = t(match a.tab {
            1 => "valueHistoryLimit",
            2 => "historyLimit",
            _ => "combinedHistoryLimit",
        });
        let stamp =
            |(d, m): &(String, u16)| format!("{} · {:02}:{:02}", a.display_date(d), m / 60, m % 60);
        if rows.is_empty() && (!older || a.cfg.history.is_empty()) {
            self.panel((x, y, w, 194));
            self.shapes.push(Shape::Glyph(
                (x + w / 2 - 22, y + 26, 44, 43),
                "history",
                34,
                c.key,
            ));
            self.shapes.push(Shape::Text(
                (x + 22, y + 75, w - 44, 32),
                t(if device.is_some() || a.timeline.field.is_some() {
                    "noHistoryMatch"
                } else if a.tab == 2 {
                    "noHistory"
                } else {
                    "noActivity"
                })
                .into(),
                18,
                600,
                c.ink,
                DT_CENTER,
            ));
            self.shapes.push(Shape::Text(
                (x + 30, y + 115, w - 60, 55),
                limit.into(),
                14,
                400,
                c.muted,
                DT_CENTER,
            ));
            self.bottom = y + 208;
            return;
        }
        let start = y;
        let pos = self.shapes.len();
        for row in rows {
            if y > start {
                self.line(x + 20, y, w - 40);
            }
            let run = match row {
                Row::Value(index, v) => {
                    y = self.value_row(a, y, index, v);
                    continue;
                }
                Row::Run(run) => run,
            };
            let (icon, key, col) = match run.outcome {
                Outcome::Success => ("circle-check", "success", c.key),
                Outcome::Waiting => ("clock", "runWaiting", c.key),
                Outcome::Partial => ("circle-alert", "partial", c.warn),
                Outcome::Skipped => ("pause", "skipped", c.muted),
                Outcome::Failed => ("circle-alert", "failed", c.warn),
            };
            let left = self.activity_stamp(a, y, &row) + 49;
            let right = x + w - if w >= 740 { 212 } else { 181 };
            let middle = right - left - 12;
            let reason = if run.reason.is_empty() {
                vec![]
            } else {
                paint::lines(t(&run.reason), x + w - right - 30)
            };
            let mut line = y + 13;
            for part in paint::lines(&run.name, middle - 10) {
                self.words((left, line, middle, 23), part, 14, 600, c.ink);
                line += 23;
            }
            for part in paint::lines(&a.activity_text(run), middle - 10) {
                self.hint((left, line, middle, 21), part);
                line += 21;
            }
            if run.due != run.recorded {
                let scheduled = format!("{} · {}", t("historyDue"), stamp(&run.due));
                for part in paint::lines(&scheduled, middle - 10) {
                    self.hint((left, line, middle, 20), part);
                    line += 20;
                }
            }
            let height = 74.max(line - y + 14).max(50 + 20 * reason.len() as i32);
            self.glyph((right, y + 12, 19, 23), icon, col);
            self.words(
                (right + 25, y + 12, x + w - right - 42, 23),
                t(key),
                13,
                600,
                col,
            );
            for (j, text) in reason.into_iter().enumerate() {
                self.hint(
                    (right, y + 37 + j as i32 * 20, x + w - right - 19, 20),
                    text,
                );
            }
            y += height;
        }
        for item in a.cfg.history.iter().filter(|_| older) {
            if y > start {
                self.line(x + 20, y, w - 40);
            }
            y += 11;
            for part in paint::lines(item, w - 46) {
                self.text((x + 20, y, w - 40, 22), part);
                y += 22;
            }
            y += 11;
        }
        self.shapes.insert(
            pos,
            Shape::Panel((x, start, w, y - start), c.panel, c.edge, 14),
        );
        self.hint((x, y + 9, w, 48), limit);
        self.bottom = y + 62;
    }
}
