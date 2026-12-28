use super::*;
use commands::Update;
use engine::Job;

impl App {
    pub fn persist(&mut self, cfg: Config) -> Check<()> {
        self.commit_config(cfg, None)
    }

    // Only complete, validated preference changes are eligible. Explicit
    // saves and imports must still succeed before closing their editor.
    pub fn preference(&mut self, cfg: Config, guarded: bool) -> Check<()> {
        self.commit_config(cfg, Some(guarded))
    }

    pub fn saves_ready(&mut self) -> bool {
        let result = self.store.writes.borrow_mut().poll();
        let Some(result) = result else {
            return false;
        };
        if let Err(k) = result {
            self.notify(k, true);
        } else {
            if self.saving_notice {
                self.notify("saved", false);
            }
            if self.refresh_access {
                self.refresh_access = false;
                self.keys();
                self.update_api();
            }
        }
        true
    }

    fn commit_config(&mut self, mut cfg: Config, preference: Option<bool>) -> Check<()> {
        if self.locked_save {
            return Err("storageWriteError");
        }
        let refresh = self.cfg.shortcuts != cfg.shortcuts || self.cfg.profiles != cfg.profiles;
        let date = today().0;
        let pause_changed = self.cfg.paused(&date) != cfg.paused(&date);
        let stop = self.cfg.plans != cfg.plans || pause_changed;
        if stop {
            for run in self.fading.iter().filter_map(|f| f.run) {
                cfg.finish_run(
                    run.id,
                    workspace::Outcome::Skipped,
                    "interrupted",
                    timestamp(),
                );
            }
        }
        let background = preference.filter(|_| !self.store.sandbox);
        if let Some(guarded) = background {
            cfg.check()?;
            self.store.writes.borrow_mut().submit(
                self.hwnd,
                self.store.file(self.real),
                &cfg,
                guarded,
            )?;
            self.refresh_access |= guarded;
        } else {
            self.store.save(&cfg, self.real)?;
        }
        if self.cfg.sync != cfg.sync
            || self.cfg.sync_seconds != cfg.sync_seconds
            || self.cfg.groups != cfg.groups
            || pause_changed
        {
            self.sync_started = false;
            self.sync_error = None;
        }
        if self.cfg.rules != cfg.rules || pause_changed {
            self.active_rules.clear();
        }
        if stop {
            self.fading.clear();
        }
        self.cfg = cfg;
        self.notify(
            if background.is_some() {
                "savingSettings"
            } else {
                "saved"
            },
            false,
        );
        if refresh {
            self.keys();
        }
        self.update_api();
        Ok(())
    }
    fn permit_leave(&self) -> bool {
        !self.nav_dirty
            || matches!(self.page, Page::Diagnostics | Page::News) && self.dialog.is_none()
            || self.confirm(self.t("discard"), self.t("missing"))
    }
    fn save(&mut self) -> Check<()> {
        if matches!(self.dialog, Some(Dialog::Restore | Dialog::Import)) {
            self.flush_config()?;
        }
        let mut cfg = self.cfg.clone();
        if let Some(d) = self.dialog {
            if d == Dialog::Sync || self.sync_fields.is_some() {
                cfg.groups.extend(self.staged_groups.clone());
            }
            self.save_form(&mut cfg, d)?;
            if self.sync_fields.is_some() && matches!(d, Dialog::Group(_)) {
                cfg.check()?;
                let g = cfg.groups.pop().ok_or("groupRequired")?;
                self.fields = self.sync_fields.take().unwrap_or_default();
                self.put(1, &g.id);
                self.staged_groups.push(g);
                self.dialog = Some(Dialog::Sync);
                self.nav_dirty = true;
                self.scroll = 0;
                return Ok(());
            }
        } else if self.page == Page::Controls {
            self.numeric_fields(&mut cfg)?;
        }
        let imported = cfg.profiles.len().saturating_sub(self.cfg.profiles.len());
        self.persist(cfg)?;
        if self.dialog == Some(Dialog::Import) {
            self.notify("importSuccess", false);
            self.notice = self.notice.replace("{count}", &imported.to_string());
        }
        self.merge_ports();
        self.reset();
        Ok(())
    }
    pub fn deletion(&self) -> Option<(&'static str, String, bool)> {
        let c = &self.cfg;
        let dependent = |id: &str| c.plans.iter().any(|p| p.profile == id || p.target == id);
        Some(match self.dialog? {
            Dialog::Profile(i) => {
                let p = c.profiles.get(i)?;
                ("askDelete", self.profile_name(p), dependent(&p.id))
            }
            Dialog::Schedule(i) => ("deletePlan", c.plans.get(i)?.name.clone(), false),
            Dialog::Group(i) => {
                let g = c.groups.get(i)?;
                ("deleteGroup", g.name.clone(), dependent(&g.id))
            }
            Dialog::Rule(i) => ("deleteRule", c.rules.get(i)?.program.clone(), false),
            _ => return None,
        })
    }
    fn delete(&mut self) -> Check<()> {
        if !self.delete_pending || self.deletion().is_none() {
            return Err("invalidChange");
        }
        let mut cfg = self.cfg.clone();
        let removed = match self.dialog {
            Some(Dialog::Profile(i)) => Some(cfg.profiles.remove(i).id),
            Some(Dialog::Group(i)) => Some(cfg.groups.remove(i).id),
            Some(Dialog::Rule(i)) => {
                cfg.rules.remove(i);
                None
            }
            Some(Dialog::Schedule(i)) => {
                cfg.plans.remove(i);
                None
            }
            _ => return Err("invalidChange"),
        };
        if let Some(id) = removed {
            if matches!(self.dialog, Some(Dialog::Group(_)))
                && cfg.sync.as_ref().is_some_and(|(_, group)| *group == id)
            {
                cfg.sync = None;
            }
            if matches!(self.dialog, Some(Dialog::Group(_)))
                && cfg
                    .saved_sync
                    .as_ref()
                    .is_some_and(|(_, group)| *group == id)
            {
                cfg.saved_sync = None;
            }
            // Preserve a disabled plan's missing destination until the user assigns a new one.
            let mut plans = std::mem::take(&mut cfg.plans);
            if cfg.uses(&id) {
                return Err("groupUsed");
            }
            for p in &mut plans {
                if p.profile == id || p.target == id {
                    p.enabled = false;
                }
            }
            cfg.plans = plans;
        }
        self.persist(cfg)?;
        self.reset();
        Ok(())
    }
    pub fn set_level(&mut self, k: usize, v: u8) -> Check<()> {
        let mut item = Update {
            id: self.current().id.clone(),
            ..Default::default()
        };
        item.levels[k] = Some(v);
        if !self.can_write() {
            return Err("realNotice");
        }
        let mut items = vec![item];
        if k == 0 {
            self.sync_levels(&mut items);
        }
        self.direct_change(items, false)?;
        self.mark_source(workspace::ChangeSource::Slider);
        Ok(())
    }
    pub fn sync_levels(&self, items: &mut Vec<Update>) {
        if self.can_automate()
            && let Some((source, group)) = &self.cfg.sync
            && !self.cfg.paused(&today().0)
            && let Some(n) = items
                .iter()
                .find(|c| &c.id == source)
                .and_then(|c| c.levels[0])
        {
            for id in self.members(group) {
                if !items.iter().any(|c| c.id == id)
                    && self
                        .panels
                        .iter()
                        .any(|m| m.id == id && !m.blocked && m.brightness.is_some())
                {
                    items.push(Update {
                        id,
                        levels: [Some(n), None, None],
                        ..Default::default()
                    });
                }
            }
        }
    }
    pub fn wheel(&mut self, which: usize, delta: isize) -> Check<()> {
        self.turn(which, delta)
    }
    fn flag(&mut self, k: &str) -> Check<()> {
        if k == "portable" {
            self.flush_config()?;
        }
        let mut c = self.cfg.clone();
        match k {
            "auto" => {
                if self.store.sandbox {
                    return Err("unavailable");
                }
                let requested = !self.autostart;
                let result = store::set_run(requested);
                self.autostart = store::registered();
                result?;
                if self.autostart != requested {
                    return Err("autostartError");
                }
                self.notify("saved", false);
                return Ok(());
            }
            "portable" => {
                if self.store.sandbox {
                    return Err("unavailable");
                }
                if self.locked_save {
                    return Err("storageFailed");
                }
                if self.jobs != 0 {
                    return Err("busyError");
                }
                let target = self.store.destination();
                let can_load = target.has_config(self.real)?;
                let conflict = can_load || target.has_config(!self.real)?;
                if let Some(load) = self.storage_choice(target.dir(), conflict, can_load) {
                    self.cfg = self.store.switch(&c, self.real, load)?;
                    self.updates.relocate(&self.store);
                    self.languages = lang::Languages::load(&self.store, false).unwrap_or_default();
                    if load {
                        self.unlocked = false;
                        self.manual = false;
                        self.fading.clear();
                        self.active_rules.clear();
                        self.keys();
                        self.update_api();
                        self.merge_ports();
                    }
                    self.notify(
                        if !load && conflict {
                            "storageBackedUp"
                        } else {
                            "storageSaved"
                        },
                        false,
                    );
                }
                return Ok(());
            }
            "pause" => {
                let date = today().0;
                c.pause = if c.pause == date { String::new() } else { date };
            }
            "overSliders" => c.wheel = !c.wheel,
            "trayWheel" => c.tray_wheel = !c.tray_wheel,
            "globalWheel" => c.global = !c.global,
            "middleClick" => c.middle = !c.middle,
            "osdShow" => c.osd = !c.osd,
            "showChangelogOnUpdate" => c.show_changes = !c.show_changes,
            "direct" => c.confirm = !c.confirm,
            "hide" => c.hide = !c.hide,
            "localKeys" => c.shortcuts = !c.shortcuts,
            "localApi" => c.api = !c.api,
            _ => return Err("invalidChange"),
        }
        if self.store.sandbox && (c.global || c.shortcuts || c.tray_wheel || c.api) {
            return Err("unavailable");
        }
        self.preference(
            c,
            !matches!(k, "osdShow" | "showChangelogOnUpdate" | "hide"),
        )
    }
    // Keep saved configuration accessible if enumeration fails. Never treat
    // the empty display used during startup as an editable destination.
    pub fn offline_available(&self, act: Act) -> bool {
        use Act::*;
        if matches!(act, Quit | Hide | Open) {
            return true;
        }
        if self.busy || self.refreshing || self.monitor_mode.is_some() {
            return false;
        }
        match act {
            Edit(Dialog::Profile(i)) => i < self.cfg.profiles.len(),
            CaptureProfile => false,
            Edit(Dialog::Group(_) | Dialog::Templates | Dialog::Sync)
            | NewSyncGroup
            | PowerMenu
            | PowerPermission(..)
            | ConfirmPower
            | ManualMode
            | Unlock
            | Identify
            | Select(_)
            | Choose
            | Switch
            | Run(_)
            | Inspect(..)
            | Manual
            | Reveal
            | CommitInputs(_)
            | Symbol(..)
            | Slider(_)
            | RestoreValue(_)
            | Osd
            | Import
            | Xml
            | LaunchApi => false,
            Set(k, _) => k == "theme",
            _ => true,
        }
    }
    pub fn action(&mut self, act: Act) -> Check<()> {
        use Act::*;
        self.stop_scroll();
        if let Some(dialog) = self.dialog.filter(|d| d.is_confirmation()) {
            match (dialog, act) {
                (Dialog::Power, ConfirmPower) => return self.finish_power(true),
                (Dialog::HistoryRestore, ConfirmRestore) => return self.finish_restore(true),
                (Dialog::UpdateConsent { .. }, ConfirmUpdates) => {
                    return self.finish_update_consent(true);
                }
                (_, Cancel | Hide | Quit) => {
                    match dialog {
                        Dialog::Power => self.finish_power(false)?,
                        Dialog::UpdateConsent { .. } => self.finish_update_consent(false)?,
                        _ => self.finish_restore(false)?,
                    }
                    if act == Cancel {
                        return Ok(());
                    }
                }
                (_, Open) => {}
                _ => return Err("trayLocked"),
            }
        }
        if self.delete_pending && !matches!(act, Cancel | ConfirmRemove | Quit | Hide | Open) {
            return Err("invalidChange");
        }
        if self.offline() && !self.offline_available(act) {
            return Err("scanFailed");
        }
        if (self.monitor_mode.is_some() || self.refreshing) && !matches!(act, Quit | Hide | Open) {
            return Err("busyError");
        }
        if matches!(
            act,
            Nav(_)
                | MonitorHistory
                | ModeSettings
                | Mode
                | Tab(_)
                | Select(_)
                | Edit(_)
                | CaptureProfile
                | Refresh
                | Quit
        ) && !self.permit_leave()
        {
            return Ok(());
        }
        match act {
            Updates(action) => self.update_action(action)?,
            ModeSettings => {
                if self.page == Page::Diagnostics {
                    self.clear_reports();
                }
                self.page = Page::Settings;
                self.tab = 0;
                self.reset();
                self.scroll = 1735 + update_ui::SPACE;
            }
            PowerMenu => self.power_menu()?,
            PowerPermission(i, external, generation) => {
                self.power_permission(i, external, generation)?
            }
            MonitorHistory => {
                let id = self.current().id.clone();
                self.action(Nav(Page::History))?;
                self.tab = 1;
                self.timeline.device = Some(id);
            }
            HistoryMonitor => self.pick_history_monitor(),
            HistoryField => self.pick_history_field(),
            ClearValues => self.clear_values()?,
            RestoreValue(i) => self.begin_restore(i)?,
            ConfirmRestore
            | ConfirmUpdates
            | ConfirmPower
            | Edit(Dialog::Power | Dialog::HistoryRestore | Dialog::UpdateConsent { .. }) => {
                return Err("invalidChange");
            }
            Nav(page) => {
                self.timeline.device = None;
                self.timeline.field = None;
                if self.page != page
                    && (page == Page::Diagnostics || self.page == Page::Diagnostics)
                {
                    self.clear_reports();
                }
                self.page = page;
                self.tab = 0;
                self.reset();
            }
            Tab(index) => {
                if self.page == Page::History {
                    self.timeline.field = None;
                }
                self.tab = index;
                self.reset();
            }
            Select(i) => {
                if self.inspecting() {
                    return Err("busyError");
                }
                if i >= self.panels.len() {
                    return Err("monitorMissing");
                }
                self.selected = i;
                self.pending = self.current().input.and_then(|n| n.try_into().ok());
                self.reset();
                if self.page == Page::Diagnostics {
                    self.select_report();
                }
            }
            Refresh => {
                if self.jobs > 0 {
                    return Err("busyError");
                }
                self.reset();
                let job = if self.real && self.page != Page::Inputs {
                    Job::startup(&self.cfg)
                } else {
                    Job::Scan(self.real)
                };
                self.send(job)?;
                self.refreshing = true;
                self.layout_dirty = false;
            }
            Identify => {
                if self.real {
                    ddc::identify()
                }
                self.identifying = true;
                unsafe {
                    SetTimer(self.hwnd, 2, 2600, None);
                }
            }
            Choose => self.pick_input(None),
            Switch => {
                let n = self.pending.ok_or("invalidChange")?;
                self.change(
                    vec![Update {
                        id: self.current().id.clone(),
                        input: Some(n),
                        ..Default::default()
                    }],
                    self.cfg.confirm,
                )?;
            }
            Run(i) => {
                let id = self.cfg.profiles.get(i).ok_or("cliProfile")?.id.clone();
                self.activate(&id)?;
            }
            CaptureProfile => {
                if self.panels.iter().all(|d| d.blocked) {
                    return Err("monitorMissing");
                }
                self.nav_dirty = false;
                self.edit(Dialog::Profile(self.cfg.profiles.len()));
                for j in 0..self.panels.len() {
                    let m = &self.panels[j];
                    if let Some(n @ 1..=255) = m.input
                        && !m.blocked
                        && !m.input_requested
                    {
                        self.put(j + 1, n);
                    }
                }
            }
            Edit(d) => {
                self.nav_dirty = false;
                self.edit(d);
            }
            Favorite(i) => {
                let mut c = self.cfg.clone();
                c.profiles[i].favorite = !c.profiles[i].favorite;
                self.preference(c, false)?;
            }
            Problem(i, close) => {
                if close && i < self.problems.len() {
                    self.problems.remove(i);
                } else if let Some((_, _, show)) = self.problems.get_mut(i) {
                    *show = !*show;
                }
            }
            CopyApi => {
                commands_ui::copy(self.hwnd, self.field(0))?;
                self.notify("reportCopied", false);
            }
            ManageGroups => {
                self.page = Page::Controls;
                self.tab = 1;
                self.reset();
            }
            NewSyncGroup => {
                if self.dialog != Some(Dialog::Sync) {
                    return Err("invalidChange");
                }
                self.sync_fields = Some(std::mem::take(&mut self.fields));
                self.edit(Dialog::Group(
                    self.cfg.groups.len() + self.staged_groups.len(),
                ));
            }
            Cancel if self.delete_pending && self.delete_from_list => self.reset(),
            Cancel if self.delete_pending => {
                self.delete_pending = false;
                self.scroll = 0;
            }
            Cancel if self.program_list.is_some() => {
                self.program_action(program_list::Action::Back)?
            }
            Save if self.program_list.is_some() => {
                self.program_action(program_list::Action::Accept)?
            }
            Cancel if self.tester.is_some() => self.action(Quit)?,
            Cancel => {
                if let Some(fields) = self.sync_fields.take() {
                    self.fields = fields;
                    self.dialog = Some(Dialog::Sync);
                    self.scroll = 0;
                } else {
                    self.reset();
                }
            }
            ForgetInput(j) => {
                let Some(Dialog::Profile(i)) = self.dialog else {
                    return Err("invalidChange");
                };
                if j >= self.offline_assignments(i).len() {
                    return Err("invalidChange");
                }
                self.put(1000 + j, 1);
                self.nav_dirty = true;
            }
            ClearShortcut => {
                self.put(100, "");
                self.nav_dirty = true;
            }
            Save => self.save()?,
            Remove => {
                if let Some(Dialog::Group(i)) = self.dialog
                    && let Some(g) = self.cfg.groups.get(i)
                    && self.cfg.has_binding(&g.id)
                {
                    return Err("groupUsed");
                }
                self.deletion().ok_or("invalidChange")?;
                self.delete_pending = true;
                self.scroll = 0;
            }
            ConfirmRemove => self.delete()?,
            Field(_) | Name | Slider(_) | PlanSlider(_) => {}
            Plan(step) => self.plan_action(step)?,
            Date(act) => self.date_action(act)?,
            Toggle(k) => self.flag(k)?,
            Set(k, i) => {
                let mut c = self.cfg.clone();
                if k == "theme" {
                    c.theme = ["system", "light", "dark"][i].into();
                } else {
                    let flags = &mut c
                        .devices
                        .entry(self.current().id.clone())
                        .or_default()
                        .symbols;
                    flags[i] = !flags[i];
                }
                self.preference(c, k != "theme")?;
            }
            Choice(k) => {
                self.choose(k)?;
                if self.dialog.is_some() && self.tester.is_none() {
                    self.nav_dirty = true;
                }
            }
            SourceMore(i)
            | SourceSerial(i)
            | SourceCancel(i)
            | AddPort(i)
            | RemovePort(i, _)
            | CommitInputs(i) => self.source_action(i, act)?,
            Hide => {
                if !tray::ready() {
                    return Err("trayError");
                }
                self.store.save_window(self.hwnd);
                unsafe {
                    ShowWindow(self.hwnd, SW_HIDE);
                }
            }
            Open => unsafe {
                placement::show(self.hwnd);
                SetForegroundWindow(self.hwnd);
            },
            Quit => unsafe {
                PostMessageW(self.hwnd, FINISH, 0, 0);
            },
            Reload => {
                if self.store.sandbox {
                    return Err("unavailable");
                }
                self.languages = lang::Languages::load(&self.store, true)?;
                self.notify(
                    if self.languages.partial {
                        "languagePartial"
                    } else {
                        "loaded"
                    },
                    false,
                );
            }
            Mapping(i) => self.choose_mapping(i)?,
            ClearHistorySearch => {
                self.put(0, "");
                self.scroll = 0;
            }
            HistoryEntry(i) => {
                self.put(
                    self.history_key(i),
                    if self.history_expanded(i) { "0" } else { "1" },
                );
            }
            StopBatch => self.stop_batch(),
            Reveal => self.reveal = !self.reveal,
            Inspect(n) => {
                if self.busy {
                    return Err("busyError");
                }
                self.send(Job::Inspect(self.current().id.clone(), n))?;
            }
            Manual => {
                let code = commands::code(self.field(0)).ok_or("invalidCode")?;
                if let Some(reason) = commands::restriction(code) {
                    return Err(reason);
                }
                self.action(Inspect(Some(code)))?;
            }
            More => self.more = !self.more,
            Report => self.report_open = !self.report_open,
            Copy => {
                let report = self.report_text().ok_or("unavailable")?;
                commands_ui::copy(self.hwnd, &report).map_err(|_| "copyFailed")?;
                self.notify("reportCopied", false);
            }
            Mode => {
                if self.store.sandbox {
                    return Err("unavailable");
                }
                if self.jobs != 0 {
                    return Err("busyError");
                }
                self.flush_config()?;
                let next = !self.real;
                let c = self.store.load(next)?;
                self.send(if next {
                    Job::startup(&c)
                } else {
                    Job::Scan(false)
                })?;
                self.layout_dirty = false;
                self.monitor_mode = Some((next, c));
                self.interrupt_fades(&[], None, "interrupted");
                self.api.stop();
            }
            ManualMode | Unlock if self.store.guarded() => return Err("busyError"),
            ManualMode => {
                if self.read_only_start || self.locked_save {
                    return Err("unavailable");
                }
                if !self.real
                    || self.store.sandbox
                    || self.jobs > 0
                    || self.layout_dirty
                    || self.offline()
                {
                    return Err("busyError");
                }
                if self.can_write() {
                    self.manual = false;
                    self.last_minute = None;
                    self.unlocked = false;
                    self.interrupt_fades(&[], None, "interrupted");
                    self.active_rules.clear();
                    self.keys();
                    self.update_api();
                } else {
                    self.manual = true;
                }
            }
            Unlock => {
                if !self.real || self.store.sandbox || self.read_only_start || self.locked_save {
                    return Err("unavailable");
                }
                if self.jobs != 0 {
                    return Err("busyError");
                }
                if self.layout_dirty {
                    return Err("busyError");
                }
                if self.unlocked
                    || self.confirm(
                        self.t("unlock"),
                        &format!("{}\n\n{}", self.t("unlockHint"), self.t("warn")),
                    )
                {
                    self.last_minute = None;
                    self.unlocked = !self.unlocked;
                    self.manual = true;
                    self.active_rules.clear();
                    self.interrupt_fades(&[], None, "interrupted");
                    self.keys();
                    self.update_api();
                }
            }
            Test => {
                if self.real {
                    return Err("unavailable");
                }
                if let Some(i) = menu(
                    self.hwnd,
                    &["normal", "temp", "down", "partialInputs"].map(|k| self.t(k).into()),
                ) {
                    self.send(Job::Test(
                        self.current().id.clone(),
                        [
                            Scenario::Normal,
                            Scenario::Temporary,
                            Scenario::Offline,
                            Scenario::Partial,
                        ][i],
                    ))?;
                }
            }
            ViewOne => self.single = !self.single,
            Export => {
                self.flush_config()?;
                self.store.backup(&self.cfg)?;
                self.notify("backupDone", false);
            }
            Folder => self.store.open("")?,
            LanguageFolder => {
                if self.store.sandbox {
                    return Err("unavailable");
                }
                self.languages = lang::Languages::load(&self.store, true)?;
                self.store.open("language")?;
            }
            BackupFolder => self.store.open("backups")?,
            Xml if self.dialog.is_none() => {
                self.edit(Dialog::Import);
            }
            Import | Xml => {
                if self.store.sandbox {
                    return Err("unavailable");
                }
                if self.permit_leave() {
                    self.store.flush()?;
                    self.import_file(act == Xml)?;
                }
            }
            Osd => self.overlay(0),
            Binding(scope, row, col) => self.binding(scope, row, col)?,
            Symbol(k, col) => self.symbol(k, col)?,
            Position(i) => {
                let mut c = self.cfg.clone();
                c.position = i as u8;
                self.preference(c, false)?;
            }
            OsdSetting(duration) => self.osd_setting(duration)?,
            EnableRule(i) => {
                let mut c = self.cfg.clone();
                let rule = c.rules.get_mut(i).ok_or("ruleInvalid")?;
                if !rule.enabled && !self.rule_ready(rule) {
                    return Err("missingTarget");
                }
                rule.enabled = !rule.enabled;
                self.preference(c, true)?;
            }
            DeleteRule(i) => {
                if self.dialog.is_some() || i >= self.cfg.rules.len() {
                    return Err("ruleInvalid");
                }
                self.edit(Dialog::Rule(i));
                self.delete_from_list = true;
                self.action(Remove)?;
            }
            Enable(i) | Skip(i) => {
                let mut c = self.cfg.clone();
                let (today_key, minute) = today();
                let now = (today_key.as_str(), minute);
                let current = c.plans.get(i).ok_or("planInvalid")?;
                let pending = calendar::skip_pending(current, c.location, now);
                let next = calendar::next(current, c.location, now, Some(&c));
                let p = c.plans.get_mut(i).ok_or("planInvalid")?;
                if matches!(act, Enable(_)) {
                    if !p.enabled && !self.schedule_ready(p) {
                        return Err("missingTarget");
                    }
                    p.enabled = !p.enabled;
                    if p.enabled {
                        let (date, minute) = today();
                        if let Some((_, other)) = c.plans.iter().enumerate().find(|(j, q)| {
                            i != *j
                                && calendar::overlaps(
                                    self,
                                    &c.plans[i],
                                    q,
                                    c.location,
                                    (&date, minute),
                                )
                        }) {
                            self.notify("planConflict", true);
                            self.notice = self.notice.replace("{name}", &other.name);
                            return Ok(());
                        }
                    }
                } else {
                    if pending {
                        p.skip = false;
                        p.skip_date.clear();
                    } else {
                        if !p.enabled {
                            return Err("planInvalid");
                        }
                        p.skip_date = next.ok_or("noUpcoming")?.0.iso();
                        p.skip = true;
                    }
                }
                self.preference(c, true)?;
            }
            Key(k) => {
                if self.dialog == Some(Dialog::Import) && (2000..2015).contains(&k) {
                    self.toggle_xml(k)?;
                } else if self.dialog == Some(Dialog::Sync) && k >= 400 {
                    let panel = self
                        .panels
                        .get(k - 400)
                        .filter(|m| m.brightness.is_some() && !m.blocked)
                        .ok_or("monitorMissing")?;
                    self.put(0, panel.id.clone());
                } else if matches!(self.dialog, Some(Dialog::Profile(_)))
                    && (1..=self.panels.len()).contains(&k)
                {
                    self.pick_input(Some(k - 1))
                } else {
                    self.put(k, if self.field(k) == "1" { 0 } else { 1 });
                }
                self.nav_dirty = true;
            }
            Shortcut(i) => {
                if self.store.sandbox {
                    return Err("unavailable");
                }
                let p = &self.cfg.profiles[i];
                let file = shortcut::desktop(&p.id, &self.profile_name(p))?;
                self.notify("shortcutCreated", false);
                self.notice = self.notice.replace("{file}", &file);
            }
            PickProgram => self.open_programs()?,
            Programs(action) => self.program_action(action)?,
            LaunchApi => {
                let mut app = std::process::Command::new(
                    std::env::current_exe().map_err(|_| "apiLaunchError")?,
                );
                if self.store.sandbox {
                    app.arg("--sandbox");
                }
                app.args(["--api-test", &self.cfg.lang, &self.cfg.theme])
                    .spawn()
                    .map_err(|_| "apiLaunchError")?;
            }
            TryApi(i) => self.test_request(i)?,
        }
        if matches!(
            act,
            Nav(Page::Settings) | ModeSettings | Edit(Dialog::Session) | Open
        ) {
            self.refresh_autostart();
        }
        Ok(())
    }
}
