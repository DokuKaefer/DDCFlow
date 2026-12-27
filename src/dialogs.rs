use super::*;
use view::{Style::*, *};
impl Scene {
    pub fn dialog(&mut self, a: &App, d: Dialog) {
        use Dialog::*;
        if let Some(list) = &a.program_list {
            self.program_dialog(a, list);
            return;
        }
        let t = |k: &str| a.t(k);
        let cfg = &a.cfg;
        let (title, existing) = match d {
            Templates => ("templates", false),
            Profile(i) => {
                if i < cfg.profiles.len() {
                    ("editProfile", true)
                } else {
                    ("addProfile", false)
                }
            }
            Group(i) => {
                if i < cfg.groups.len() {
                    ("editGroup", true)
                } else {
                    ("newGroup", false)
                }
            }
            Schedule(i) => {
                if i < cfg.plans.len() {
                    ("editPlan", true)
                } else {
                    ("newPlan", false)
                }
            }
            Rule(i) => ("programRules", i < cfg.rules.len()),
            Sync => ("syncRule", false),
            Location => ("location", false),
            Vacation => ("vacation", false),
            Session => ("sessionRules", false),
            Restore => ("backupPreview", false),
            Power => ("powerControl", false),
            HistoryRestore => ("restoreValue", false),
            UpdateConsent { .. } => ("updateConsent", false),
            Import => ("importTitle", false),
            Api => ("apiTool", false),
        };
        let existing_group = match d {
            Group(i) => cfg.groups.get(i),
            _ => None,
        };
        let locked = existing_group.is_some_and(|g| cfg.has_binding(&g.id));
        let syncing =
            existing_group.is_some_and(|g| cfg.sync.as_ref().is_some_and(|(_, id)| g.id == *id));
        if a.delete_pending
            && let Some((ask, name, dependent)) = a.deletion()
        {
            let w = (self.w - 32).min(490);
            let x = (self.w - w) / 2;
            let h = 202 + if dependent { 65 } else { 0 } + if syncing { 52 } else { 0 };
            let y = ((self.h - h) / 2).max(16);
            self.panel((x, y, w, h));
            self.words(
                (x + 25, y + 17, w - 85, 37),
                t(title),
                19,
                650,
                self.colors.ink,
            );
            self.button((x + w - 60, y + 16, 35, 35), "", "x", Icon, Act::Cancel)
                .name = t("cancel").into();
            self.words(
                (x + 25, y + 66, w - 50, 55),
                if existing_group.is_some() {
                    t("deleteGroupHint").replace("{name}", &name)
                } else {
                    format!("{} · {}", t(ask), name)
                },
                16,
                600,
                self.colors.ink,
            );
            if dependent {
                self.hint((x + 25, y + 119, w - 50, 59), t("planDependency"));
            }
            if syncing {
                self.words(
                    (x + 25, y + h - 130, w - 50, 48),
                    t("syncDependency"),
                    13,
                    500,
                    self.colors.warn,
                );
            }
            self.button(
                (x + w - 259, y + h - 61, 101, 36),
                t("back"),
                "",
                Plain,
                Act::Cancel,
            );
            self.button(
                (x + w - 148, y + h - 61, 123, 36),
                t("delete"),
                "trash-2",
                Danger,
                Act::ConfirmRemove,
            );
            for n in &mut self.nodes {
                n.surface = self.colors.panel
            }
            self.bottom = y + h;
            return;
        }
        let w = (self.w - 32).min(if matches!(d, Group(_) | Sync | Restore | Import | Api) {
            840
        } else if matches!(d, Vacation | Schedule(_)) {
            550
        } else if matches!(d, Profile(_) | HistoryRestore) {
            490
        } else {
            620
        });
        let x = self.x + (self.w - w) / 2;
        let top = if matches!(d, Vacation | Schedule(_)) || d.is_confirmation() {
            0
        } else if let Profile(i) = d {
            let count =
                a.panels.iter().filter(|d| !d.blocked).count() + a.offline_assignments(i).len();
            ((self.h - 434 - count as i32 * 48 - if a.field(100).is_empty() { 0 } else { 32 }) / 2)
                .max(16)
        } else if d == Sync || self.h < 720 {
            18
        } else if matches!(d, Group(_)) {
            ((self.h - 549) / 2).max(16)
        } else {
            68
        };
        let pos = self.shapes.len();
        let left = x + 25;
        let r = x + w - 25;
        let fw = w - 50;
        let mut y = top + 66;
        self.words(
            (left, top + 17, fw - 42, 37),
            t(title),
            19,
            650,
            self.colors.ink,
        );
        self.button((r - 35, top + 16, 35, 35), "", "x", Icon, Act::Cancel)
            .name = t("cancel").into();
        let pair = |v: &mut Self, y: i32, l: &str, i: usize| {
            v.text((left, y, 178, 38), t(l));
            v.entry((left + 181, y, fw - 181, 38), a, i, t(l));
        };
        let pick = |v: &mut Self, y: i32, k: &'static str, text: String| {
            v.text((left, y, 178, 37), t(k));
            v.button(
                (left + 181, y, fw - 181, 37),
                text,
                "",
                Drop,
                Act::Choice(k),
            );
        };
        match d {
            Templates => {
                self.hint((left, y, fw, 46), t("example"));
                y += 56;
                for (n, name) in a.templates() {
                    self.line(left, y, fw);
                    self.sub((left, y + 6, fw, 27), name);
                    let labels = a
                        .order()
                        .iter()
                        .filter(|&&i| !a.panels[i].blocked)
                        .map(|&i| format!("{} · {}", a.name(i), a.port(i, n)))
                        .collect::<Vec<_>>()
                        .join("   /   ");
                    self.hint((left, y + 35, fw, 40), labels);
                    y += 78;
                }
            }
            Profile(_) | Group(_) => {
                let group = matches!(d, Group(_));
                let label = t(if group { "groupName" } else { "profileName" });
                let warning = a.limit_field == Some(0);
                self.text((left, y, if warning { 143 } else { fw - 68 }, 23), label);
                if warning {
                    self.shapes.push(Shape::Text(
                        (left + 145, y, fw - 215, 24),
                        a.notice.clone(),
                        12,
                        500,
                        self.colors.warn,
                        DT_RIGHT,
                    ));
                }
                self.counter(a, 0, r, y);
                self.entry((left, y + 27, fw, 39), a, 0, label);
                self.nodes.last_mut().unwrap().cue = t(if group {
                    "groupPlaceholder"
                } else {
                    "placeholder"
                })
                .into();
                y += 83;
                if group && a.sync_fields.is_some() {
                    self.hint((left, y, fw, 38), t("groupStaged"));
                    y += 43;
                }
                if group {
                    let selected = (1..=a.panels.len()).filter(|&i| a.field(i) == "1").count();
                    self.hint((left, y, fw - 143, 24), t("pickMembers"));
                    self.words(
                        (r - 125, y, 125, 24),
                        t("membersCount").replace("{count}", &selected.to_string()),
                        12,
                        600,
                        self.colors.key,
                    );
                } else {
                    self.sub((left, y, fw, 24), t("assign"));
                }
                y += 31;
                if group {
                    self.diagram(a, (left, y, fw, 273), false);
                    y += 294;
                    if let Some(g) = existing_group {
                        let plans = cfg
                            .plans
                            .iter()
                            .filter(|p| p.target == g.id)
                            .map(|p| p.name.as_str())
                            .collect::<Vec<_>>();
                        if !plans.is_empty() {
                            for line in paint::lines(
                                &format!("{} · {}", t("myPlans"), plans.join(", ")),
                                fw,
                            ) {
                                self.hint((left, y, fw, 23), line);
                                y += 23;
                            }
                        }
                        if syncing {
                            self.hint((left, y, fw, 35), t("syncDependency"));
                            y += 40;
                        }
                        if locked {
                            self.sub((left, y, fw - 240, 36), t("groupLocked"));
                            self.button(
                                (r - 230, y, 230, 36),
                                t("manageBindings"),
                                "mouse",
                                Plain,
                                Act::Tab(0),
                            )
                            .enabled = !a.nav_dirty;
                            y += 43;
                            let mut uses = Vec::new();
                            for (i, key, active) in [
                                (0, "trayWheel", cfg.tray_wheel),
                                (1, "globalWheel", cfg.global),
                            ] {
                                for b in cfg.bindings[i].iter().filter(|b| b.target == g.id) {
                                    uses.push((
                                        format!(
                                            "{} · {} · {}",
                                            t(key),
                                            a.combination(b.mods),
                                            t(LEVELS[b.field])
                                        ),
                                        active,
                                    ));
                                }
                            }
                            if cfg.target == g.id {
                                uses.push((
                                    format!("{} · {}", t("middleClick"), t(LEVELS[cfg.field])),
                                    cfg.middle && cfg.tray_wheel,
                                ));
                            }
                            for (mut text, active) in uses {
                                if !active {
                                    text.push_str(&format!(" · {}", t("bindingInactive")));
                                }
                                self.hint((left, y, fw, 26), text);
                                y += 28;
                            }
                            self.hint(
                                (left, y, fw, 44),
                                t(if a.nav_dirty {
                                    "groupSaveFirst"
                                } else {
                                    "groupUsed"
                                }),
                            );
                            y += 49;
                        }
                    }
                } else {
                    for i in a.order().into_iter().filter(|&j| !a.panels[j].blocked) {
                        self.text((left, y, 164, 37), a.name(i));
                        let n = a.field(i + 1).parse::<u8>().unwrap_or_default();
                        self.button(
                            (left + 176, y, fw - 176, 37),
                            if n == 0 {
                                t("keep").into()
                            } else {
                                if a.ports(i).contains(&n) {
                                    a.describe(i, n, false)
                                } else {
                                    format!("{} · {}", a.standard(n), t("unavailable"))
                                }
                            },
                            "",
                            Drop,
                            Act::Key(i + 1),
                        );
                        y += 48;
                    }
                    if let Profile(i) = d {
                        for (j, (id, _)) in a.offline_assignments(i).into_iter().enumerate() {
                            if a.field(1000 + j) == "1" {
                                continue;
                            }
                            let title = a
                                .cfg
                                .devices
                                .get(&id)
                                .map(|d| d.name.as_str())
                                .filter(|s| !s.is_empty())
                                .unwrap_or_else(|| t("monitor"));
                            self.hint(
                                (left, y, fw - 120, 36),
                                format!("{} · {}", title, t("offline")),
                            );
                            self.button(
                                (r - 115, y, 115, 36),
                                t("remove"),
                                "",
                                Flat,
                                Act::ForgetInput(j),
                            );
                            y += 48;
                        }
                    }
                    self.text((left, y + 5, fw, 24), t("key"));
                    self.glyph((left, y + 33, 20, 38), "keyboard", self.colors.ink);
                    self.entry((left + 28, y + 33, fw - 28, 38), a, 100, t("key"));
                    self.nodes.last_mut().unwrap().cue = t("press").into();
                    if !a.field(100).is_empty() {
                        self.button(
                            (left, y + 74, 178, 28),
                            t("reset"),
                            "x",
                            Flat,
                            Act::ClearShortcut,
                        );
                        y += 32;
                    }
                    let hh = if paint::label_width(t("hotkeyHelp"), 12, 400) > fw {
                        40
                    } else {
                        25
                    };
                    self.words(
                        (left, y + 77, fw, hh),
                        t("hotkeyHelp"),
                        12,
                        400,
                        self.colors.muted,
                    );
                    y += 81 + hh;
                    self.button(
                        (left, y, fw, 35),
                        t("trayFavorite"),
                        "",
                        CheckBox(a.field(101) == "1"),
                        Act::Key(101),
                    );

                    y += 45;
                }
            }
            Schedule(i) => {
                y = self.schedule_editor(a, i, left, y);
            }
            Rule(_) | Session => {
                if d != Session {
                    self.text((left, y, fw - 68, 25), t("processName"));
                    self.counter(a, 0, r, y);
                    self.entry((left, y + 29, fw - 154, 37), a, 0, t("processName"));
                    self.nodes.last_mut().unwrap().cue = t("processExample").into();
                    self.button(
                        (r - 143, y + 29, 143, 37),
                        t("running"),
                        "search",
                        Plain,
                        Act::PickProgram,
                    );
                    y += 75;
                    self.button(
                        (left, y, 55, 35),
                        t("onMax"),
                        "",
                        Toggle(a.field(3) == "1"),
                        Act::Key(3),
                    );
                    self.text((left + 64, y, fw - 65, 35), t("onMax"));
                    y += 43;
                }
                for (i, k) in if d == Session {
                    [(1, "loginRule"), (2, "shutdownRule")]
                } else {
                    [(1, "enterRule"), (2, "exitRule")]
                } {
                    if d == Session {
                        pick(self, y, k, a.profile_label(a.field(i)));
                        y += 47;
                    } else {
                        let label = match (i, a.field(3) == "1") {
                            (1, true) => "onMax",
                            (1, false) => "onRun",
                            (_, true) => "onRestore",
                            _ => "onExit",
                        };
                        self.text((left, y, fw, 24), t(label));
                        self.button(
                            (left, y + 27, fw, 37),
                            a.profile_label(a.field(i)),
                            "",
                            Drop,
                            Act::Choice(k),
                        );
                        y += 74;
                    }
                }
                if d != Session {
                    self.button(
                        (left, y, 55, 35),
                        t("on"),
                        "",
                        Toggle(a.field(4) == "1"),
                        Act::Key(4),
                    );
                    self.text((left + 64, y, fw - 65, 35), t("on"));
                    y += 40;
                    self.hint((left, y, fw, 50), t("ruleWarning"));
                    y += 55;
                } else {
                    if !a.autostart {
                        self.hint((left, y, fw, 28), t("loginHint"));
                        y += 33;
                    }
                    if a.real {
                        self.hint((left, y, fw, 66), t("sessionAccess"));
                        y += 71;
                    }
                }
            }
            Sync => {
                self.sub((left, y, fw - 67, 36), t("syncEnabled"));
                self.button(
                    (r - 53, y, 53, 35),
                    t("syncEnabled"),
                    "",
                    Toggle(a.field(2) == "1"),
                    Act::Key(2),
                );
                y += 41;
                self.hint((left, y, fw, 44), t("syncHint"));
                y += 51;
                let col = (fw - 24) / 3;
                for (i, (k, value)) in [
                    (
                        "syncSource",
                        if a.field(0).is_empty() {
                            t("ruleOff").to_string()
                        } else if let Some(value) = a
                            .panels
                            .iter()
                            .find(|m| m.id == a.field(0) && !m.blocked)
                            .and_then(|m| m.brightness)
                        {
                            format!("{} · {value} %", a.target_name(a.field(0)))
                        } else {
                            a.target_name(a.field(0))
                        },
                    ),
                    (
                        "syncGroup",
                        if a.field(1).is_empty() {
                            t("ruleOff").into()
                        } else {
                            a.target_name(a.field(1))
                        },
                    ),
                    (
                        "syncInterval",
                        t("syncEvery").replace("{seconds}", a.field(3)),
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    let lx = left + i as i32 * (col + 12);
                    self.text((lx, y, col, 26), t(k));
                    self.button((lx, y + 28, col, 37), value, "", Drop, Act::Choice(k));
                }
                y += 77;
                self.hint((left, y, fw - 159, 46), t("syncGroupHint"));
                self.button(
                    (r - 141, y + 3, 141, 34),
                    t("newGroup"),
                    "plus",
                    Plain,
                    Act::NewSyncGroup,
                )
                .enabled = a
                    .panels
                    .iter()
                    .any(|m| !m.blocked && m.brightness.is_some());
                y += 50;
                self.diagram(a, (left, y, fw, 266), true);
                y += 274;
                let mut names = Vec::new();
                if !a.field(1).is_empty() {
                    for id in a
                        .members(a.field(1))
                        .iter()
                        .filter(|id| id.as_str() != a.field(0))
                    {
                        let mut name = a.target_name(id);
                        if !a
                            .panels
                            .iter()
                            .any(|m| m.id == *id && m.brightness.is_some() && !m.blocked)
                        {
                            name = format!("{name} ({})", t("unavailable"));
                        }
                        names.push(name);
                    }
                }
                let source = if a.field(0).is_empty() {
                    t("ruleOff").to_owned()
                } else {
                    a.target_name(a.field(0))
                };
                let target = if names.is_empty() {
                    t("ruleOff").to_owned()
                } else {
                    names.join(", ")
                };
                for text in paint::lines(
                    &format!(
                        "{} · {source}    →    {} · {target}",
                        t("syncSource"),
                        t("syncTarget")
                    ),
                    fw - 20,
                ) {
                    self.text((left, y, fw, 23), text);
                    y += 23;
                }
                self.hint((left, y, fw, 45), t("syncPreview"));
                y += 50;
                if !a.staged_groups.is_empty() {
                    let staged = a
                        .staged_groups
                        .iter()
                        .map(|g| g.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    for line in paint::lines(&format!("{} {staged}", t("groupStaged")), fw - 12) {
                        self.hint((left, y, fw, 21), line);
                        y += 21;
                    }
                }
            }
            Vacation => y = self.vacation_editor(a, left, y, fw),
            Location => {
                y = self.city_search(a, left, y, fw);
                pair(self, y, "latitude", 0);
                y += 51;
                pair(self, y, "longitude", 1);
                y += 51;
                self.hint((left, y, fw, 53), t("locationHint"));
                y += 60;
            }
            UpdateConsent { .. } => {
                for line in paint::lines(t("updatePrivacy"), fw - 6) {
                    self.text((left, y, fw, 22), line);
                    y += 22;
                }
                y += 12;
            }
            Power => {
                if let Some(req) = &a.power_question {
                    self.glyph((left, y, 22, 25), "power", self.colors.key);
                    let label = format!("{} · {}", t(req.action()), req.label);
                    for line in paint::styled_lines(&label, fw - 42, 15, 600) {
                        self.words((left + 32, y, fw - 32, 25), line, 15, 600, self.colors.ink);
                        y += 25;
                    }
                    for key in req.warnings(a) {
                        y += 10;
                        for line in paint::styled_lines(t(key), fw - 10, 14, 500) {
                            self.words(
                                (left, y, fw, 22),
                                line,
                                14,
                                500,
                                if key == "powerLast" {
                                    self.colors.warn
                                } else {
                                    self.colors.ink
                                },
                            );
                            y += 22;
                        }
                    }
                    y += 10;
                }
            }
            HistoryRestore => {
                if let Some(request) = &a.timeline.restore
                    && let Some(target) = request.entry.before
                {
                    let entry = &request.entry;
                    let label = a.history_name(&entry.device);
                    self.glyph((left, y, 22, 24), "monitor", self.colors.key);
                    for line in paint::lines(&label, fw - 40) {
                        self.words((left + 30, y, fw - 30, 24), line, 14, 600, self.colors.ink);
                        y += 24;
                    }
                    y += 8;
                    let question = t("restoreValueQuestion")
                        .replace("{field}", t(LEVELS[entry.field]))
                        .replace("{value}", &target.to_string())
                        .replace("{current}", &request.current.to_string());
                    for line in paint::lines(&question, fw - 6) {
                        self.text((left, y, fw, 22), line);
                        y += 22;
                    }
                    if entry.field == 0
                        && cfg
                            .sync
                            .as_ref()
                            .is_some_and(|(source, _)| source == &entry.device)
                    {
                        y += 12;
                        for line in paint::lines(t("restoreSyncHint"), fw - 6) {
                            self.words((left, y, fw, 22), line, 14, 400, self.colors.warn);
                            y += 22;
                        }
                    }
                    y += 12;
                }
            }
            Restore | Import => {
                y = self.preview_rows(a, (left, y, fw, 0));
            }
            Api => {
                self.hint((left, y, fw, 55), t("apiToolHint"));
                y += 64;
            }
        }
        let mut profile_valid = true;
        if let Profile(i) = d {
            let problem = a.profile_draft(i).err();
            profile_valid = problem.is_none();
            if let Some(key) = problem {
                self.words(
                    (left, y, fw, 28),
                    t(key),
                    13,
                    500,
                    if a.field(0).is_empty() {
                        self.colors.muted
                    } else {
                        self.colors.warn
                    },
                );
            }
            y += 28;
        }
        y += 12;
        if d == Vacation && a.cfg.vacation[1] >= today().0 {
            self.button(
                (left, y, 148, 36),
                t("remove"),
                "trash-2",
                Danger,
                Act::Date(datepick::Action::Clear),
            );
        }
        if existing {
            self.button(
                (left, y, 118, 36),
                t("delete"),
                "trash-2",
                Muted,
                Act::Remove,
            )
            .enabled = !locked;
        }
        self.button(
            (r - 217, y, 103, 36),
            t(if d == Api { "close" } else { "cancel" }),
            "",
            Plain,
            Act::Cancel,
        );
        if d == Import && !a.xml_ready() {
            self.nodes.last_mut().unwrap().rect.0 = r - 103;
        } else if d != Api {
            let (width, label) = if d == Templates {
                (197, t("accept").into())
            } else if d == Power
                && let Some(req) = &a.power_question
            {
                (156, t(req.action()).to_owned())
            } else if d.is_confirmation() {
                (132, t("proceed").to_owned())
            } else if d == Restore {
                (221, t("backupRestore").to_owned())
            } else if d == Import {
                let (count, _) = a.xml_selection();
                (
                    180,
                    t("importCommit").replace("{count}", &count.to_string()),
                )
            } else if a.sync_fields.is_some() {
                (195, t("useGroup").into())
            } else {
                (105, t("save").into())
            };
            self.nodes.last_mut().unwrap().rect.0 = r - width - 112;
            let button = self.button(
                (r - width, y, width, 36),
                label,
                "check",
                Primary,
                match d {
                    Power => Act::ConfirmPower,
                    HistoryRestore => Act::ConfirmRestore,
                    UpdateConsent { .. } => Act::ConfirmUpdates,
                    _ => Act::Save,
                },
            );
            button.enabled = profile_valid && (d != HistoryRestore || a.timeline.restore.is_some());
            if d == Power
                && let Some(req) = &a.power_question
            {
                let warnings = req
                    .warnings(a)
                    .into_iter()
                    .map(t)
                    .collect::<Vec<_>>()
                    .join(" ");
                button.name = format!("{} · {} · {}", t(req.action()), req.label, warnings);
                if req.darkens() {
                    button.style = Danger;
                    button.icon = "power";
                }
            }
            if matches!(d, UpdateConsent { .. }) {
                button.name = format!("{} · {} · {}", t("proceed"), t(title), t("updatePrivacy"));
            }
        }
        self.bottom = y + 59;
        if d == Vacation {
            self.nodes.last_mut().unwrap().enabled = a.vacation_dates().is_ok();
        }
        if d == Import && a.xml_ready() {
            self.nodes.last_mut().unwrap().enabled = a.xml_selection().1;
        }
        if let Schedule(i) = d {
            self.nodes.last_mut().unwrap().enabled =
                workspace::clean(a.field(0).trim(), workspace::NAME_LIMIT)
                    && a.preview_plan(i).is_ok();
        }
        for n in &mut self.nodes {
            n.surface = if matches!(n.action,Act::Date(action) if !matches!(action,datepick::Action::Clear | datepick::Action::Open(_)))
            {
                self.colors.side
            } else {
                self.colors.panel
            };
        }
        self.shapes.insert(
            pos,
            Shape::Panel(
                (x, top, w, self.bottom - top),
                self.colors.panel,
                self.colors.edge,
                14,
            ),
        );
        if matches!(d, Vacation | Schedule(_)) || d.is_confirmation() {
            let shift = ((self.h - self.bottom) / 2).max(12);
            for item in &mut self.shapes {
                item.shift(shift);
            }
            for item in &mut self.nodes {
                item.rect.1 += shift;
            }
            if let Some(r) = &mut self.calendar_area {
                r.1 += shift;
            }
            self.bottom += shift;
        }
    }
}

impl Scene {
    fn diagram(&mut self, a: &App, b: Rect, sync: bool) {
        let (x, y, w, h) = b;
        self.shapes.push(Shape::Grid(b));
        self.hint((x + 15, y + 9, w - 160, 30), a.t("layout"));
        self.button(
            (x + w - 141, y + 9, 126, 30),
            a.t("identify"),
            "scan",
            Plain,
            Act::Identify,
        );
        let screens: Vec<_> = a
            .panels
            .iter()
            .map(|m| Bounds {
                x: m.x,
                y: m.y,
                width: m.width,
                height: m.height,
            })
            .collect();
        let followers = if sync && !a.field(1).is_empty() {
            a.members(a.field(1))
        } else {
            vec![]
        };
        for (i, b) in monitor_core::fit(&screens, w - 36, h - 58)
            .into_iter()
            .enumerate()
        {
            let m = &a.panels[i];
            let checked = if sync {
                a.field(0) == m.id
            } else {
                a.field(i + 1) == "1"
            };
            let dest = !checked && followers.contains(&m.id);
            let label = if a.identifying {
                m.number.clone()
            } else if sync {
                format!(
                    "{}\n{}\n{}",
                    m.number,
                    a.t(if checked {
                        "syncSource"
                    } else if dest {
                        "syncTarget"
                    } else {
                        "unlinked"
                    }),
                    a.name(i)
                )
            } else {
                format!("{}\n{}\n{}", m.number, a.name(i), a.active(i))
            };
            let gap = if checked { 0 } else { 3 };
            let n = self.button(
                (
                    x + 18 + b.x + gap,
                    y + 46 + b.y + gap,
                    b.width - 2 * gap,
                    b.height - 2 * gap,
                ),
                label,
                "",
                if dest { Follower } else { Tile(i, checked) },
                Act::Key(if sync { 400 + i } else { i + 1 }),
            );
            n.enabled = !sync || (!m.blocked && m.brightness.is_some());
        }
    }
}
