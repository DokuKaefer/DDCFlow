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
    Run {
        id: 0,
        due,
        recorded: today(),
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
            current.push(receipt);
        }
    }
    pub fn complete_runs(&mut self, status: &str) {
        let Some(batch) = self.job_runs.pop_front() else {
            return;
        };
        let mut changed = false;
        for receipt in batch {
            let success = matches!(status, "sent" | "");
            if success && receipt.continuing {
                continue;
            }
            if !success {
                self.fading
                    .retain(|f| f.run.is_none_or(|e| e.id != receipt.id));
            }
            changed |= self.cfg.finish_run(
                receipt.id,
                if success {
                    receipt.success()
                } else {
                    Outcome::Failed
                },
                if success { "" } else { status },
                today(),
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
                    .finish_run(receipt.id, Outcome::Skipped, reason, today());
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

impl Scene {
    pub fn activity_history(&mut self, a: &App, mut y: i32) -> i32 {
        let t = |k: &str| a.t(k);
        let c = self.colors;
        let (x, w) = (self.x, self.w);
        let stamp =
            |(d, m): &(String, u16)| format!("{} · {:02}:{:02}", a.display_date(d), m / 60, m % 60);
        if a.cfg.events.is_empty() && a.cfg.history.is_empty() {
            self.panel((x, y, w, 194));
            self.shapes.push(Shape::Glyph(
                (x + w / 2 - 22, y + 26, 44, 43),
                "history",
                34,
                c.key,
            ));
            self.shapes.push(Shape::Text(
                (x + 22, y + 75, w - 44, 32),
                t("noHistory").into(),
                18,
                600,
                c.ink,
                DT_CENTER,
            ));
            self.shapes.push(Shape::Text(
                (x + 30, y + 115, w - 60, 55),
                t("historyLimit").into(),
                14,
                400,
                c.muted,
                DT_CENTER,
            ));
            return y + 208;
        }
        let start = y;
        let pos = self.shapes.len();
        let wide = w >= 740;
        for run in &a.cfg.events {
            let (icon, key, col) = match run.outcome {
                Outcome::Success => ("circle-check", "success", c.key),
                Outcome::Waiting => ("clock", "runWaiting", c.key),
                Outcome::Partial => ("circle-alert", "partial", c.warn),
                Outcome::Skipped => ("pause", "skipped", c.muted),
                Outcome::Failed => ("circle-alert", "failed", c.warn),
            };
            let left = x + if wide { 198 } else { 20 };
            let right = x + w - if wide { 212 } else { 181 };
            let middle = right - left - 18;
            let name = paint::lines(&run.name, middle - 10);
            let labels = paint::lines(&a.activity_text(run), middle - 10);
            let reason = if run.reason.is_empty() {
                vec![]
            } else {
                paint::lines(t(&run.reason), x + w - right - 30)
            };
            let height = (45
                + if wide { 0 } else { 21 }
                + 22 * name.len() as i32
                + 20 * labels.len() as i32)
                .max(55 + 20 * reason.len() as i32);
            if y > start {
                self.line(x + 20, y, w - 40);
            }
            self.hint((x + 20, y + 12, 170, 22), stamp(&run.due));
            let mut line = y + 12 + if wide { 0 } else { 21 };
            let mut rows = name.into_iter();
            self.words(
                (left, line, middle, 22),
                rows.next().unwrap_or_default(),
                14,
                600,
                c.ink,
            );
            line += 22;
            for part in rows {
                self.words((left, line, middle, 22), part, 14, 600, c.ink);
                line += 22;
            }
            for part in labels {
                self.hint((left, line, middle, 20), part);
                line += 20;
            }
            self.words(
                (left, line, middle, 20),
                format!("{} · {}", t("ranAt"), stamp(&run.recorded)),
                12,
                400,
                c.muted,
            );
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
            y += height + 11;
        }
        for item in &a.cfg.history {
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
        self.hint((x, y + 9, w, 48), t("historyLimit"));
        y + 62
    }
}
