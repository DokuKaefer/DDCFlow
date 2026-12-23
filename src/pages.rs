use super::*;
use view::{Style::*, *};
impl Scene {
    pub fn profiles(&mut self, a: &App) {
        let (x, w) = (self.x, self.w);
        let r = x + w;
        let t = |k: &str| a.t(k);
        self.button(
            (r - 142, 26, 142, 36),
            t("addProfile"),
            "plus",
            Primary,
            Act::Edit(Dialog::Profile(a.cfg.profiles.len())),
        );
        self.button(
            (r - 449, 26, 295, 36),
            t("importButton"),
            "file-input",
            Plain,
            Act::Xml,
        );
        self.hint((x, 78, w, 27), t("intro"));
        let mut y = 119;
        for (i, p) in a.cfg.profiles.iter().enumerate() {
            self.panel((x, y, w, 116));
            self.sub((x + 20, y + 14, w - 356, 28), a.profile_name(p));
            let names = a
                .order()
                .iter()
                .filter_map(|&j| {
                    p.inputs
                        .get(&a.panels[j].id)
                        .copied()
                        .flatten()
                        .map(|n| format!("{} · {}", a.name(j), a.port(j, n)))
                })
                .collect::<Vec<_>>()
                .join("   /   ");
            self.hint((x + 20, y + 45, w - 40, 25), names);
            self.words(
                (x + 20, y + 74, w - 50, 26),
                &p.shortcut,
                13,
                600,
                self.colors.key,
            );
            for (n, (icon, label, action)) in [
                (
                    "square-arrow-out-up-right",
                    "desktopShortcut",
                    Act::Shortcut(i),
                ),
                ("star", "trayFavorite", Act::Favorite(i)),
                ("pencil", "editProfile", Act::Edit(Dialog::Profile(i))),
            ]
            .into_iter()
            .enumerate()
            {
                let b = self.button(
                    (r - 259 + n as i32 * 41, y + 11, 37, 35),
                    "",
                    icon,
                    if n == 1 { Star(p.favorite) } else { Icon },
                    action,
                );
                b.name = t(label).into();
            }
            self.button(
                (r - 133, y + 12, 114, 35),
                t("apply"),
                "chevron-right",
                Plain,
                Act::Run(i),
            )
            .enabled = a.can_write();
            y += 128;
        }
        if a.cfg.profiles.is_empty() {
            self.panel((x, y, w, 194));
            self.glyph((x + w / 2 - 20, y + 18, 40, 44), "layers", self.colors.key);
            self.shapes.push(Shape::Text(
                (x + 19, y + 70, w - 38, 33),
                t("empty").into(),
                18,
                600,
                self.colors.ink,
                DT_CENTER,
            ));
            if !a.templates().is_empty() {
                self.button(
                    (x + w / 2 - 214, y + 126, 192, 37),
                    t("try"),
                    "layers",
                    Plain,
                    Act::Edit(Dialog::Templates),
                );
            }
            self.button(
                (x + w / 2 - 12, y + 126, 226, 37),
                t("create"),
                "plus",
                Plain,
                Act::Edit(Dialog::Profile(0)),
            )
            .enabled = a.panels.iter().any(|m| !m.blocked && m.input.is_some());
            y += 200;
        }
        self.bottom = y + 50;
    }
    pub fn inputs(&mut self, a: &App) {
        let (x, w) = (self.x, self.w);
        let r = x + w;
        let t = |k: &str| a.t(k);
        self.button(
            (r - 213, 26, 213, 36),
            t("rescan"),
            "refresh-cw",
            Plain,
            Act::Refresh,
        );
        self.hint((x, 77, w, 27), t("sourceHint"));
        self.devices(a, 117);
        let at = a.selected;
        let d = &a.panels[at];
        let list = a.ports(at);
        let bottom = 308 + list.len() as i32 * 52;
        self.panel((x, 172, w, bottom - 172 + 92));
        self.sub(
            (x + 22, 188, w - 44, 27),
            format!("{}  ·  {} × {}", d.model, d.width, d.height),
        );
        self.line(x + 20, 228, w - 40);
        self.text((x + 22, 243, 210, 38), t("monitorName"));
        self.entry((x + 242, 243, w - 264, 38), a, 0, t("monitorName"));
        for (i, n) in list.iter().enumerate() {
            let y = 297 + 52 * i as i32;
            self.text(
                (x + 22, y, 210, 38),
                format!(
                    "{}   ·   0x{n:02X}  {}",
                    a.standard(*n),
                    if d.input == Some(*n as u32) {
                        "✓"
                    } else {
                        ""
                    }
                ),
            );
            self.entry(
                (
                    x + 242,
                    y,
                    w - 264 - if a.removable(*n) { 46 } else { 0 },
                    38,
                ),
                a,
                *n as usize + 1,
                t("portLabel"),
            );
            if a.removable(*n) {
                self.button(
                    (r - 59, y, 37, 37),
                    "",
                    "trash-2",
                    Icon,
                    Act::RemovePort(*n),
                )
                .name = format!("{} {}", t("remove"), a.standard(*n));
            }
        }
        self.line(x + 20, bottom - 4, w - 40);
        self.entry((x + 20, bottom + 18, 100, 38), a, 300, t("hex"));
        self.button(
            (x + 130, bottom + 18, 190, 38),
            t("addPort"),
            "plus",
            Plain,
            Act::AddPort,
        );
        self.button(
            (r - 148, bottom + 18, 128, 38),
            t("save"),
            "check",
            Primary,
            Act::CommitInputs,
        );
        self.hint((x + 20, bottom + 59, w - 40, 25), t("manual"));
        self.bottom = bottom + 94;
    }
    fn toggle(&mut self, a: &App, y: i32, label: &str, value: bool, action: Act) {
        let l = a.t(label);
        self.text((self.x + 21, y, self.w - 107, 35), l);
        self.button(
            (self.x + self.w - 73, y, 55, 35),
            l,
            "",
            Toggle(value),
            action,
        );
    }
    fn heading(&mut self, a: &App, y: i32, key: &str) {
        let icon = match key {
            "appearance" => "palette",
            "storage" => "hard-drive",
            "win" => "monitor",
            "languageHelp" => "languages",
            "integrations" => "plug",
            "backups" => "download",
            _ => "monitor-cog",
        };
        self.glyph((self.x + 20, y + 12, 21, 32), icon, self.colors.ink);
        self.sub((self.x + 52, y + 12, self.w - 73, 32), a.t(key));
        self.line(self.x + 21, y + 55, self.w - 42);
    }
    pub fn controls(&mut self, a: &App) {
        let (x, w) = (self.x, self.w);
        let r = x + w;
        let t = |k: &str| a.t(k);
        let cfg = &a.cfg;
        self.tabs(a, &["wheel", "groups", "symbols", "osd"], 79);
        let mut y = 134;
        match a.tab {
            0 => y = self.wheel_page(a, y),
            1 => {
                self.button(
                    (r - 161, 26, 161, 36),
                    t("newGroup"),
                    "plus",
                    Primary,
                    Act::Edit(Dialog::Group(cfg.groups.len())),
                );
                self.hint((x, y, w, 29), t("groupExample"));
                y += 42;
                for (i, g) in cfg.groups.iter().enumerate() {
                    self.panel((x, y, w, 88));
                    self.sub((x + 20, y + 12, w - 200, 26), &g.name);
                    self.hint(
                        (x + 20, y + 42, w - 180, 26),
                        a.order()
                            .into_iter()
                            .filter(|&j| g.members.contains(&a.panels[j].id))
                            .map(|j| a.name(j))
                            .collect::<Vec<_>>()
                            .join(" · "),
                    );
                    self.button(
                        (r - 148, y + 25, 128, 36),
                        t("edit"),
                        "pencil",
                        Plain,
                        Act::Edit(Dialog::Group(i)),
                    );
                    y += 102;
                }
                if cfg.groups.is_empty() {
                    self.hint((x, y, w, 45), t("noGroups"))
                }
            }
            2 => y = self.symbol_page(a, y),
            _ => y = self.osd_page(a, y),
        }
        self.bottom = y + 14;
    }
    pub fn automation(&mut self, a: &App) {
        let (x, w) = (self.x, self.w);
        let r = x + w;
        let t = |k: &str| a.t(k);
        let cfg = &a.cfg;
        self.button(
            (r - 156, 26, 156, 36),
            t("newPlan"),
            "plus",
            Primary,
            Act::Edit(Dialog::Schedule(cfg.plans.len())),
        );
        self.tabs(a, &["myPlans", "autoRules", "runHistory"], 79);
        let mut y = 134;
        if w < 696 {
            y += 45;
        }
        self.button(
            (r - 242, y - 55, 106, 36),
            t("location"),
            "map-pin",
            Plain,
            Act::Edit(Dialog::Location),
        );
        self.button(
            (r - 129, y - 55, 129, 36),
            t("vacation"),
            "history",
            Plain,
            Act::Edit(Dialog::Vacation),
        );
        match a.tab {
            0 => {
                let upcoming = a.upcoming();
                self.panel((x, y, w, 82));
                self.glyph((x + 18, y + 21, 28, 40), "clock", self.colors.key);
                self.words(
                    (x + 58, y + 10, w - 260, 25),
                    t(if cfg.plans.is_empty() {
                        "noPlans"
                    } else {
                        "upNext"
                    }),
                    13,
                    500,
                    self.colors.muted,
                );
                self.sub(
                    (x + 58, y + 34, w - 265, 32),
                    upcoming
                        .as_ref()
                        .map(|(_, text)| text.as_str())
                        .unwrap_or_else(|| t("noUpcoming")),
                );
                self.button(
                    (r - 194, y + 22, 174, 36),
                    t(if cfg.pause == today().0 {
                        "resume"
                    } else {
                        "pauseDay"
                    }),
                    if cfg.pause == today().0 {
                        "play"
                    } else {
                        "pause"
                    },
                    Plain,
                    Act::Toggle("pause"),
                );
                y += 97;
                for (i, p) in cfg.plans.iter().enumerate() {
                    self.panel((x, y, w, 95));
                    let time = if p.sun == 0 {
                        p.time.clone()
                    } else {
                        t(if p.sun < 0 { "sunrise" } else { "sunset" }).to_string()
                    };
                    let days = if !p.date.is_empty() {
                        p.date.clone()
                    } else if p.days == 31 {
                        t("weekdays").to_owned()
                    } else if p.days == 127 {
                        t("everyDay").to_owned()
                    } else {
                        ["mon", "tue", "wed", "thu", "fri", "sat", "sun"]
                            .into_iter()
                            .enumerate()
                            .filter(|(j, _)| p.days & (1 << j) != 0)
                            .map(|(_, k)| t(k))
                            .collect::<Vec<_>>()
                            .join(" ")
                    };
                    let col = if p.enabled {
                        self.colors.ink
                    } else {
                        self.colors.muted
                    };
                    self.words(
                        (x + 19, y + 13, 142, 35),
                        time,
                        if p.sun == 0 { 21 } else { 14 },
                        600,
                        col,
                    );
                    self.hint((x + 19, y + 49, 144, 31), days);
                    self.glyph(
                        (x + 163, y + 28, 28, 36),
                        if !p.profile.is_empty() {
                            "layers"
                        } else if p.levels[2].is_some() {
                            "volume-2"
                        } else {
                            "sun"
                        },
                        self.colors.key,
                    );
                    self.words((x + 202, y + 13, w - 522, 27), &p.name, 15, 600, col);
                    let detail = if !p.profile.is_empty() {
                        a.profile_label(&p.profile)
                    } else {
                        let changes = p
                            .levels
                            .iter()
                            .enumerate()
                            .filter_map(|(j, v)| v.map(|n| format!("{} {n} %", t(LEVELS[j]))))
                            .collect::<Vec<_>>()
                            .join(" · ");
                        format!("{} · {changes}", a.target_name(&p.target))
                    };
                    self.hint((x + 202, y + 41, w - 523, 43), detail);
                    self.button(
                        (r - 312, y + 29, 156, 36),
                        t(if p.skip { "resume" } else { "skipOnce" }),
                        "",
                        Plain,
                        Act::Skip(i),
                    );
                    self.button(
                        (r - 147, y + 29, 62, 36),
                        t("edit"),
                        "",
                        Plain,
                        Act::Edit(Dialog::Schedule(i)),
                    );
                    self.button(
                        (r - 75, y + 29, 55, 36),
                        &p.name,
                        "",
                        Toggle(p.enabled),
                        Act::Enable(i),
                    );
                    y += 108;
                }
                self.hint((x, y, w, 46), t("scheduleHint"));
                y += 50;
            }
            1 => {
                self.panel((x, y, w, 98));
                self.sub((x + 21, y + 15, w - 200, 29), t("programRules"));
                self.hint(
                    (x + 21, y + 46, w - 181, 41),
                    t(if cfg.profiles.is_empty() {
                        "needProfile"
                    } else {
                        "programHint"
                    }),
                );
                self.button(
                    (r - 150, y + 19, 129, 34),
                    t("newRule"),
                    "plus",
                    Plain,
                    Act::Edit(Dialog::Rule(cfg.rules.len())),
                )
                .enabled = !cfg.profiles.is_empty();
                y += 112;
                for (i, u) in cfg.rules.iter().enumerate() {
                    self.panel((x, y, w, 64));
                    self.text(
                        (x + 22, y + 13, w - 198, 37),
                        format!(
                            "{}  ·  {}  ·  {}",
                            u.program,
                            a.profile_label(&u.enter),
                            t(if u.enabled { "on" } else { "off" })
                        ),
                    );
                    self.button(
                        (r - 150, y + 13, 129, 36),
                        t("edit"),
                        "pencil",
                        Plain,
                        Act::Edit(Dialog::Rule(i)),
                    );
                    y += 76;
                }
                for (i, (key, hint, dialog)) in [
                    ("syncRule", "syncHint", Dialog::Sync),
                    ("sessionRules", "sessionHint", Dialog::Session),
                ]
                .into_iter()
                .enumerate()
                {
                    self.panel((x, y, w, 158));
                    self.glyph(
                        (x + 19, y + 14, 21, 32),
                        if i == 0 { "refresh-cw" } else { "power" },
                        self.colors.key,
                    );
                    self.sub((x + 49, y + 14, w - 425, 32), t(key));
                    if i == 0 {
                        self.button(
                            (r - 407, y + 16, 247, 34),
                            t("manageGroups"),
                            "layers",
                            Plain,
                            Act::ManageGroups,
                        );
                    }
                    self.button(
                        (r - 150, y + 16, 129, 34),
                        t("edit"),
                        "pencil",
                        Plain,
                        Act::Edit(dialog),
                    );
                    self.hint((x + 21, y + 55, w - 42, 48), t(hint));
                    self.line(x + 21, y + 109, w - 42);
                    let summary = if i == 0 {
                        cfg.sync
                            .as_ref()
                            .map(|(src, target)| {
                                format!(
                                    "{}   →   {}   ·   {}",
                                    a.target_name(src),
                                    a.target_name(target),
                                    t("syncEvery")
                                        .replace("{seconds}", &cfg.sync_seconds.to_string())
                                )
                            })
                            .unwrap_or_else(|| {
                                t(if cfg.groups.is_empty() {
                                    "groupFirst"
                                } else {
                                    "off"
                                })
                                .into()
                            })
                    } else {
                        format!(
                            "{}   ·   {}",
                            a.profile_label(&cfg.login),
                            a.profile_label(&cfg.shutdown)
                        )
                    };
                    self.text((x + 21, y + 113, w - 42, 34), summary);
                    y += 173;
                }
            }
            _ => {
                self.hint((x, y, w, 36), t("historyLimit"));
                y += 48;
                if cfg.history.is_empty() {
                    self.hint((x, y, w, 43), t("noHistory"))
                }
                for item in &cfg.history {
                    self.text((x, y, w, 35), item);
                    self.line(x, y + 36, w);
                    y += 37;
                }
            }
        }
        self.bottom = y + 15;
    }
    pub fn diagnostics(&mut self, a: &App) {
        let (x, w, c) = (self.x, self.w, self.colors);
        let r = x + w;
        let t = |k: &str| a.t(k);
        self.devices(a, 79);
        let d = a.current();
        let info = &a.info;
        let active = info.id == d.id;
        self.panel((x, 131, w, 309));
        self.glyph((x + 20, 147, 21, 30), "monitor", c.key);
        self.sub((x + 49, 147, w - 350, 28), &d.model);
        self.hint(
            (x + 49, 173, w - 332, 26),
            format!("Windows · {} × {}", d.width, d.height),
        );
        for (i, key) in ["quickVcp", "readAllVcp"].iter().enumerate() {
            self.button(
                (r - 295 + i as i32 * 140, 153, 131, 38),
                if i == 1 && a.progress.is_some() {
                    t("cancel")
                } else {
                    t(key)
                },
                if i == 0 {
                    "activity"
                } else if a.progress.is_some() {
                    "x"
                } else {
                    "refresh-cw"
                },
                if i == 0 { Plain } else { Primary },
                if i == 1 && a.progress.is_some() {
                    Act::StopBatch
                } else {
                    Act::Inspect(None, i == 1)
                },
            )
            .enabled = (!a.busy && !d.blocked) || (i == 1 && a.progress.is_some());
        }
        self.line(x + 20, 210, w - 40);
        let val = |v: Option<String>, demo: &str| {
            if a.real {
                v.unwrap_or("—".into())
            } else {
                demo.into()
            }
        };
        let ed = d.edid_info.as_ref();
        let col = (w - 40) / 4;
        for (i, (k, value)) in [
            (
                "edidVendor",
                val(ed.and_then(|m| m.manufacturer.clone()), "ABC"),
            ),
            (
                "edidMade",
                val(
                    ed.and_then(|m| {
                        m.year.map(|year| {
                            if let Some(week) = m.week {
                                t("edidWeek")
                                    .replace("{week}", &week.to_string())
                                    .replace("{year}", &year.to_string())
                            } else if m.model_year {
                                format!("{} {}", t("edidModelYear"), year)
                            } else {
                                year.to_string()
                            }
                        })
                    }),
                    &t("edidWeek")
                        .replace("{week}", "12")
                        .replace("{year}", "2023"),
                ),
            ),
            (
                "edidPanel",
                val(
                    ed.and_then(|m| m.size_cm.map(|(w, h)| format!("{w} × {h} cm"))),
                    "60 × 34 cm",
                ),
            ),
            (
                "serial",
                if !a.reveal {
                    "••••••••".into()
                } else if !a.real {
                    "DEMO-01".into()
                } else if d.unit_code.is_empty() {
                    "—".into()
                } else {
                    d.unit_code.clone()
                },
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let bx = x + 21 + col * i as i32;
            self.hint((bx, 222, col - 5, 24), t(k));
            self.text((bx, 245, col - if i == 3 { 40 } else { 5 }, 25), value);
            if i == 3 {
                self.button((bx + col - 36, 241, 32, 31), "", "eye", Icon, Act::Reveal)
                    .name = t(if a.reveal {
                    "maskSerial"
                } else {
                    "revealSerial"
                })
                .into();
            }
        }
        self.line(x + 20, 282, w - 40);
        self.words(
            (x + 21, 289, w - 42, 33),
            format!(
                "DDC/CI   ·   {}      {}  {}/4      {}  {}",
                t(if d.blocked {
                    "notread"
                } else if d.input.is_none() {
                    "unknown"
                } else {
                    "ddcReady"
                }),
                t("basics"),
                engine::levels(d).iter().flatten().count() + usize::from(d.input.is_some()),
                t("advertised"),
                if active { info.codes.len() } else { 0 }
            ),
            13,
            500,
            c.key,
        );
        if let Some(total) = a.progress {
            let status = if total == 0 {
                t("batchWaiting").into()
            } else {
                t("batchProgress")
                    .replace("{done}", &info.values.len().to_string())
                    .replace("{total}", &total.to_string())
            };
            self.hint((r - 232, 289, 208, 33), status);
        }
        let cell = (w - 35) / 5;
        for (i, (key, n)) in [
            ("usageHours", 192),
            ("trayInput", 96),
            ("monitorHz", 174),
            ("firmware", 201),
            ("vcpVersion", 223),
        ]
        .into_iter()
        .enumerate()
        {
            let left = x + 21 + i as i32 * cell;
            self.shapes
                .push(Shape::Panel((left, 329, cell - 8, 70), c.bg, c.edge, 10));
            self.glyph(
                (left + 8, 336, 17, 24),
                ["clock", "cable", "activity", "monitor", "settings"][i],
                c.key,
            );
            self.hint((left + 30, 336, cell - 38, 24), t(key));
            self.words(
                (left + 11, 358, cell - 17, 30),
                a.reading(n),
                17,
                600,
                if i == 0 { c.key } else { c.ink },
            );
        }
        self.button(
            (x + 12, 404, 226, 30),
            t("moreMonitorInfo"),
            "chevron-down",
            Flat,
            Act::More,
        );
        self.button(
            (r - 365, 404, 355, 30),
            t("diagReport"),
            "copy",
            Flat,
            Act::Copy,
        );
        let mut y = 454;
        if a.more {
            self.panel((x, y, w, 75));
            for (i, (label, n)) in [
                ("vcpB6", 182),
                ("osdLang", 204),
                ("powerMode", 214),
                ("hFrequency", 172),
            ]
            .into_iter()
            .enumerate()
            {
                self.hint((x + 21 + i as i32 * col, y + 9, col, 23), t(label));
                self.text((x + 21 + i as i32 * col, y + 35, col, 25), a.reading(n));
            }
            y += 89;
        }
        let mut codes = if active { info.codes.clone() } else { vec![] };
        if active {
            codes.extend(info.values.keys());
            codes.sort();
            codes.dedup();
        }
        self.panel((x, y, w, 175 + codes.len() as i32 * 39));
        self.glyph((x + 18, y + 20, 22, 37), "search", c.key);
        self.sub((x + 49, y + 20, w - 332, 37), t("vcpExplorer"));
        self.entry((r - 269, y + 20, 125, 38), a, 0, t("vcpCode"));
        self.button(
            (r - 132, y + 20, 110, 38),
            t("readCode"),
            "",
            Plain,
            Act::Manual,
        );
        self.hint((x + 22, y + 60, w - 44, 28), t("vcpHint"));
        self.hint((x + 22, y + 85, w - 44, 37), t("batchHint"));
        self.line(x + 22, y + 122, w - 44);
        for (n, k) in [
            (21, "vcpCode"),
            (100, "vcpFeature"),
            (w - 260, "advertised"),
            (w - 167, "vcpResult"),
        ] {
            self.hint((x + n, y + 122, 120, 39), t(k));
        }
        y += 161;
        for n in codes {
            self.line(x + 21, y, w - 42);
            self.words((x + 21, y, 78, 38), format!("0x{n:02X}"), 13, 600, c.key);
            self.text((x + 100, y, w - 370, 38), a.feature(n));
            self.hint(
                (r - 260, y, 85, 38),
                if info.codes.contains(&n) {
                    t("listed")
                } else {
                    "—"
                },
            );
            if let Some(reason) = commands::restriction(n) {
                self.hint((r - 167, y, 150, 38), t(reason));
            } else {
                self.text((r - 167, y, 111, 38), a.reading(n));
                self.button(
                    (r - 54, y + 2, 33, 33),
                    "",
                    "refresh-cw",
                    Icon,
                    Act::Inspect(Some(n), false),
                )
                .name = format!("{} 0x{n:02X}", t("readCode"));
            }
            y += 39;
        }
        self.bottom = y + 17;
    }
    pub fn settings(&mut self, a: &App) {
        let (x, w) = (self.x, self.w);
        let r = x + w;
        let t = |k: &str| a.t(k);
        let cfg = &a.cfg;
        self.panel((x, 79, w, 287));
        self.heading(a, 79, "appearance");
        self.text((x + 21, 149, 200, 39), t("language"));
        let name = a.languages.label(&cfg.lang);
        self.button(
            (r - 196, 150, 175, 39),
            name,
            "",
            Drop,
            Act::Choice("language"),
        );
        self.hint((x + 21, 191, w - 42, 26), t("help"));
        self.text((x + 21, 223, 180, 38), t("theme"));
        for (i, k) in ["system", "light", "dark"].iter().enumerate() {
            self.button(
                (r - 359 + i as i32 * 115, 223, 109, 36),
                t(k),
                ["sun-moon", "sun", "moon"][i],
                Tab(cfg.theme == *k),
                Act::Set("theme", i),
            );
        }
        self.toggle(
            a,
            283,
            "showChangelogOnUpdate",
            cfg.show_changes,
            Act::Toggle("showChangelogOnUpdate"),
        );
        self.hint((x + 21, 317, w - 42, 28), t("changelogOnUpdateHint"));
        self.panel((x, 384, w, 215));
        self.heading(a, 384, "storage");
        self.glyph((r - 178, 396, 21, 32), "hard-drive", self.colors.key);
        self.words(
            (r - 145, 396, 130, 32),
            t(if a.store.portable {
                "portable"
            } else {
                "userFolder"
            }),
            12,
            600,
            self.colors.key,
        );
        self.toggle(
            a,
            455,
            "portableMode",
            a.store.portable,
            Act::Toggle("portable"),
        );
        self.hint(
            (x + 21, 490, w - 42, 36),
            t(if a.store.portable {
                "portableHint"
            } else {
                "userFolderHint"
            }),
        );
        self.hint((x + 21, 535, w - 295, 23), t("configFile"));
        self.text(
            (x + 21, 557, w - 295, 22),
            if a.real {
                "windows.json"
            } else {
                "simulator.json"
            },
        );
        self.button(
            (r - 268, 538, 247, 38),
            t("openConfig"),
            "folder-open",
            Plain,
            Act::Folder,
        );
        self.panel((x, 617, w, 136));
        self.heading(a, 617, "languageHelp");
        self.hint((x + 21, 681, w - 210, 60), t("languageTip"));
        self.button(
            (r - 168, 689, 147, 36),
            t("reloadLanguages"),
            "refresh-cw",
            Plain,
            Act::Reload,
        );
        self.panel((x, 771, w, 191));
        self.heading(a, 771, "mode");
        self.text(
            (x + 21, 839, w - 296, 36),
            t(if !a.real {
                "sandboxHint"
            } else if a.unlocked {
                "activeMode"
            } else {
                "readonly"
            }),
        );
        self.button(
            (r - 281, 839, 260, 36),
            t(if a.real { "simulation" } else { "firstStep" }),
            "",
            Plain,
            Act::Mode,
        );
        if a.real {
            self.button(
                (r - 281, 893, 260, 36),
                t(if a.unlocked { "readonly" } else { "unlock" }),
                "",
                Plain,
                Act::Unlock,
            );
            self.hint((x + 21, 885, w - 322, 61), t("unlockHint"));
        } else {
            self.button((r - 281, 892, 260, 36), t("scenario"), "", Drop, Act::Test);
            self.button(
                (x + 21, 892, 216, 36),
                t(if a.single { "allScreens" } else { "single" }),
                "",
                Plain,
                Act::ViewOne,
            );
        }
        self.panel((x, 980, w, 308));
        self.heading(a, 980, "win");
        for (i, (key, value)) in [
            ("direct", cfg.confirm),
            ("hide", cfg.hide),
            ("localKeys", cfg.shortcuts),
            ("auto", a.autostart),
        ]
        .into_iter()
        .enumerate()
        {
            self.toggle(a, 1048 + 45 * i as i32, key, value, Act::Toggle(key));
        }
        self.button(
            (x + 21, 1235, 154, 36),
            t("inTray"),
            "panel-bottom",
            Plain,
            Act::Hide,
        );
        self.button((r - 161, 1235, 140, 36), t("appQuit"), "", Plain, Act::Quit);
        self.panel((x, 1306, w, 279));
        self.heading(a, 1306, "integrations");
        self.toggle(a, 1372, "localApi", cfg.api, Act::Toggle("localApi"));
        self.hint((x + 21, 1409, w - 42, 46), t("apiHint"));
        self.button(
            (x + 21, 1460, 184, 36),
            t("apiOpen"),
            "",
            Plain,
            Act::LaunchApi,
        );
        self.hint((x + 222, 1460, w - 243, 36), t("pipeAddress"));
        self.hint((x + 21, 1506, w - 42, 66), t("deckHint"));
        self.panel((x, 1603, w, 201));
        self.heading(a, 1603, "backups");
        self.hint((x + 21, 1668, w - 42, 60), t("backupHint"));
        self.button(
            (x + 21, 1743, 204, 37),
            t("backupExport"),
            "download",
            Plain,
            Act::Export,
        );
        self.button(
            (x + 239, 1743, 204, 37),
            t("backupImport"),
            "upload",
            Plain,
            Act::Import,
        );
        self.bottom = 1804;
    }
    pub fn news(&mut self, a: &App) {
        let t = |k: &str| a.t(k);
        let (x, w, c) = (self.x, self.w, self.colors);
        let right = x + w;
        self.glyph((right - 285, 27, 24, 34), "search", c.muted);
        self.entry((right - 256, 25, 220, 38), a, 0, t("searchHistory"));
        self.button(
            (right - 34, 27, 34, 34),
            "",
            "x",
            Icon,
            Act::HistoryEntry(2),
        )
        .name = t("clearSearch").into();
        let filter = a.field(0).trim().to_lowercase();
        let mut y = 82;
        let left = x + 27;
        let width = w - 27;
        for (i, (version, title, labels)) in [
            (
                env!("CARGO_PKG_VERSION"),
                "newsTitle",
                &[
                    "newsLook",
                    "newsTray",
                    "newsRead",
                    "newsInspect",
                    "newsRules",
                ][..],
            ),
            ("0.1.0", "newsStart", &["newsDemo"][..]),
        ]
        .into_iter()
        .enumerate()
        {
            let headline = t("releaseVersion").replace("{version}", version);
            if !filter.is_empty()
                && !headline.to_lowercase().contains(&filter)
                && !t(title).to_lowercase().contains(&filter)
                && !labels.iter().any(|k| t(k).to_lowercase().contains(&filter))
            {
                continue;
            }
            let expanded = !filter.is_empty() || (a.field(i + 1) == "1") != (i == 0);
            let height = if expanded {
                115 + labels.len() as i32 * 58 + if i == 0 { 70 } else { 34 }
            } else {
                97
            };
            self.shapes.push(Shape::Panel(
                (x + 4, y + 29, 1, height + 16),
                c.edge,
                c.edge,
                0,
            ));
            self.shapes.push(Shape::Dot(
                x + 4,
                y + 33,
                if i == 0 { c.key } else { c.muted },
            ));
            self.panel((left, y, width, height));
            self.words((left + 22, y + 13, 127, 28), headline, 13, 600, c.ink);
            if i == 0 {
                self.glyph((left + 145, y + 13, 21, 28), "check-check", c.key);
                self.words(
                    (left + 174, y + 13, 180, 28),
                    t("installed"),
                    13,
                    600,
                    c.key,
                );
            }
            self.words(
                (left + 22, y + 40, width - 94, 41),
                t(title),
                20,
                600,
                c.ink,
            );
            self.button(
                (right - 54, y + 28, 37, 37),
                "",
                if expanded {
                    "chevron-up"
                } else {
                    "chevron-down"
                },
                Icon,
                Act::HistoryEntry(i),
            )
            .name = t(title).into();
            if expanded {
                self.line(left + 1, y + 93, width - 2);
                let mut row = y + 106;
                for (j, key) in labels.iter().enumerate() {
                    if j == 0 || j == 2 {
                        let improved = i == 0 && j == 0;
                        self.glyph(
                            (left + 20, row, 20, 29),
                            if improved { "settings" } else { "plus" },
                            c.key,
                        );
                        self.words(
                            (left + 48, row, width - 80, 29),
                            t(if improved { "newsFix" } else { "newsAdd" }),
                            14,
                            600,
                            c.key,
                        );
                        row += 34;
                    }
                    self.shapes.push(Shape::Dot(left + 34, row + 13, c.muted));
                    self.text((left + 51, row, width - 77, 52), t(key));
                    row += 58;
                }
            }
            y += height + 16;
        }
        if y == 82 {
            self.panel((left, y, width, 120));
            self.sub((left + 22, y + 15, width - 42, 40), t("noChanges"));
            self.hint((left + 22, y + 56, width - 42, 34), t("searchAgain"));
            y += 132;
        }
        self.bottom = y;
    }
}
