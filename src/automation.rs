use super::*;
use activity::Tracking;
use commands::Update;
use std::time::Instant;
use workspace::Outcome;

// Do not replay actions after a gap. Record the affected occurrences instead.
fn occurrences(
    cfg: &Config,
    previous: (&str, u16),
    now: (&str, u16),
    interrupted: bool,
) -> Vec<(String, u16, usize, Option<&'static str>)> {
    let mut list = Vec::new();
    if previous >= now {
        return list;
    }
    let Some(end) = calendar::Day::from(now.0) else {
        return list;
    };
    for (i, p) in cfg.plans.iter().enumerate().filter(|(_, p)| p.enabled) {
        let legacy_skip = if p.skip && p.skip_date.is_empty() {
            calendar::next(p, cfg.location, previous, None).map(|(day, _)| day)
        } else {
            None
        };
        let specific = calendar::Day::from(&p.date);
        for d in 0..if specific.is_some() { 1 } else { 8 } {
            let day = specific.unwrap_or_else(|| end.add(-d));
            let key = day.iso();
            if key.as_str() < previous.0 || key <= p.fired {
                break;
            }
            let Some(minute) = day.at(p, cfg.location) else {
                continue;
            };
            let at = (key.as_str(), minute);
            if at <= previous || at > now {
                continue;
            }
            let reason =
                if cfg.paused(&key) || p.skip && (legacy_skip == Some(day) || p.skip_date == key) {
                    Some("skipped")
                } else if interrupted || at != now {
                    Some("missed")
                } else {
                    None
                };
            list.push((key, minute, i, reason));
        }
    }
    list.sort();
    list
}
pub struct PlanTargets {
    pub changes: Vec<Update>,
    pub partial: bool,
}
impl App {
    pub fn rule_ready(&self, rule: &workspace::Rule) -> bool {
        let known = |id: &str| {
            self.cfg
                .profiles
                .iter()
                .any(|p| p.id == id && p.has_changes())
        };
        known(&rule.enter) && (rule.leave.is_empty() || known(&rule.leave))
    }
    pub fn schedule_ready(&self, p: &workspace::Schedule) -> bool {
        if !p.profile.is_empty() {
            return self
                .cfg
                .profiles
                .iter()
                .any(|v| v.id == p.profile && v.has_changes());
        }
        p.target.is_empty()
            || self.cfg.groups.iter().any(|g| g.id == p.target)
            || self.cfg.devices.contains_key(&p.target)
            || self.panels.iter().any(|m| m.id == p.target)
    }
    pub fn upcoming(&self) -> Option<(usize, String)> {
        let (date, time, ..) = today();
        if self.cfg.on_vacation(&date) {
            return Some((
                usize::MAX,
                format!(
                    "{} · {} – {}",
                    self.t("vacation"),
                    self.display_date(&self.cfg.vacation[0]),
                    self.display_date(&self.cfg.vacation[1])
                ),
            ));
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
        if std::mem::take(&mut self.run_login)
            && !self.cfg.login.is_empty()
            && let Err(k) = self.login_profile()
        {
            self.notify(k, true);
        }
    }
    fn login_profile(&mut self) -> Check<()> {
        if self.cfg.paused(&today().0) {
            return Ok(());
        }
        if self.read_only_start || !self.can_write() {
            return Err("realNotice");
        }
        if !self.real {
            return self.activate(&self.cfg.login.clone());
        }
        // One explicit decision for this profile cannot unlock background commands.
        let p = self
            .cfg
            .profiles
            .iter()
            .find(|p| p.id == self.cfg.login)
            .ok_or("missingTarget")?;
        let ops = commands::profile_plan(p);
        engine::validate_targets(&self.panels, &ops)?;
        self.confirm_inputs(&self.profile_name(p), &ops, prompt::SwitchReason::Login)?;
        self.change(ops, false)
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
        if self.store.guarded() {
            self.api.suspend();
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
            && !self.cfg.paused(&today().0)
            && self.can_automate()
            && !self.store.sandbox
            && let Some(p) = self.cfg.profiles.iter().find(|p| p.id == self.cfg.shutdown)
        {
            let _ = self.change(commands::profile_plan(p), false);
        }
    }
    // The preview and execution share the same checks, including unsupported
    // levels. A profile requires every configured target to be available.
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
            engine::validate_targets(&self.panels, &changes)?;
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
                if self
                    .confirm_inputs(&p.name, &changes, prompt::SwitchReason::Schedule)
                    .is_err()
                    || today() != stamp
                {
                    return Err("skipped");
                }
            }
            self.change(changes, false)?;
        } else if p.fade != 0 {
            self.fading.push(Fade {
                run: None,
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
        let mut changed = false;
        for mut fade in std::mem::take(&mut self.fading) {
            let t = (fade.begin.elapsed().as_secs_f64() / fade.seconds as f64).min(1.0);
            let mut ops = vec![];
            let mut missing = false;
            for m in &fade.initial {
                let Some(panel) = self.panels.iter().find(|p| p.id == m.id && !p.blocked) else {
                    missing = true;
                    break;
                };
                let current = engine::levels(panel);
                let mut op = Update {
                    id: m.id.clone(),
                    ..Default::default()
                };
                for (i, goal) in fade.final_values.iter().enumerate() {
                    if let (Some(to), Some(from)) = (goal, m.levels[i]) {
                        let value = (from as f64 * (1. - t) + *to as f64 * t).round() as u8;
                        if current[i].is_none() {
                            missing = true;
                            break;
                        }
                        if current[i] != Some(value) {
                            op.levels[i] = Some(value);
                        }
                    }
                }
                if op.levels.iter().any(Option::is_some) {
                    ops.push(op);
                }
            }
            if missing || fade.begin.elapsed().as_secs() > fade.seconds + 60 {
                if let Some(run) = fade.run {
                    let (result, key) = if missing {
                        (Outcome::Failed, "monitorMissing")
                    } else {
                        (Outcome::Skipped, "scheduleBusy")
                    };
                    changed |= self.cfg.finish_run(run.id, result, key, timestamp());
                }
                continue;
            }
            if !ops.is_empty() {
                self.sync_levels(&mut ops);
                if let Err(k) = self.change(ops, false) {
                    if let Some(run) = fade.run {
                        changed |= self.cfg.finish_run(run.id, Outcome::Failed, k, timestamp());
                    }
                    self.notify(k, true);
                    continue;
                }
                if let Some(run) = &mut fade.run {
                    run.continuing = t < 1.;
                    self.track(*run);
                }
            } else if t >= 1.
                && let Some(run) = fade.run
            {
                changed |= self.cfg.finish_run(run.id, run.success(), "", timestamp());
            }
            if t < 1. {
                self.fading.push(fade);
            }
        }
        if changed {
            self.store.save(&self.cfg, self.real)?;
        }
        Ok(())
    }
    fn rules(&mut self) -> Check<bool> {
        if self.store.sandbox || !self.cfg.rules.iter().any(|r| r.enabled) {
            return Ok(false);
        }
        let running = programs::snapshot().map_err(|_| "appReadError")?;
        self.apply_program_events(&running)
    }
    fn apply_program_events(
        &mut self,
        running: &std::collections::BTreeMap<String, programs::State>,
    ) -> Check<bool> {
        let mut pending = vec![];
        for (i, r) in self.cfg.rules.iter().enumerate().filter(|(_, r)| r.enabled) {
            let active = running
                .get(&r.program)
                .is_some_and(|v| !r.maximized || *v == programs::State::Maximized);
            // The first observation establishes a baseline. Only changes trigger a rule.
            if let Some(previous) = self.active_rules.insert(i, active)
                && active != previous
            {
                let profile = if active { &r.enter } else { &r.leave };
                if !profile.is_empty() {
                    let trigger = match (active, r.maximized) {
                        (true, true) => "onMax",
                        (true, false) => "onRun",
                        (false, true) => "onRestore",
                        (false, false) => "onExit",
                    };
                    pending.push((!active, r.program.clone(), profile.clone(), trigger));
                }
            }
        }
        if pending.is_empty() {
            return Ok(false);
        }
        pending.sort_by_key(|e| e.0);
        let busy = self.jobs > 0
            || !self.fading.is_empty()
            || self.dialog.is_some()
            || self.nav_dirty
            || popup::editing();
        for (index, (_, label, id, trigger)) in pending.into_iter().enumerate() {
            let mut event =
                activity::entry(today(), trigger, &label, self.profile_label(&id), [None; 3]);
            let result = if busy {
                Err("scheduleBusy")
            } else if index > 0 {
                Err("scheduleOverlap")
            } else if let Some(p) = self.cfg.profiles.iter().find(|p| p.id == id) {
                self.change(commands::profile_plan(p), false)
            } else {
                Err("missingTarget")
            };
            if let Err(k) = result {
                event.outcome = Outcome::Skipped;
                event.reason = k.into();
            }
            let id = self.cfg.record(event);
            if result.is_ok() {
                self.track(Tracking {
                    id,
                    partial: false,
                    continuing: false,
                });
            }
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
        let mut changed = self.saves_ready() | self.expire();
        if self.hwnd.is_null()
            || unsafe { IsWindowVisible(self.hwnd) != 0 && IsIconic(self.hwnd) == 0 }
        {
            changed |= self.refresh_autostart();
        }
        changed |= self.updates.tick(&self.store);
        if self.jobs > 0 {
            changed |= self.drain_replies();
        }
        changed |= self.check_layout()?;
        // Do not advance the schedule cursor or consume external requests
        // while a change to permissions has not reached disk.
        if self.store.guarded() {
            return Ok(changed);
        }
        if self.power_pending.is_some() || self.dialog.is_some_and(Dialog::is_confirmation) {
            return Ok(changed);
        }
        if let Some(result) = self.api.result()
            && self.dialog == Some(Dialog::Api)
        {
            self.test_response(result)?;
            changed = true;
        }
        if let Some((id, ask)) = self.api.next()
            && self.can_automate()
        {
            self.requested_profile(&id, ask)?;
        }
        let (date, minute) = today();
        let interrupted = self.timer_seen.elapsed().as_secs() >= 60;
        self.timer_seen = Instant::now();
        let advanced = self
            .last_minute
            .as_ref()
            .is_none_or(|(d, m)| *d != date || *m != minute);
        let previous = if advanced {
            self.last_minute.replace((date.clone(), minute))
        } else {
            None
        };
        changed |= advanced && (self.page == Page::Auto || popup::visible());
        if self.locked_save || !self.can_automate() || self.store.sandbox {
            self.active_rules.clear();
            self.sync_started = false;
            return Ok(changed);
        }
        let paused = self.cfg.paused(&date);
        if paused || interrupted {
            self.sync_started = false;
            self.active_rules.clear();
            self.interrupt_fades(
                &[],
                None,
                if interrupted { "missed" } else { "interrupted" },
            );
        }
        if let Some((before, at)) = previous {
            for (day, slot, i, reason) in
                occurrences(&self.cfg, (&before, at), (&date, minute), interrupted)
            {
                let p = &mut self.cfg.plans[i];
                p.fired = day.clone();
                if p.skip_date <= day {
                    p.skip = false;
                    p.skip_date.clear();
                }
                let p = p.clone();
                self.store.save(&self.cfg, self.real)?;
                let profile = !p.profile.is_empty();
                let mut event = activity::entry(
                    (day, slot),
                    if profile { "planProfile" } else { "" },
                    &p.name,
                    if profile {
                        self.profile_label(&p.profile)
                    } else if p.target.is_empty() {
                        String::new()
                    } else {
                        self.target_name(&p.target)
                    },
                    p.levels,
                );
                let result = if let Some(key) = reason {
                    Err(key)
                } else if today() != (date.clone(), minute) {
                    Err("missed")
                } else if self.dialog.is_some() || self.nav_dirty || popup::editing() || self.busy {
                    Err("scheduleBusy")
                } else {
                    self.run_plan(&p)
                };
                if let Err(k) = result {
                    event.outcome = Outcome::Skipped;
                    if k != "skipped" {
                        event.reason = k.to_owned();
                    }
                }
                let id = self.cfg.record(event);
                if let Ok(key) = result {
                    let receipt = Tracking {
                        id,
                        partial: key == "partial",
                        continuing: false,
                    };
                    if !profile && p.fade != 0 {
                        if let Some(f) = self.fading.last_mut() {
                            f.run = Some(receipt);
                        }
                    } else {
                        self.track(receipt);
                    }
                }
                self.store.save(&self.cfg, self.real)?;
                changed = true;
            }
        }
        if !paused {
            if self.jobs == 0
                && self.dialog.is_none()
                && !self.nav_dirty
                && !popup::editing()
                && self.fading.is_empty()
                && (!self.sync_started || self.tick.is_multiple_of(self.cfg.sync_seconds.max(5)))
                && let Some((source, group)) = &self.cfg.sync
                && self.cfg.groups.iter().any(|g| g.id == *group)
            {
                self.send(engine::Job::Sync {
                    source: source.clone(),
                    targets: self.members(group),
                    group: self.target_name(group),
                    restart: !self.sync_started,
                })?;
                self.sync_started = true;
            }
            if !self.fading.is_empty()
                && self.dialog.is_none()
                && !self.nav_dirty
                && !popup::editing()
            {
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
    let mut cfg = Config::default();
    cfg.plans.push(workspace::Schedule {
        time: "18:05".into(),
        days: 1,
        enabled: true,
        ..Default::default()
    });
    let day = |cfg: &Config, key: &str| occurrences(cfg, (key, 1084), (key, 1085), false);
    assert_eq!(day(&cfg, "2030-01-07")[0].3, None);
    assert!(day(&cfg, "2030-01-08").is_empty());
    cfg.plans[0].fired = "2030-01-07".into();
    assert!(day(&cfg, "2030-01-07").is_empty());
}
#[test]
fn dated_skip_survives_absence_without_suppressing_the_next_day() {
    let mut cfg = Config::default();
    let plan = workspace::Schedule {
        time: "18:05".into(),
        days: 127,
        enabled: true,
        skip: true,
        skip_date: "2030-01-07".into(),
        ..Default::default()
    };
    cfg.plans.push(plan.clone());
    let morning = ("2030-01-07", 720);
    assert!(calendar::skip_pending(&plan, None, morning));
    assert_eq!(
        calendar::next(&plan, None, morning, Some(&cfg))
            .unwrap()
            .0
            .iso(),
        "2030-01-08"
    );
    let later = ("2030-01-08", 720);
    assert!(!calendar::skip_pending(&plan, None, later));
    assert_eq!(
        calendar::next(&plan, None, later, Some(&cfg))
            .unwrap()
            .0
            .iso(),
        "2030-01-08"
    );
    let entries = occurrences(&cfg, morning, ("2030-01-08", 1085), true);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].3, Some("skipped"));
    assert_eq!(entries[1].3, Some("missed"));
    assert_eq!(
        occurrences(&cfg, ("2030-01-08", 1084), ("2030-01-08", 1085), false)[0].3,
        None
    );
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

#[test]
fn login_policy_cannot_grant_background_control() {
    let mut a = App::new(null_mut(), true);
    a.cfg.login = a.cfg.profiles[1].id.clone();
    a.cfg.confirm = false;
    a.real = true;
    a.manual = true;
    a.read_only_start = true;
    assert_eq!(a.login_profile(), Err("realNotice"));
    a.read_only_start = false;
    assert_eq!(a.login_profile(), Err("declined"));
    assert_eq!(a.jobs, 0);
    assert!(!a.can_automate());
}
#[test]
fn previous_skip_flag_only_affects_one_missed_day() {
    let mut cfg = Config::default();
    cfg.plans.push(workspace::Schedule {
        time: "08:00".into(),
        days: 127,
        enabled: true,
        skip: true,
        ..Default::default()
    });
    let events = occurrences(&cfg, ("2030-01-07", 420), ("2030-01-08", 482), true);
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].3, Some("skipped"));
    assert_eq!(events[1].3, Some("missed"));
}

#[test]
fn vacation_skips_the_full_interval_including_the_final_day() {
    let mut a = App::new(null_mut(), true);
    let date = today().0;
    a.cfg.vacation = [date.clone(), date.clone()];
    a.cfg.login = a.cfg.profiles[0].id.clone();
    a.login_profile().unwrap();
    assert_eq!(a.jobs, 0);
    assert_eq!(a.upcoming().unwrap().0, usize::MAX);
    assert!(
        !popup::scene(&a)
            .nodes
            .iter()
            .any(|n| n.action == Act::Toggle("pause"))
    );
    a.cfg.vacation = ["2095-01-01".into(), "2096-02-29".into()];
    a.cfg.plans.push(workspace::Schedule {
        enabled: true,
        time: "09:00".into(),
        days: 127,
        levels: [Some(50), None, None],
        ..Default::default()
    });
    let day = "2096-02-29";
    assert_eq!(
        occurrences(&a.cfg, (day, 539), (day, 540), false)[0].3,
        Some("skipped")
    );
    let next = calendar::next(&a.cfg.plans[0], None, ("2095-01-01", 450), Some(&a.cfg)).unwrap();
    assert_eq!(next.0.iso(), "2096-03-01");
    a.cfg.plans[0].date = day.into();
    assert!(calendar::next(&a.cfg.plans[0], None, ("2095-01-01", 450), Some(&a.cfg)).is_none());
}
#[test]
fn program_rules_observe_before_acting_and_do_not_replay_during_edits() {
    use programs::State;
    use std::collections::BTreeMap;
    let mut a = App::new(null_mut(), true);
    a.cfg.rules.push(workspace::Rule {
        program: "studio.exe".into(),
        enter: a.cfg.profiles[0].id.clone(),
        leave: a.cfg.profiles[1].id.clone(),
        maximized: true,
        enabled: true,
    });
    let maximized = BTreeMap::from([("studio.exe".into(), State::Maximized)]);
    let restored = BTreeMap::from([("studio.exe".into(), State::Window)]);
    assert!(!a.apply_program_events(&maximized).unwrap());
    assert_eq!(a.jobs, 0);
    a.edit(Dialog::Rule(0));
    assert!(a.apply_program_events(&restored).unwrap());
    a.reset();
    assert!(!a.apply_program_events(&restored).unwrap());
    assert_eq!(a.jobs, 0);
    assert!(a.apply_program_events(&maximized).unwrap());
    assert_eq!(a.jobs, 1);
    assert!(!a.apply_program_events(&maximized).unwrap());
}

#[test]
fn fades_stop_only_on_a_matching_manual_change_and_wait_for_completion() {
    let mut a = App::new(null_mut(), true);
    for (field, goal) in [(0, 48), (1, 39)] {
        let mut p = workspace::Schedule {
            target: "demo-1".into(),
            name: "Studio".into(),
            fade: 1,
            ..Default::default()
        };
        p.levels[field] = Some(goal);
        a.run_plan(&p).unwrap();
        let id = a.cfg.record(activity::entry(
            today(),
            "",
            &p.name,
            "Studio".into(),
            p.levels,
        ));
        a.fading.last_mut().unwrap().run = Some(Tracking {
            id,
            partial: false,
            continuing: false,
        });
    }
    a.set_level(0, 62).unwrap();
    assert_eq!(a.fading.len(), 1);
    assert_eq!(a.cfg.events[1].outcome, Outcome::Skipped);
    let drain = |a: &mut App| {
        for _ in 0..250 {
            a.receive();
            if a.jobs == 0 {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
        panic!("no simulated response");
    };
    drain(&mut a);
    a.fading[0].begin = Instant::now() - std::time::Duration::from_secs(61);
    a.advance().unwrap();
    assert!(a.fading.is_empty());
    assert_eq!(a.cfg.events[0].outcome, Outcome::Waiting);
    drain(&mut a);
    assert_eq!(a.cfg.events[0].outcome, Outcome::Success);
    assert_eq!(a.current().brightness, Some(62));
    assert_eq!(a.current().contrast, Some(39));
}

#[test]
fn values_only_profiles_flow_through_schedule_rule_and_session_gates() {
    use std::collections::BTreeMap;
    let mut a = App::new(null_mut(), true);
    let (send, jobs) = std::sync::mpsc::channel();
    a.worker.send = send;
    let p = &mut a.cfg.profiles[0];
    p.inputs.clear();
    p.levels.insert("demo-2".into(), [Some(0), None, None]);
    let expected = commands::profile_plan(p);
    let id = p.id.clone();
    let received =
        || assert!(matches!(jobs.try_recv(),Ok(engine::Job::Apply(ops)) if ops==expected));
    let mut plan = workspace::Schedule {
        profile: id.clone(),
        ask: true,
        enabled: true,
        time: "09:00".into(),
        days: 127,
        ..Default::default()
    };
    assert!(a.schedule_ready(&plan));
    assert_eq!(a.plan_targets(&plan).unwrap().changes, expected);
    assert_eq!(a.run_plan(&plan), Err("skipped"));
    assert!(jobs.try_recv().is_err());
    let mut other = workspace::Schedule {
        levels: [Some(20), None, None],
        target: "demo-2".into(),
        profile: String::new(),
        ..plan.clone()
    };
    assert!(calendar::overlaps(
        &a,
        &plan,
        &other,
        None,
        ("2030-01-07", 0)
    ));
    other.levels = [None, None, Some(20)];
    assert!(!calendar::overlaps(
        &a,
        &plan,
        &other,
        None,
        ("2030-01-07", 0)
    ));
    plan.ask = false;
    a.cfg.confirm = true;
    a.run_plan(&plan).unwrap();
    received();
    a.jobs = 0;
    let rule = workspace::Rule {
        program: "studio.exe".into(),
        enter: id.clone(),
        leave: id.clone(),
        enabled: true,
        ..Default::default()
    };
    assert!(a.rule_ready(&rule));
    a.cfg.rules.push(rule);
    let active = BTreeMap::from([("studio.exe".into(), programs::State::Window)]);
    a.apply_program_events(&BTreeMap::new()).unwrap();
    a.apply_program_events(&active).unwrap();
    received();
    a.jobs = 0;
    a.apply_program_events(&BTreeMap::new()).unwrap();
    received();
    a.cfg.login = id.clone();
    a.cfg.shutdown = id;
    a.cfg.confirm = false;
    a.login_profile().unwrap();
    received();
    a.real = true;
    a.manual = true;
    assert_eq!(a.login_profile(), Err("declined"));
    a.shutdown();
    assert!(jobs.try_recv().is_err());
    // A disconnected worker channel captures the job. No Windows automation is started.
    a.store.sandbox = false;
    a.unlocked = true;
    a.shutdown();
    received();
    a.read_only_start = true;
    a.shutdown();
    assert_eq!(a.login_profile(), Err("realNotice"));
    assert!(jobs.try_recv().is_err());
}
