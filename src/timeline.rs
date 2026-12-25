//! Value history follows confirmed worker replies, never reconstructions from scans.
use super::*;
use engine::{Delta, Job};
use std::time::{Duration, Instant};
use workspace::{ChangeSource, ValueChange};

const QUIET: Duration = Duration::from_millis(1500);
pub const TIMER: usize = 3;

pub struct Receipt {
    pub targets: Vec<String>,
    pub run: Option<activity::Tracking>,
    source: ChangeSource,
    wheel_field: Option<usize>,
    sent: Instant,
}

impl Receipt {
    pub fn new(job: &Job) -> Self {
        let (targets, source, wheel_field) = match job {
            Job::Adjust(ids, field, _, None) => (ids.clone(), ChangeSource::Wheel, Some(*field)),
            Job::Adjust(ids, _, _, Some(_)) => (ids.clone(), ChangeSource::MiddleClick, None),
            Job::Sync { targets, .. } => (targets.clone(), ChangeSource::Sync, None),
            Job::Apply(ops) => (
                ops.iter().map(|op| op.id.clone()).collect(),
                ChangeSource::Profile,
                None,
            ),
            _ => (vec![], ChangeSource::Command, None),
        };
        Self {
            targets,
            source,
            wheel_field,
            sent: Instant::now(),
            run: None,
        }
    }
}

struct Pending {
    entry: ValueChange,
    due: Instant,
}

#[derive(Default)]
pub struct History {
    pub device: Option<String>,
    pub field: Option<usize>,
    pending: Vec<Pending>,
    dirty: bool,
}

impl History {
    fn commit(&mut self, cfg: &mut Config, entry: ValueChange) {
        if entry.before != Some(entry.after) {
            cfg.record_change(entry);
            self.dirty = true;
        }
    }

    fn accept(&mut self, cfg: &mut Config, mut entry: ValueChange, sent: Instant) {
        if let Some(i) = self
            .pending
            .iter()
            .position(|p| p.entry.same_control(&entry))
        {
            let previous = self.pending.remove(i);
            if entry.source == ChangeSource::Wheel
                && sent < previous.due
                && entry.before == Some(previous.entry.after)
            {
                entry.before = previous.entry.before;
            } else {
                self.commit(cfg, previous.entry);
            }
        }
        if entry.source == ChangeSource::Wheel {
            self.pending.push(Pending {
                entry,
                due: sent + QUIET,
            });
        } else {
            self.commit(cfg, entry);
        }
    }
}

impl App {
    pub fn mark_source(&mut self, source: ChangeSource) {
        if let Some(job) = self.job_runs.back_mut() {
            job.source = source;
        }
    }

    pub fn record_values(&mut self, deltas: Vec<Delta>) {
        let Some(job) = self.job_runs.front() else {
            return;
        };
        let (date, second) = timestamp();
        for delta in deltas {
            let Some(i) = self.panels.iter().position(|d| d.id == delta.id) else {
                continue;
            };
            let entry = ValueChange {
                date: date.clone(),
                second,
                name: self.name(i).chars().take(workspace::NAME_LIMIT).collect(),
                device: delta.id,
                field: delta.field,
                before: delta.before,
                after: delta.after,
                source: if job.run.is_some() {
                    ChangeSource::Automation
                } else {
                    job.source
                },
                run: job.run.map(|r| r.id),
            };
            self.timeline.accept(&mut self.cfg, entry, job.sent);
        }
    }

    pub fn flush_values(&mut self, force: bool) -> bool {
        self.flush_values_at(Instant::now(), force)
    }

    fn flush_values_at(&mut self, now: Instant, force: bool) -> bool {
        let mut next = None;
        for pending in std::mem::take(&mut self.timeline.pending) {
            // A slow device can still be processing a scroll step from the
            // same burst. Its final Notice will arm the timer again.
            let waiting = self.job_runs.iter().any(|job| {
                job.wheel_field == Some(pending.entry.field)
                    && job.sent < pending.due
                    && job.targets.contains(&pending.entry.device)
            });
            if force || (!waiting && now >= pending.due) {
                self.timeline.commit(&mut self.cfg, pending.entry);
            } else {
                if !waiting {
                    next = Some(next.unwrap_or(pending.due).min(pending.due));
                }
                self.timeline.pending.push(pending);
            }
        }
        if !self.hwnd.is_null() {
            // SAFETY: the main window owns this timer. No callback outlives it.
            unsafe {
                KillTimer(self.hwnd, TIMER);
                if let Some(due) = next {
                    let delay = due.saturating_duration_since(now).as_millis().max(1) as u32;
                    if SetTimer(self.hwnd, TIMER, delay, None) == 0 {
                        return self.flush_values_at(now, true);
                    }
                }
            }
        }
        let changed = std::mem::take(&mut self.timeline.dirty);
        if changed && !self.locked_save && self.store.save(&self.cfg, self.real).is_err() {
            self.notify("storageWriteError", true);
        }
        changed
    }
}

impl App {
    pub fn history_name(&self, id: &str) -> String {
        if let Some(i) = self.panels.iter().position(|m| m.id == id) {
            return self.name(i);
        }
        self.cfg
            .changes
            .iter()
            .find(|c| c.device == id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| self.t("unknown").into())
    }

    pub fn pick_history_monitor(&mut self) {
        let mut ids: Vec<_> = self
            .order()
            .into_iter()
            .map(|i| self.panels[i].id.clone())
            .collect();
        for change in &self.cfg.changes {
            if !ids.contains(&change.device) {
                ids.push(change.device.clone());
            }
        }
        let mut names = vec![self.t("allScreens").to_string()];
        names.extend(ids.iter().map(|id| self.history_name(id)));
        if let Some(i) = menu(self.hwnd, &names) {
            self.timeline.device = i.checked_sub(1).map(|j| ids[j].clone());
            self.scroll = 0;
        }
    }

    pub fn pick_history_field(&mut self) {
        let mut options = vec![self.t("allValues").to_string()];
        options.extend(LEVELS.map(|key| self.t(key).to_string()));
        if let Some(i) = menu(self.hwnd, &options) {
            self.timeline.field = i.checked_sub(1);
            self.scroll = 0;
        }
    }

    pub fn clear_values(&mut self) -> Check<()> {
        if self.jobs != 0 {
            return Err("busyError");
        }
        if self.confirm(self.t("clearValues"), self.t("clearValuesHint")) {
            let mut cfg = self.cfg.clone();
            cfg.changes.clear();
            self.persist(cfg)?;
            self.timeline = History::default();
            self.scroll = 0;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn delta(device: &str, field: usize, before: u8, after: u8) -> ValueChange {
        ValueChange {
            date: "2031-02-20".into(),
            second: 36001,
            device: device.into(),
            name: "Studio".into(),
            field,
            before: Some(before),
            after,
            source: ChangeSource::Wheel,
            run: None,
        }
    }

    #[test]
    fn delay_is_per_monitor_and_field_and_restarts_at_last_step() {
        let mut a = App::new(null_mut(), true);
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        for (ms, d) in [
            (0, delta("demo-1", 0, 50, 55)),
            (100, delta("demo-2", 0, 60, 65)),
            (200, delta("demo-1", 1, 70, 75)),
            (1200, delta("demo-1", 0, 55, 65)),
        ] {
            a.timeline.accept(&mut a.cfg, d, at(ms));
        }
        assert!(!a.flush_values_at(at(1599), false));
        assert!(a.flush_values_at(at(1600), false));
        assert_eq!(a.cfg.changes, [delta("demo-2", 0, 60, 65)]);
        assert!(a.flush_values_at(at(1700), false));
        assert!(!a.flush_values_at(at(2699), false));
        assert!(a.flush_values_at(at(2700), false));
        assert_eq!(a.cfg.changes.len(), 3);
        assert_eq!(a.cfg.changes[0], delta("demo-1", 0, 50, 65));
    }

    #[test]
    fn close_flushes_confirmed_steps_and_returning_to_origin_leaves_no_entry() {
        let mut a = App::new(null_mut(), true);
        let start = Instant::now();
        a.timeline
            .accept(&mut a.cfg, delta("demo-1", 0, 50, 55), start);
        a.timeline
            .accept(&mut a.cfg, delta("demo-1", 0, 55, 50), start);
        assert!(!a.flush_values(true));
        assert!(a.cfg.changes.is_empty());
        a.timeline
            .accept(&mut a.cfg, delta("demo-1", 0, 50, 55), start);
        a.timeline
            .accept(&mut a.cfg, delta("demo-1", 0, 55, 60), start + QUIET);
        assert!(a.flush_values(true));
        assert_eq!(a.cfg.changes.len(), 2);
        assert_eq!(a.cfg.changes[0].before, Some(55));
    }

    #[test]
    fn outstanding_scroll_replies_cannot_split_a_burst_or_invent_a_success() {
        let mut a = App::new(null_mut(), true);
        let start = Instant::now();
        a.timeline
            .accept(&mut a.cfg, delta("demo-1", 0, 50, 55), start);
        let mut job = Receipt::new(&Job::Adjust(vec!["demo-1".into()], 0, 5, None));
        job.sent = start + Duration::from_millis(100);
        a.job_runs.push_back(job);
        assert!(!a.flush_values_at(start + QUIET, false));
        a.complete_runs("writeFailed");
        assert!(a.flush_values_at(start + QUIET, false));
        assert_eq!(a.cfg.changes, [delta("demo-1", 0, 50, 55)]);
    }

    #[test]
    fn change_limit_keeps_automation_and_survives_reload() {
        let mut cfg = Config::demo();
        cfg.history.push("Studio".into());
        for i in 0..110 {
            let mut item = delta("demo-2", 2, 30, 40);
            item.second = i;
            cfg.record_change(item);
        }
        let bytes = serde_json::to_vec(&cfg).unwrap();
        let copy: Config = serde_json::from_slice(&bytes).unwrap();
        copy.check().unwrap();
        assert_eq!(copy.changes.len(), 100);
        assert_eq!(copy.changes[0].second, 109);
        assert_eq!(copy.changes[99].second, 10);
        assert_eq!(copy.history, ["Studio"]);
        cfg.changes[0].field = 3;
        assert!(cfg.check().is_err());
        let old: Config = serde_json::from_str("{}").unwrap();
        assert!(old.changes.is_empty());
    }

    #[test]
    fn fade_updates_one_record_per_control() {
        let mut cfg = Config::demo();
        for change in [
            delta("demo-1", 0, 25, 30),
            delta("demo-2", 0, 20, 30),
            delta("demo-1", 0, 30, 35),
        ] {
            cfg.record_change(ValueChange {
                run: Some(1),
                source: ChangeSource::Automation,
                ..change
            });
        }
        assert_eq!(cfg.changes.len(), 2);
        assert_eq!(cfg.changes[0].before, Some(25));
        assert_eq!(cfg.changes[0].after, 35);
    }
}
