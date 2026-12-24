use super::*;
use commands::Update;
use std::time::Instant;

fn due(p: &workspace::Schedule, date: &str, minute: u16, location: calendar::Location) -> bool {
    p.enabled
        && p.fired.as_str() < date
        && calendar::Day::from(date).and_then(|d| d.at(p, location)) == Some(minute)
}
pub struct PlanTargets {
    pub changes: Vec<Update>,
    pub partial: bool,
}
impl App {
    pub fn schedule_ready(&self, p: &workspace::Schedule) -> bool {
        if !p.profile.is_empty() {
            return self.cfg.profiles.iter().any(|v| v.id == p.profile);
        }
        p.target.is_empty()
            || self.cfg.groups.iter().any(|g| g.id == p.target)
            || self.cfg.devices.contains_key(&p.target)
            || self.panels.iter().any(|m| m.id == p.target)
    }
    pub fn upcoming(&self) -> Option<(usize, String)> {
        let (date, time, ..) = today();
        if self.cfg.vacation[0] <= date && date <= self.cfg.vacation[1] {
            return Some((usize::MAX, self.t("vacation").into()));
        }
        if self.cfg.pause == date {
            return Some((usize::MAX, self.t("pausedToday").into()));
        }
        self.cfg
            .plans
            .iter()
            .enumerate()
            .filter(|(_, p)| p.enabled && self.schedule_ready(p))
            .filter_map(|(i, p)| {
                let (day, at) =
                    calendar::next(p, self.cfg.location, (&date, time), Some(&self.cfg))?;
                Some((
                    (day, at),
                    i,
                    format!("{} · {}", calendar::label(self, &date, day, at), p.name),
                ))
            })
            .min_by_key(|v| v.0)
            .map(|(_, i, v)| (i, v))
    }
    pub fn start(&mut self) {
        if self.real {
            if let Err(k) = self.send(engine::Job::startup(&self.cfg)) {
                self.notify(k, true)
            }
            return;
        }
        self.finish_start();
    }
    pub fn finish_start(&mut self) {
        self.keys();
        self.update_api();
        if unsafe { IsWindowVisible(self.hwnd) != 0 } {
            self.acknowledge_update();
        }
        let args = std::mem::take(&mut self.start_args);
        if let Err(k) = self.cli(&args) {
            self.notify(k, true);
        }
        if self.run_login
            && self.can_automate()
            && !self.cfg.login.is_empty()
            && let Err(k) = self.activate(&self.cfg.login.clone())
        {
            self.notify(k, true);
        }
    }
    pub fn acknowledge_update(&mut self) {
        if self.offline()
            || self.read_only_start
            || self.tester.is_some()
            || self.store.sandbox
            || self.dialog.is_some()
            || self.nav_dirty
        {
            return;
        }
        if self.cfg.show_changes
            && !self.cfg.last_version.is_empty()
            && self.cfg.last_version != env!("CARGO_PKG_VERSION")
        {
            self.page = Page::News;
        }
        if !self.locked_save && self.cfg.last_version != env!("CARGO_PKG_VERSION") {
            self.cfg.last_version = env!("CARGO_PKG_VERSION").into();
            if self.store.save(&self.cfg, self.real).is_err() {
                self.notify("storageWriteError", true);
            }
        }
    }
    pub fn keys(&mut self) {
        for id in self.key_ids.drain(..) {
            unsafe {
                UnregisterHotKey(self.hwnd, id);
            }
        }
        if !self.cfg.shortcuts || self.store.sandbox || !self.can_automate() {
            return;
        }
        let mut fail = false;
        for (i, p) in self.cfg.profiles.iter().enumerate() {
            if let Some((mods, key)) = workspace::parse_shortcut(&p.shortcut) {
                let id = (i + 1) as i32;
                if unsafe { RegisterHotKey(self.hwnd, id, mods | MOD_NOREPEAT, key) } != 0 {
                    self.key_ids.push(id)
                } else {
                    fail = true
                }
            }
        }
        if fail {
            self.notify("profileWarn", true);
        }
    }
    pub fn update_api(&mut self) {
        if self.store.sandbox || !self.cfg.api || self.monitor_mode.is_some() || self.offline() {
            self.api.stop();
            return;
        }
        let monitors = self
            .panels
            .iter()
            .enumerate()
            .map(|(i, d)| pipe::Monitor {
                number: d.number.clone(),
                name: self.name(i),
                input: d.input,
                brightness: d.brightness,
                contrast: d.contrast,
                volume: d.volume,
                blocked: d.blocked,
            })
            .collect();
        let list = self
            .cfg
            .profiles
            .iter()
            .map(|p| serde_json::json!({"id":p.id,"name":self.profile_name(p)}))
            .collect();
        if let Err(k) = self.api.update(list, monitors, self.can_automate()) {
            self.notify(k, true)
        }
    }
    pub fn drain_replies(&mut self) -> bool {
        let bootstrap = self.offline();
        let switching = self.monitor_mode.is_some();
        let before = self.jobs;
        self.receive();
        if bootstrap && !self.offline() && !switching {
            self.finish_start();
        } else if switching && self.monitor_mode.is_none() || self.offline() {
            self.keys();
        }
        let changed = before != self.jobs
            || bootstrap != self.offline()
            || switching != self.monitor_mode.is_some();
        if changed {
            self.after_reply();
        }
        changed
    }
    pub fn after_reply(&mut self) {
        self.update_api();
    }
    pub fn shutdown(&mut self) {
        if !self.cfg.shutdown.is_empty()
            && self.can_automate()
            && !self.store.sandbox
            && let Some(p) = self.cfg.profiles.iter().find(|p| p.id == self.cfg.shutdown)
        {
            let _ = self.change(commands::profile_plan(p), false);
        }
    }
    // The preview and execution share the same checks, including unsupported
    // levels. A profile still needs every assigned input to be available.
    pub fn plan_targets(&self, p: &workspace::Schedule) -> Check<PlanTargets> {
        let active = |id: &str| self.panels.iter().find(|m| !m.blocked && m.id == id);
        if !p.profile.is_empty() {
            let profile = self
                .cfg
                .profiles
                .iter()
                .find(|v| v.id == p.profile)
                .ok_or("missingTarget")?;
            let changes = commands::profile_plan(profile);
            if changes.is_empty() {
                return Err("missingTarget");
            }
            if changes
                .iter()
                .any(|v| active(&v.id).is_none() || v.input == Some(0))
            {
                return Err("monitorMissing");
            }
            return Ok(PlanTargets {
                changes,
                partial: false,
            });
        }
        let mut partial = p.target.is_empty() && self.panels.iter().any(|m| m.blocked);
        let mut changes = vec![];
        for id in self.members(&p.target) {
            let Some(m) = active(&id) else {
                partial = true;
                continue;
            };
            let mut levels = engine::levels(m);
            for (slot, goal) in levels.iter_mut().zip(p.levels) {
                if slot.is_none() {
                    partial |= goal.is_some();
                } else if goal.is_none() || p.fade == 0 {
                    *slot = goal;
                }
            }
            if levels.iter().any(Option::is_some) {
                changes.push(Update {
                    id,
                    levels,
                    ..Default::default()
                });
            }
        }
        if changes.is_empty() {
            return Err("monitorMissing");
        }
        Ok(PlanTargets { changes, partial })
    }
    fn run_plan(&mut self, p: &workspace::Schedule) -> Check<&'static str> {
        let PlanTargets {
            mut changes,
            partial,
        } = self.plan_targets(p)?;
        if !p.profile.is_empty() {
            if p.ask {
                let stamp = today();
                if !self.confirm(
                    &p.name,
                    &format!("{}\n\n{}", self.t("warn"), self.t("scheduledConfirm")),
                ) || today() != stamp
                {
                    return Err("skipped");
                }
            }
            self.change(changes, false)?;
        } else if p.fade != 0 {
            self.fading.push(Fade {
                begin: Instant::now(),
                seconds: p.fade as u64 * 60,
                initial: changes,
                final_values: p.levels,
            });
        } else {
            self.sync_levels(&mut changes);
            self.change(changes, false)?;
        }
        Ok(if partial { "partial" } else { "sent" })
    }
    fn advance(&mut self) -> Check<()> {
        if self.jobs != 0 {
            return Ok(());
        }
        let mut ops = std::collections::BTreeMap::new();
        self.fading.retain(|f| {
            let t = (f.begin.elapsed().as_secs() as f64 / f.seconds as f64).min(1.0);
            for m in &f.initial {
                let v = ops.entry(m.id.clone()).or_insert_with(|| Update {
                    id: m.id.clone(),
                    ..Default::default()
                });
                for (i, goal) in f.final_values.iter().enumerate() {
                    if let (Some(to), Some(from)) = (goal, m.levels[i]) {
                        v.levels[i] = Some((from as f64 * (1. - t) + *to as f64 * t).round() as u8);
                    }
                }
            }
            t < 1.
        });
        let mut items = ops
            .into_values()
            .filter(|v| {
                self.panels.iter().find(|m| m.id == v.id).is_some_and(|d| {
                    engine::levels(d)
                        .iter()
                        .zip(v.levels)
                        .any(|(a, b)| b.is_some() && *a != b)
                })
            })
            .collect::<Vec<_>>();
        if items.is_empty() {
            return Ok(());
        }
        self.sync_levels(&mut items);
        self.change(items, false)
    }
    fn rules(&mut self) -> Check<bool> {
        if self.store.sandbox || !self.cfg.rules.iter().any(|r| r.enabled) {
            return Ok(false);
        }
        let running = programs::snapshot().map_err(|_| "appReadError")?;
        let mut pending = vec![];
        for (i, r) in self.cfg.rules.iter().enumerate().filter(|(_, r)| r.enabled) {
            if running.get(&r.program).is_some_and(|v| !r.maximized || *v) {
                if self.active_rules.insert(i) {
                    pending.push((r.program.clone(), r.enter.clone()));
                }
            } else if self.active_rules.remove(&i) && !r.leave.is_empty() {
                pending.push((r.program.clone(), r.leave.clone()));
            }
        }
        if pending.is_empty() {
            return Ok(false);
        }
        for (label, id) in pending {
            let p = self
                .cfg
                .profiles
                .iter()
                .find(|p| p.id == id)
                .ok_or("cliProfile")?;
            let name = self.profile_name(p);
            self.change(commands::profile_plan(p), false)?;
            self.cfg.log(format!("{} · {label} · {name}", today().0));
        }
        self.store.save(&self.cfg, self.real)?;
        Ok(true)
    }
    pub fn layout_idle(&self) -> bool {
        self.jobs == 0
            && self.monitor_mode.is_none()
            && self.dialog.is_none()
            && !self.nav_dirty
            && !self.identifying
            && !popup::editing()
            && self
                .pending
                .is_none_or(|n| self.current().input == Some(n.into()))
    }

    fn check_layout(&mut self) -> Check<bool> {
        if !self.real || self.store.sandbox || self.tester.is_some() || !self.layout_idle() {
            return Ok(false);
        }
        let requested = std::mem::take(&mut self.probe_layout);
        if self.layout_dirty || (requested && self.offline()) {
            self.send(engine::Job::startup(&self.cfg))?;
            self.layout_dirty = false;
            self.refreshing = true;
            return Ok(true);
        }
        if requested
            || (self.tick.is_multiple_of(5)
                && (unsafe { IsWindowVisible(self.hwnd) != 0 && IsIconic(self.hwnd) == 0 }
                    || popup::visible()
                    || self.cfg.devices.values().any(|d| d.symbols.contains(&true))))
        {
            self.worker
                .send
                .send(engine::Job::CheckLayout)
                .map_err(|_| "platformError")?;
        }
        Ok(false)
    }

    pub fn timer(&mut self) -> Check<bool> {
        self.tick = self.tick.wrapping_add(1);
        let mut changed = self.expire();
        if self.jobs > 0 {
            changed |= self.drain_replies();
        }
        changed |= self.check_layout()?;
        if let Some(result) = self.api.result()
            && self.dialog == Some(Dialog::Api)
        {
            self.test_response(result)?;
            changed = true;
        }
        if let Some(id) = self.api.next()
            && self.can_automate()
        {
            self.activate(&id)?;
        }
        if self.locked_save || !self.can_automate() || self.store.sandbox {
            return Ok(changed);
        }
        let (date, minute) = today();
        let paused = self.cfg.pause == date
            || (self.cfg.vacation[0] <= date && self.cfg.vacation[1] >= date);
        if paused {
            self.fading.clear();
        }
        let now = format!("{date} {:02}:{:02}", minute / 60, minute % 60);
        if self.last_minute != now {
            self.last_minute = now.clone();
            for i in 0..self.cfg.plans.len() {
                let p = self.cfg.plans[i].clone();
                if !due(&p, &date, minute, self.cfg.location) {
                    continue;
                }
                self.cfg.plans[i].fired = date.clone();
                self.cfg.plans[i].skip = false;
                self.store.save(&self.cfg, self.real)?;
                let key = if paused || p.skip {
                    "skipped"
                } else {
                    self.run_plan(&p).unwrap_or_else(|key| key)
                };
                self.cfg
                    .log(format!("{now} · {} · {}", p.name, self.t(key)));
                self.store.save(&self.cfg, self.real)?;
                changed = true;
            }
        }
        if !paused {
            if self.jobs == 0
                && self.fading.is_empty()
                && self.tick.is_multiple_of(self.cfg.sync_seconds.max(5))
                && let Some((source, group)) = &self.cfg.sync
                && self.cfg.groups.iter().any(|g| g.id == *group)
            {
                self.send(engine::Job::Sync(source.clone(), self.members(group)))?;
            }
            if !self.fading.is_empty() {
                self.advance()?;
            }
            if self.tick.is_multiple_of(3) {
                changed |= self.rules()?;
            }
        }
        Ok(changed)
    }
}
#[test]
fn day_and_clock() {
    let mut p = workspace::Schedule {
        time: "18:05".into(),
        days: 1,
        enabled: true,
        ..Default::default()
    };
    assert!(due(&p, "2030-01-07", 1085, None));
    assert!(!due(&p, "2030-01-08", 1085, None));
    p.fired = "2030-01-07".into();
    assert!(!due(&p, "2030-01-07", 1085, None));
}

#[test]
fn unavailable_schedule_values_are_skipped_individually() {
    let mut a = App::new(null_mut(), true);
    let mut p = workspace::Schedule {
        levels: [Some(23), None, Some(12)],
        ..Default::default()
    };
    a.panels[0].volume = None;
    a.panels[1].blocked = true;
    let targets = a.plan_targets(&p).unwrap();
    assert!(targets.partial);
    assert_eq!(targets.changes.len(), 3);
    assert_eq!(targets.changes[0].levels, [Some(23), None, None]);
    p.fade = 20;
    assert_eq!(a.run_plan(&p), Ok("partial"));
    assert_eq!(
        a.fading[0].initial[0].levels,
        [a.panels[0].brightness, None, None]
    );
    p.profile = a.cfg.profiles[0].id.clone();
    assert_eq!(a.run_plan(&p), Err("monitorMissing"));
    assert_eq!(a.jobs, 0);
}
