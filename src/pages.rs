use super::*;
use view::{Style::*, *};

// Reuse the same line breaks when scrolling. Each fixed changelog key
// holds at most one layout, refreshed on resize or translation change.
#[derive(Default)]
pub struct NoteLines {
    width: i32,
    text: String,
    lines: Vec<String>,
}
impl NoteLines {
    fn layout(&mut self, text: &str, width: i32) -> &[String] {
        if self.width != width || self.text != text {
            self.width = width;
            text.clone_into(&mut self.text);
            self.lines = paint::lines(text, width);
        }
        &self.lines
    }
}
impl Scene {
    pub fn wrap_profile_actions(&self, a: &App) -> bool {
        self.w < 456 + paint::label_width(a.t("profiles"), 27, 650)
    }
    // Measure the columns once for this card. An omitted setting leaves
    // its cell empty instead of shifting the next value into that column.
    fn profile_rows(
        &mut self,
        a: &App,
        p: &workspace::Profile,
        left: i32,
        top: i32,
        area: i32,
    ) -> i32 {
        let mut changes = commands::profile_plan(p);
        let order = a.order();
        changes.sort_by_key(|op| {
            order
                .iter()
                .position(|&j| a.panels[j].id == op.id)
                .unwrap_or(usize::MAX)
        });
        let mut rows = Vec::new();
        let mut name_width = 56;
        let mut input_width = 0;
        let mut columns = [false; 3];
        for op in changes {
            let panel = order
                .iter()
                .copied()
                .find(|&j| a.panels[j].id == op.id && !a.panels[j].blocked);
            let label = panel
                .map(|j| a.name(j))
                .unwrap_or_else(|| a.offline_name(&op.id));
            let input = op.input.map(|n| {
                panel
                    .map(|j| a.port(j, n))
                    .or_else(|| a.cfg.devices.get(&op.id)?.labels.get(&n).cloned())
                    .unwrap_or_else(|| a.standard(n))
            });
            name_width = name_width.max(paint::label_width(&label, 13, 550) + 4);
            if let Some(text) = &input {
                input_width = input_width.max(paint::label_width(text, 13, 400) + 4);
            }
            for (show, level) in columns.iter_mut().zip(op.levels) {
                *show |= level.is_some();
            }
            rows.push((label, input, op.levels));
        }
        let arrow = if input_width > 0 { 36 } else { 0 };
        let text_room = area - arrow;
        name_width = name_width.min(text_room - input_width.min(text_room / 2));
        input_width = input_width.min(text_room - name_width);
        let source = left + name_width + arrow;
        let values = source + input_width + 16;
        let width = columns.iter().filter(|&&show| show).count() as i32 * 72;
        let stacked = values + width > left + area;
        let mut y = top;
        for (label, input, levels) in rows {
            let names = paint::styled_lines(&label, name_width, 13, 550);
            let mut lines = names.len().max(1);
            for (i, line) in names.into_iter().enumerate() {
                self.words(
                    (left, y + i as i32 * 20, name_width, 22),
                    line,
                    13,
                    550,
                    self.colors.ink,
                );
            }
            if let Some(input) = input {
                self.glyph((source - 26, y, 16, 22), "arrow-right", self.colors.muted);
                let inputs = paint::styled_lines(&input, input_width, 13, 400);
                lines = lines.max(inputs.len());
                for (i, line) in inputs.into_iter().enumerate() {
                    self.hint((source, y + i as i32 * 20, input_width, 22), line);
                }
            }
            let mut row_height = lines as i32 * 20 + 2;
            let (mut x, value_y) = if stacked && levels.iter().any(Option::is_some) {
                row_height += 23;
                (left + 12, y + row_height - 22)
            } else {
                (values, y)
            };
            for (k, level) in levels.into_iter().enumerate() {
                if let Some(n) = level {
                    self.profile_value(x, value_y, k, n);
                }
                if columns[k] {
                    x += 72;
                }
            }
            y += row_height + 6;
        }
        (y - top - 6).max(22)
    }
    pub fn profiles(&mut self, a: &App) {
        let wrap = self.wrap_profile_actions(a);
        let extra = if wrap { 46 } else { 0 };
        let (x, w) = (self.x, self.w);
        let r = x + w;
        let t = |k: &str| a.t(k);
        self.button(
            (r - 120, self.top() + extra, 120, 36),
            t("addProfile"),
            "plus",
            Primary,
            Act::Edit(Dialog::Profile(a.cfg.profiles.len())),
        )
        .enabled = a.panels.iter().any(|d| !d.blocked);
        self.button(
            (r - 282 - if wrap { 0 } else { 132 }, self.top(), 282, 36),
            t("importButton"),
            "file-input",
            Plain,
            Act::Xml,
        );
        let intro = if a.cfg.profiles.is_empty() {
            t("intro").into()
        } else {
            format!("{} {}", t("intro"), t("favoriteHint"))
        };
        let intro_height = if (intro.chars().count() as i32 * 7) > w {
            44
        } else {
            25
        };
        let first = self.row_start() + extra - 2;
        self.hint((x, first, w, intro_height), intro);
        let mut y = first + intro_height + self.gap() - 1;
        for (i, p) in a.cfg.profiles.iter().enumerate() {
            let name = a.profile_name(p);
            let area = w - 254;
            let start = self.shapes.len();
            let height = 103 + self.profile_rows(a, p, x + 21, y + 46, area);
            self.panel((x, y, w, height));
            self.shapes[start..].rotate_right(1);
            let localized = p
                .shortcut
                .split('+')
                .map(|s| match s.to_ascii_lowercase().as_str() {
                    "ctrl" | "strg" => t("ctrlKey"),
                    "shift" | "umschalt" => t("shiftKey"),
                    "alt" => t("altKey"),
                    _ => s,
                })
                .collect::<Vec<_>>()
                .join("+");
            let shortcut = localized.as_str();
            let badge = if shortcut.is_empty() {
                0
            } else {
                (shortcut.chars().count() as i32 * 7 + 16).min(area / 2)
            };
            let nw = (area - badge - 12).max(64);
            self.sub((x + 21, y + 15, nw, 28), &name);
            if badge > 0 {
                let b = x + 31 + (name.chars().count() as i32 * 9).min(nw);
                self.shapes.push(Shape::Panel(
                    (b, y + 18, badge, 23),
                    self.colors.side,
                    self.colors.edge,
                    5,
                ));
                self.words(
                    (b + 7, y + 18, badge - 10, 23),
                    shortcut,
                    12,
                    550,
                    self.colors.ink,
                );
            }
            let link = t("desktopShortcut");
            self.button(
                (
                    x + 14,
                    y + height - 49,
                    (link.chars().count() as i32 * 7 + 39).min(area),
                    31,
                ),
                link,
                "square-arrow-out-up-right",
                Flat,
                Act::Shortcut(i),
            )
            .name = format!("{link} · {name}");
            let mid = y + height / 2 - 18;
            for (n, (icon, label, action)) in [
                (
                    "star",
                    if p.favorite {
                        "removeFavorite"
                    } else {
                        "addFavorite"
                    },
                    Act::Favorite(i),
                ),
                ("pencil", "editProfile", Act::Edit(Dialog::Profile(i))),
            ]
            .into_iter()
            .enumerate()
            {
                let b = self.button(
                    (r - 232 + n as i32 * 47, mid, 36, 36),
                    "",
                    icon,
                    if n == 0 { Star(p.favorite) } else { Icon },
                    action,
                );
                b.name = format!("{} · {name}", t(label));
            }
            self.button(
                (r - 130, mid, 109, 36),
                t("apply"),
                "chevron-right",
                Plain,
                Act::Run(i),
            )
            .name = format!("{} · {name}", t("apply"));
            self.nodes.last_mut().unwrap().enabled = a.can_write();
            y += height + 10;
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
                Act::CaptureProfile,
            )
            .enabled = a.panels.iter().any(|m| {
                !m.blocked
                    && (m.input.is_some() && !m.input_requested
                        || engine::levels(m).iter().any(Option::is_some))
            });
            y += 200;
        }
        self.bottom = y + 50;
    }
    pub fn inputs(&mut self, a: &App) {
        let (x, w) = (self.x, self.w);
        let r = x + w;
        let t = |k: &str| a.t(k);
        self.button(
            (r - 213, self.top(), 213, 36),
            t("rescan"),
            "refresh-cw",
            Plain,
            Act::Refresh,
        );
        self.hint((x, self.row_start() - 2, w, 27), t("sourceHint"));
        let order = a.order();
        let columns = (((w + 16) / 393).max(1) as usize).min(order.len().max(1));
        let width = (w + 16) / columns as i32 - 16;
        let mut y = self.row_start() + 18 + self.gap();
        for row in order.chunks(columns) {
            let mut height = 0;
            for (index, &j) in row.iter().enumerate() {
                height =
                    height.max(self.source_card(a, j, x + index as i32 * (width + 16), y, width));
            }
            y += height + 14;
        }
        self.bottom = y - 16;
    }
    fn source_card(&mut self, a: &App, j: usize, x: i32, y: i32, w: i32) -> i32 {
        let t = |k: &str| a.t(k);
        let d = &a.panels[j];
        let start = j * SOURCE_FIELDS;
        let ports = a.draft_ports(j);
        let more = a.field(start + SOURCE_OPEN) == "1";
        let shown = a.field(start + SOURCE_SHOWN) == "1";
        let dirty = a.source_dirty(j) || !a.field(start + SOURCE_CODE).is_empty();
        let saved = !dirty && a.field(start + SOURCE_SAVED) == "1";
        let h = if d.blocked {
            139
        } else {
            204 + ports.len() as i32 * 47 + if more { 95 } else { 0 } + if dirty { 57 } else { 0 }
        };
        let left = x + 21;
        let right = x + w - 21;
        let width = w - 42;
        self.panel((x, y, w, h));
        let title = a.name(j);
        let gap = (paint::label_width(&title, 15, 600) + 5).min(width / 2);
        self.sub((left, y + 18, gap, 26), &title);
        self.words(
            (
                left + gap,
                y + 18,
                width - gap - if saved { 100 } else { 0 },
                26,
            ),
            format!("· {}", d.model),
            15,
            400,
            self.colors.muted,
        );
        if let Some(Shape::Text(rect, ..)) = self.shapes.last() {
            self.shapes.push(Shape::CopyArea(*rect, d.model.clone()));
        }
        if saved {
            self.glyph((right - 96, y + 16, 20, 27), "check", self.colors.key);
            self.words(
                (right - 71, y + 16, 71, 27),
                t("saved"),
                13,
                600,
                self.colors.key,
            );
        }
        let value = if !shown {
            "••••••••".to_string()
        } else if !a.real {
            format!("DEMO-{:0>4}", d.number)
        } else if d.unit_code.is_empty() {
            "—".to_string()
        } else {
            d.unit_code.clone()
        };
        self.hint(
            (left, y + 42, width - 30, 22),
            format!("{} {} · {} {value}", t("display"), d.number, t("serial")),
        );
        if shown && !d.blocked && value != "—" {
            self.shapes
                .push(Shape::CopyArea((left, y + 42, width - 30, 22), value));
        }
        if d.blocked {
            self.hint((left, y + 76, width, 48), t("blocked"));
            return h;
        }
        self.button(
            (right - 27, y + 37, 28, 30),
            "",
            "eye",
            Icon,
            Act::SourceSerial(j),
        )
        .name = format!(
            "{} · {title}",
            t(if shown { "maskSerial" } else { "revealSerial" })
        );
        self.words(
            (left, y + 75, width - 68, 23),
            t("monitorName"),
            14,
            600,
            self.colors.ink,
        );
        self.counter(a, start, right, y + 75);
        self.entry((left, y + 103, width, 39), a, start, t("monitorName"));
        self.nodes.last_mut().unwrap().name = format!("{} · {title}", t("monitorName"));
        for (i, &n) in ports.iter().enumerate() {
            let top = y + 157 + i as i32 * 47;
            let name = a.standard(n);
            self.words((left, top + 1, 116, 21), &name, 13, 400, self.colors.ink);
            self.words(
                (left, top + 21, 116, 17),
                format!("0x{n:02X}"),
                12,
                400,
                self.colors.muted,
            );
            self.copy_last();
            let remove = a.removable(j, n);
            self.entry(
                (
                    left + 124,
                    top,
                    width - 124 - if remove { 40 } else { 0 },
                    39,
                ),
                a,
                start + 1 + n as usize,
                t("portLabel"),
            );
            self.nodes.last_mut().unwrap().name = format!("{title} · {name} · {}", t("portLabel"));
            if remove {
                self.button(
                    (right - 33, top, 33, 38),
                    "",
                    "trash-2",
                    Icon,
                    Act::RemovePort(j, n),
                )
                .name = format!("{} · {title} · {name}", t("remove"));
            }
        }
        let row = y + 158 + ports.len() as i32 * 47;
        self.button(
            (left - 4, row, width, 31),
            t("addPort"),
            if more {
                "chevron-down"
            } else {
                "chevron-right"
            },
            Link,
            Act::SourceMore(j),
        )
        .name = format!("{} · {title}", t("addPort"));
        if more {
            self.hint((left, row + 33, width, 39), t("manual"));
            let add = (paint::label_width(t("addPort"), 13, 600) + 44).min(width / 2);
            self.entry(
                (left, row + 76, width - add - 9, 38),
                a,
                start + SOURCE_CODE,
                t("hex"),
            );
            self.button(
                (right - add, row + 76, add, 38),
                t("addPort"),
                "plus",
                Plain,
                Act::AddPort(j),
            );
        }
        if dirty {
            self.button(
                (right - 237, y + h - 56, 114, 36),
                t("cancel"),
                "",
                Plain,
                Act::SourceCancel(j),
            );
            self.button(
                (right - 115, y + h - 56, 115, 36),
                t("save"),
                "save",
                Primary,
                Act::CommitInputs(j),
            );
        }
        h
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
    pub fn heading(&mut self, a: &App, y: i32, key: &str) {
        let icon = match key {
            "powerControl" => "power",
            "appearance" => "palette",
            "updates" => "refresh-cw",
            "storage" => "hard-drive",
            "win" => "monitor",
            "languageHelp" => "languages",
            "integrations" => "plug",
            "backups" => "archive",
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
        let bottom = self.tabs(a, &["wheel", "groups", "symbols", "osd"], self.row_start());
        let mut y = bottom + self.gap();
        match a.tab {
            0 => y = self.wheel_page(a, y),
            1 => {
                self.button(
                    (r - 161, self.top(), 161, 36),
                    t("newGroup"),
                    "plus",
                    Primary,
                    Act::Edit(Dialog::Group(cfg.groups.len())),
                );
                self.hint(
                    (x, y, w, 34),
                    t(if cfg.groups.is_empty() {
                        "groupExample"
                    } else {
                        "groupHint"
                    }),
                );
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
                            .chain(
                                g.members
                                    .iter()
                                    .filter(|id| !a.panels.iter().any(|m| &m.id == *id))
                                    .map(|id| a.target_name(id)),
                            )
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
            2 if a.offline() => y = self.no_displays(a, y),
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
            (r - 156, self.top(), 156, 36),
            t("newPlan"),
            "plus",
            Primary,
            Act::Edit(Dialog::Schedule(cfg.plans.len())),
        );
        let mut left = x;
        for (i, (key, icon)) in [
            ("myPlans", "calendar-days"),
            ("autoRules", "calendar-clock"),
        ]
        .into_iter()
        .enumerate()
        {
            let width = (paint::label_width(t(key), 13, 600) + 44).min(w / 2 - 6);
            self.button(
                (left, self.row_start(), width, 36),
                t(key),
                icon,
                Tab(a.tab == i),
                Act::Tab(i),
            );
            left += width + 6;
        }
        let mut y = self.row_start() + 36 + self.gap();
        let (date, minute) = today();
        let now = (date.as_str(), minute);
        let paused = cfg.pause == date;
        let vacation = cfg.on_vacation(&date);
        let show_pause = !vacation
            && (paused
                || !cfg.plans.is_empty()
                || !cfg.rules.is_empty()
                || cfg.sync.is_some()
                || !cfg.login.is_empty()
                || !cfg.shutdown.is_empty());
        let extra = if show_pause { 166 } else { 0 };
        let wrapped = left + 4 > r - 260 - extra;
        let edge = if wrapped { x + 258 + extra } else { r };
        if wrapped {
            y += 44;
        }
        let controls_y = y - 36 - self.gap();
        self.button(
            (edge - 258 - extra, controls_y, 112, 36),
            t("location"),
            "map-pin",
            Plain,
            Act::Edit(Dialog::Location),
        );
        self.button(
            (edge - 139 - extra, controls_y, 139, 36),
            t("vacation"),
            "tree-palm",
            Plain,
            Act::Edit(Dialog::Vacation),
        );
        if show_pause {
            self.button(
                (edge - 158, controls_y, 158, 36),
                t(if paused { "resume" } else { "pauseDay" }),
                if paused { "play" } else { "pause" },
                Plain,
                Act::Toggle("pause"),
            );
        }
        if cfg.vacation[1] >= date
            && cfg.vacation[0] <= cfg.vacation[1]
            && cfg.vacation.iter().all(|d| workspace::valid_date(d))
        {
            let c = self.colors;
            self.shapes
                .push(Shape::Panel((x, y, w, 54), c.soft, c.soft, 10));
            self.glyph((x + 15, y, 24, 54), "tree-palm", c.key);
            self.words(
                (x + 48, y, w - 186, 54),
                format!(
                    "{} · {} – {}",
                    t("vacation"),
                    a.display_date(&cfg.vacation[0]),
                    a.display_date(&cfg.vacation[1])
                ),
                14,
                600,
                c.key,
            );
            self.button(
                (r - 125, y + 10, 115, 34),
                t("edit"),
                "pencil",
                Flat,
                Act::Edit(Dialog::Vacation),
            );
            y += 68;
        }
        match a.tab {
            0 => {
                if cfg.plans.is_empty() {
                    self.panel((x, y, w, 194));
                    self.shapes.push(Shape::Glyph(
                        (x + w / 2 - 22, y + 26, 44, 43),
                        "calendar-clock",
                        34,
                        self.colors.key,
                    ));
                    self.shapes.push(Shape::Text(
                        (x + 22, y + 75, w - 44, 32),
                        t("noPlans").into(),
                        18,
                        600,
                        self.colors.ink,
                        DT_CENTER,
                    ));
                    self.shapes.push(Shape::Text(
                        (x + 30, y + 119, w - 60, 48),
                        t("emptyPlansHint").into(),
                        14,
                        400,
                        self.colors.muted,
                        DT_CENTER,
                    ));
                    y += 208;
                } else if !vacation {
                    let upcoming = a.upcoming();
                    self.shapes.push(Shape::Panel(
                        (x, y, w, 74),
                        self.colors.soft,
                        self.colors.edge,
                        14,
                    ));
                    self.shapes.push(Shape::Glyph(
                        (x + 19, y + 17, 28, 40),
                        "clock",
                        22,
                        self.colors.key,
                    ));
                    self.hint((x + 60, y + 9, w - 274, 22), t("upNext"));
                    self.sub(
                        (x + 60, y + 28, w - 274, 32),
                        upcoming
                            .as_ref()
                            .map(|(_, text)| text.as_str())
                            .unwrap_or_else(|| t("noUpcoming")),
                    );
                    if let Some((i, _)) = upcoming
                        && i < cfg.plans.len()
                        && !calendar::skip_pending(&cfg.plans[i], cfg.location, now)
                    {
                        self.button(
                            (r - 190, y + 20, 170, 34),
                            t("skipOnce"),
                            "skip-forward",
                            Plain,
                            Act::Skip(i),
                        );
                    }
                    y += 90;
                }
                let mut rows = cfg
                    .plans
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (calendar::show_time(p, cfg, now), i, p))
                    .collect::<Vec<_>>();
                rows.sort_by_key(|row| row.0.unwrap_or(u16::MAX));
                for (at, i, p) in rows {
                    let skip = calendar::skip_pending(p, cfg.location, now);
                    let height = if skip { 130 } else { 95 };
                    self.panel((x, y, w, height));
                    let time = at
                        .map(|v| format!("{:02}:{:02}", v / 60, v % 60))
                        .unwrap_or_else(|| "—".into());
                    let days = if !p.date.is_empty() {
                        calendar::date_label(&cfg.lang, &p.date)
                    } else if p.days == 31 {
                        t("weekdays").to_owned()
                    } else if p.days == 96 {
                        t("weekend").to_owned()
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
                    let offset = if p.sun == 0 { 10 } else { 0 };
                    self.words((x + 19, y + 6 + offset, 120, 31), time, 21, 600, col);
                    if p.sun != 0 {
                        self.words(
                            (x + 19, y + 37, 125, 21),
                            t(if p.sun < 0 { "sunrise" } else { "sunset" }),
                            12,
                            500,
                            self.colors.key,
                        );
                    }
                    self.hint((x + 19, y + 59 - offset, 123, 30), days);
                    self.shapes.push(Shape::Panel(
                        (x + 145, y + 20, 1, 55),
                        self.colors.edge,
                        self.colors.edge,
                        0,
                    ));
                    self.shapes.push(Shape::Panel(
                        (x + 163, y + 28, 38, 38),
                        self.colors.soft,
                        self.colors.soft,
                        10,
                    ));
                    self.shapes.push(Shape::Glyph(
                        (x + 163, y + 28, 38, 38),
                        if !p.profile.is_empty() {
                            "layers"
                        } else if p.levels[0].is_some() {
                            "sun"
                        } else if p.levels[1].is_some() {
                            "contrast"
                        } else {
                            "volume-2"
                        },
                        19,
                        self.colors.key,
                    ));
                    let area = w - 348;
                    self.words((x + 216, y + 15, area, 27), &p.name, 15, 600, col);
                    let detail = if !p.profile.is_empty() {
                        let mut text =
                            format!("{} · {}", t("planProfile"), a.profile_label(&p.profile));
                        if p.ask {
                            text.push_str(&format!(" · {}", t("askFirst")))
                        }
                        text
                    } else {
                        let changes = p
                            .levels
                            .iter()
                            .enumerate()
                            .filter_map(|(j, v)| v.map(|n| format!("{} {n} %", t(LEVELS[j]))))
                            .collect::<Vec<_>>()
                            .join(" · ");
                        let mut text = format!("{} · {changes}", a.target_name(&p.target));
                        if p.fade > 0 {
                            text.push_str(&format!(
                                " · {}",
                                t("fadeMinutes").replace("{n}", &p.fade.to_string())
                            ))
                        }
                        text
                    };
                    let valid = a.schedule_ready(p);
                    let needs_place = p.sun != 0 && cfg.location.is_none();
                    let ended = !p.date.is_empty()
                        && (p.date <= p.fired
                            || p.date < date
                            || p.date == date && at.is_some_and(|v| v <= minute));
                    if !valid || ended || needs_place {
                        self.words(
                            (x + 216, y + 44, area, 28),
                            t(if ended {
                                "ended"
                            } else if needs_place {
                                "needLocation"
                            } else {
                                "missingTarget"
                            }),
                            13,
                            500,
                            self.colors.warn,
                        );
                    } else {
                        self.hint((x + 216, y + 44, area, 42), detail);
                    }
                    if skip {
                        let label = if p.skip_date.is_empty() {
                            t("resume").into()
                        } else {
                            t("undoSkip")
                                .replace("{date}", &calendar::date_label(&cfg.lang, &p.skip_date))
                        };
                        self.button(
                            (x + 154, y + 87, (w - 174).min(348), 31),
                            label,
                            "undo-2",
                            Flat,
                            Act::Skip(i),
                        );
                    }
                    self.button(
                        (r - 123, y + 29, 36, 36),
                        "",
                        "pencil",
                        Icon,
                        Act::Edit(Dialog::Schedule(i)),
                    )
                    .name = format!("{} · {}", t("edit"), p.name);
                    self.button(
                        (r - 75, y + 29, 55, 36),
                        &p.name,
                        "",
                        Toggle(p.enabled && !ended),
                        Act::Enable(i),
                    )
                    .enabled = !ended && (p.enabled || valid);
                    y += height + 13;
                }
                self.hint((x, y, w, 46), t("scheduleHint"));
                y += 50;
            }
            _ => {
                let hint = t(if cfg.profiles.is_empty() {
                    "needProfile"
                } else {
                    "programHint"
                });
                let start = y;
                let pos = self.shapes.len();
                let c = self.colors;
                let nw = (paint::label_width(t("newRule"), 13, 600) + 44).max(125);
                self.glyph((x + 19, y + 15, 22, 32), "app-window", c.key);
                self.sub((x + 50, y + 15, w - nw - 90, 32), t("programRules"));
                self.button(
                    (r - 20 - nw, y + 15, nw, 33),
                    t("newRule"),
                    "plus",
                    Plain,
                    Act::Edit(Dialog::Rule(cfg.rules.len())),
                )
                .enabled = !cfg.profiles.is_empty();
                y += 55;
                for line in paint::lines(hint, w - 45) {
                    self.hint((x + 21, y, w - 42, 21), line);
                    y += 21;
                }
                y += 12;
                for (i, rule) in cfg.rules.iter().enumerate() {
                    let trigger = if rule.maximized { "onMax" } else { "onRun" };
                    let exit = if rule.maximized {
                        "onRestore"
                    } else {
                        "onExit"
                    };
                    let ready = a.rule_ready(rule);
                    let col = (w - 187) / 2;
                    let dest = x + 88 + col;
                    let line = if ready {
                        format!("{} · {}", t(exit), a.profile_label(&rule.leave))
                    } else {
                        t("missingTarget").to_string()
                    };
                    let caption = paint::lines(&line, col - 16);
                    let row_height = (48 + caption.len() as i32 * 19).max(72);
                    let mid = y + row_height / 2 - 17;
                    self.line(x + 21, y, w - 42);
                    let toggle = self.button(
                        (x + 19, mid, 53, 35),
                        &rule.program,
                        "",
                        Toggle(rule.enabled && ready),
                        Act::EnableRule(i),
                    );
                    toggle.enabled = ready || rule.enabled;
                    self.words(
                        (x + 84, y + 11, col - 10, 25),
                        &rule.program,
                        14,
                        600,
                        c.ink,
                    );
                    self.hint((x + 84, y + 36, col - 10, 21), t(trigger));
                    self.glyph((dest, y + 11, 18, 25), "arrow-right", c.key);
                    self.words(
                        (dest + 25, y + 11, col - 30, 25),
                        a.profile_label(&rule.enter),
                        14,
                        600,
                        c.ink,
                    );
                    for (n, title) in caption.into_iter().enumerate() {
                        self.words(
                            (dest, y + 36 + 19 * n as i32, col - 6, 20),
                            title,
                            13,
                            400,
                            if ready { c.muted } else { c.warn },
                        );
                    }
                    self.button(
                        (r - 99, mid, 35, 35),
                        "",
                        "pencil",
                        Icon,
                        Act::Edit(Dialog::Rule(i)),
                    )
                    .name = format!("{} · {}", t("edit"), rule.program);
                    self.button(
                        (r - 56, mid, 35, 35),
                        "",
                        "trash-2",
                        Icon,
                        Act::DeleteRule(i),
                    )
                    .name = format!("{} · {}", t("delete"), rule.program);
                    y += row_height;
                }
                y += 9;
                self.shapes.insert(
                    pos,
                    Shape::Panel((x, start, w, y - start), c.panel, c.edge, 14),
                );
                for n in self.nodes.iter_mut().filter(|n| n.rect.1 >= start) {
                    n.surface = c.panel;
                }
                y += 15;
                for (i, (key, hint, dialog)) in [
                    ("syncRule", "syncHint", Dialog::Sync),
                    ("sessionRules", "sessionHint", Dialog::Session),
                ]
                .into_iter()
                .enumerate()
                {
                    let start = y;
                    let pos = self.shapes.len();
                    let edit = (paint::label_width(t("edit"), 13, 600) + 45).max(112);
                    let manage = (paint::label_width(t("manageGroups"), 13, 600) + 46).max(170);
                    let buttons = edit + if i == 0 { manage + 9 } else { 0 };
                    let wrap = w < buttons + paint::label_width(t(key), 15, 600) + 110;
                    let by = if wrap { y + 52 } else { y + 15 };
                    self.glyph(
                        (x + 19, y + 14, 21, 32),
                        if i == 0 { "sun" } else { "power" },
                        c.key,
                    );
                    self.sub(
                        (x + 49, y + 14, w - 77 - if wrap { 0 } else { buttons }, 32),
                        t(key),
                    );
                    if i == 0 {
                        self.button(
                            (r - 30 - edit - manage, by, manage, 34),
                            t("manageGroups"),
                            "layers",
                            Plain,
                            Act::ManageGroups,
                        );
                    }
                    self.button(
                        (r - 21 - edit, by, edit, 34),
                        t("edit"),
                        "pencil",
                        Plain,
                        Act::Edit(dialog),
                    );
                    y = by + 44;
                    for k in [hint, "syncGroupHint"]
                        .into_iter()
                        .take(if i == 0 { 2 } else { 1 })
                    {
                        for line in paint::lines(t(k), w - 45) {
                            self.hint((x + 21, y, w - 42, 20), line);
                            y += 20;
                        }
                        y += 4;
                    }
                    self.line(x + 21, y + 7, w - 42);
                    y += 19;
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
                            "{} → {}   ·   {} → {}",
                            t("loginRule"),
                            a.profile_label(&cfg.login),
                            t("shutdownRule"),
                            a.profile_label(&cfg.shutdown)
                        )
                    };
                    for line in paint::lines(&summary, w - 50) {
                        self.text((x + 21, y, w - 42, 25), line);
                        y += 25;
                    }
                    y += 15;
                    self.shapes.insert(
                        pos,
                        Shape::Panel((x, start, w, y - start), c.panel, c.edge, 14),
                    );
                    for n in self.nodes.iter_mut().filter(|n| n.rect.1 >= start) {
                        n.surface = c.panel;
                    }
                    y += 15;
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
        let narrow = w <= 710;
        let delta = if narrow { 52 } else { 0 };
        let loaded = active && info.batch;
        let additional = if loaded {
            info.additional_codes()
        } else {
            vec![]
        };
        let mut metrics = vec![];
        if loaded {
            metrics.extend([
                ("brightness", "sun", 16),
                ("contrast", "contrast", 18),
                ("trayInput", "cable", 96),
                ("volume", "volume-2", 98),
            ]);
        }
        if active {
            metrics.extend(
                [
                    ("usageHours", "clock", 192),
                    ("monitorHz", "activity", 174),
                    ("firmware", "monitor", 201),
                    ("vcpVersion", "settings", 223),
                ]
                .into_iter()
                .filter(|(_, _, n)| info.values.contains_key(n) || additional.contains(n)),
            );
        }
        let details = [
            ("vcpB6", 182),
            ("osdLang", 204),
            ("powerMode", 214),
            ("hFrequency", 172),
        ];
        let details = details
            .into_iter()
            .filter(|&(_, n)| active && info.usable(n))
            .collect::<Vec<_>>();
        let extra = !details.is_empty();
        let metric_cols: usize = if w < 590 { 2 } else { 4 };
        let metric_height = metrics.len().div_ceil(metric_cols) as i32 * 78;
        let count = info.basics();
        let failures = info.values.values().filter(|v| v.is_none()).count();
        let interrupted = active && info.stopped && a.progress.is_none();
        let incomplete = !engine::BASICS.iter().all(|n| info.values.contains_key(n));
        let hint = if !loaded || a.progress.is_some() || d.blocked || interrupted {
            None
        } else if count == 0 {
            Some("inactive")
        } else if info.codes.is_empty() {
            Some("missingCaps")
        } else if count < 4 {
            Some("partialRead")
        } else {
            None
        };
        let stopped = interrupted;
        let status_base = if active && !narrow { 44 } else { 68 };
        let show_failures = active && (failures > 0 || stopped);
        let feedback = if show_failures { 26 } else { 0 };
        let summary = loaded && a.progress.is_none() && !d.blocked && !info.codes.is_empty();
        let explanation = if summary {
            let done = additional
                .iter()
                .filter(|n| info.values.contains_key(n))
                .count();
            let key = if additional.is_empty() {
                "noExtraVcp"
            } else {
                "extraVcpCount"
            };
            let text = t(key)
                .replace("{count}", &additional.len().to_string())
                .replace("{done}", &done.to_string());
            paint::lines(&text, w - 87)
        } else {
            vec![]
        };
        let summary_height = if summary {
            explanation.len() as i32 * 19 + 26
        } else {
            0
        };
        let status_height = status_base
            + feedback
            + summary_height
            + if hint.is_some() {
                if narrow { 50 } else { 37 }
            } else {
                0
            };
        let actions_y = 282 + delta + status_height + metric_height;
        let problem = a
            .problems
            .iter()
            .find(|(id, ..)| id == &d.id)
            .map(|(_, failure, _)| {
                let code = failure.code();
                format!("{} · 0x{code:02X}", a.t(failure.message()))
            });
        let problem_height = if problem.is_some() { 62 } else { 0 };
        let height = actions_y - 131 + if extra { 46 } else { 8 } + problem_height;
        self.panel((x, 131, w, height));
        self.glyph((x + 20, 147, 21, 30), "monitor", c.key);
        let action_w = (paint::label_width(t("readAllVcp"), 13, 600) + 51).max(145);
        let text_w = w - 76 - if d.blocked { 160 } else { action_w };
        self.sub((x + 49, 147, text_w, 28), &d.model);
        self.copy_last();
        self.hint(
            (x + 49, 173, text_w, 26),
            t("monitorOrigin")
                .replace("{width}", &d.width.to_string())
                .replace("{height}", &d.height.to_string()),
        );
        self.copy_last();
        if a.progress.is_some() {
            self.button(
                (r - 151, 153, 131, 38),
                t("cancel"),
                "x",
                Plain,
                Act::StopBatch,
            );
        } else if d.blocked {
            self.button(
                (r - 180, 153, 160, 38),
                t("refresh"),
                "refresh-cw",
                Plain,
                Act::Refresh,
            )
            .enabled = !a.busy;
        } else {
            self.button(
                (r - 20 - action_w, 153, action_w, 38),
                t("readAllVcp"),
                "list-checks",
                Primary,
                Act::Inspect(None),
            )
            .enabled = !a.busy;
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
        let cols = if narrow { 2 } else { 4 };
        let col = (w - 40) / cols;
        for (i, (k, value)) in [
            (
                "edidVendor",
                val(ed.and_then(|m| m.manufacturer.clone()), "ABC"),
            ),
            (
                if ed.is_some_and(|m| m.model_year) {
                    "edidModelYear"
                } else {
                    "edidMade"
                },
                val(
                    ed.and_then(|m| {
                        m.year.map(|year| {
                            if let Some(week) = m.week {
                                t("edidWeek")
                                    .replace("{week}", &week.to_string())
                                    .replace("{year}", &year.to_string())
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
                    ed.and_then(|m| {
                        m.size_cm.map(|(w, h)| {
                            t("edidSize")
                                .replace("{width}", &w.to_string())
                                .replace("{height}", &h.to_string())
                        })
                    }),
                    "60 × 34 cm",
                ),
            ),
            (
                "serial",
                if !a.reveal {
                    "••••••••".into()
                } else if !a.real {
                    format!("DEMO-{:0>4}", d.number)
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
            let bx = x + 21 + col * (i as i32 % cols);
            let base = 222 + i as i32 / cols * 52;
            self.hint((bx, base, col - 5, 24), t(k));
            self.text(
                (bx, base + 23, col - if i == 3 { 40 } else { 5 }, 25),
                value,
            );
            if i != 3 || a.reveal {
                self.copy_last();
            }
            if i == 3 {
                self.button(
                    (bx + col - 36, base + 19, 32, 31),
                    "",
                    "eye",
                    Icon,
                    Act::Reveal,
                )
                .name = t(if a.reveal {
                    "maskSerial"
                } else {
                    "revealSerial"
                })
                .into();
            }
        }
        let status = 282 + delta;
        self.line(x + 20, status, w - 40);
        let mut y = 131 + height + self.gap();
        if d.blocked {
            self.words(
                (x + 21, status + 10, w - 42, 40),
                t("blocked"),
                14,
                500,
                c.warn,
            );
            self.bottom = y;
            return;
        }
        let heading = t("connectionLabel");
        if !active {
            let single = !narrow
                && a.progress.is_none()
                && paint::label_width(t("diagHint"), 13, 400) < w - 126;
            self.words(
                (x + 21, status + if single { 15 } else { 6 }, 82, 22),
                heading,
                13,
                600,
                c.key,
            );
            self.hint(
                if single {
                    (x + 97, status + 15, w - 119, 22)
                } else {
                    (x + 21, status + 29, w - 42, 38)
                },
                if a.busy {
                    a.reading_status()
                } else {
                    t("diagHint")
                },
            );
        } else {
            let valid = info.values.values().flatten().count();
            let reachable = if loaded { count > 0 } else { valid > 0 };
            let pending = incomplete && (a.progress.is_some() || interrupted);
            let ready = if pending {
                ""
            } else {
                t(if reachable { "ddcReady" } else { "unavailable" })
            };
            let available = if info.codes.is_empty() {
                "—".into()
            } else {
                info.codes.len().to_string()
            };
            let caption = format!(
                "{heading}    {ready}     {} · {count} / 4     {} · {available}",
                t("basics"),
                t("advertised")
            );
            self.words(
                (
                    x + 21,
                    status + 5,
                    if narrow { w - 42 } else { w - 260 },
                    28,
                ),
                caption,
                13,
                500,
                if reachable || pending { c.key } else { c.warn },
            );
            let (left, top) = if narrow {
                (x + 21, status + 30)
            } else {
                (r - 235, status + 5)
            };
            if let Some(stage) = a.progress {
                use engine::ReadStage;
                let progress = match stage {
                    ReadStage::Basics => {
                        t("basicsProgress").replace("{done}", &info.values.len().to_string())
                    }
                    ReadStage::Features => t("batchWaiting").to_owned(),
                    ReadStage::Values(total) => t("batchProgress")
                        .replace("{done}", &info.values.len().to_string())
                        .replace("{total}", &total.to_string()),
                };
                self.hint((left, top, r - left - 15, 28), progress);
                if let ReadStage::Values(total) = stage {
                    let bar = status + status_base - 8;
                    self.shapes
                        .push(Shape::Panel((x + 21, bar, w - 42, 4), c.edge, c.edge, 2));
                    self.shapes.push(Shape::Panel(
                        (
                            x + 21,
                            bar,
                            (w - 42) * info.values.len().min(total) as i32 / total as i32,
                            4,
                        ),
                        c.key,
                        c.key,
                        2,
                    ));
                }
            } else {
                self.hint(
                    (left, top, r - left - 15, 28),
                    t("responseCount")
                        .replace("{valid}", &valid.to_string())
                        .replace("{total}", &info.values.len().to_string()),
                );
            }
        }
        if show_failures {
            let mut messages = vec![];
            if stopped {
                messages.push(t("batchStopped").to_owned());
            }
            if failures > 0 {
                messages.push(t("batchFailed").replace("{count}", &failures.to_string()));
            }
            self.words(
                (x + 21, status + status_base, w - 42, 25),
                messages.join(" · "),
                13,
                600,
                c.warn,
            );
        }
        if let Some(key) = hint {
            self.words(
                (
                    x + 21,
                    status + status_base + feedback,
                    w - 42,
                    status_height - status_base - feedback - summary_height - 2,
                ),
                t(key),
                13,
                400,
                c.warn,
            );
        }
        if summary {
            let top = status + status_height - summary_height;
            let h = summary_height - 10;
            self.shapes
                .push(Shape::Panel((x + 21, top, w - 42, h), c.side, c.side, 8));
            self.glyph((x + 30, top, 19, h), "list-checks", c.key);
            for (i, line) in explanation.into_iter().enumerate() {
                self.words(
                    (x + 57, top + 8 + i as i32 * 19, w - 87, 19),
                    line,
                    13,
                    500,
                    c.ink,
                );
            }
        }
        let cell = (w - 35) / metric_cols as i32;
        for (i, (key, icon, n)) in metrics.into_iter().enumerate() {
            let left = x + 21 + (i % metric_cols) as i32 * cell;
            let top = status + status_height + (i / metric_cols) as i32 * 78;
            self.shapes
                .push(Shape::Panel((left, top, cell - 8, 70), c.bg, c.edge, 10));
            self.glyph((left + 8, top + 7, 17, 24), icon, c.key);
            self.hint((left + 30, top + 7, cell - 42, 24), t(key));
            self.words(
                (left + 11, top + 29, cell - 22, 30),
                if info.usable(n) {
                    a.reading(n)
                } else {
                    "—".into()
                },
                17,
                600,
                if n == 192 { c.key } else { c.ink },
            );
            self.copy_last();
        }
        if extra {
            self.button(
                (x + 12, actions_y, 250, 30),
                t("moreMonitorInfo"),
                if a.more { "chevron-up" } else { "chevron-down" },
                Flat,
                Act::More,
            );
        }
        if let Some(text) = problem {
            let by = 131 + height - problem_height;
            self.shapes.push(Shape::Panel(
                (x + 20, by, w - 40, 49),
                paint::blend(c.panel, c.warn, 0.07),
                paint::blend(c.edge, c.warn, 0.18),
                8,
            ));
            self.glyph((x + 29, by + 5, 23, 39), "triangle-alert", c.warn);
            self.words((x + 61, by + 2, w - 94, 45), text, 13, 400, c.ink);
            self.copy_last();
        }
        if extra && a.more {
            let height = 75 + if narrow && details.len() > 2 { 52 } else { 0 };
            self.panel((x, y, w, height));
            for (i, (label, n)) in details.into_iter().enumerate() {
                let bx = x + 21 + (i as i32 % cols) * col;
                let top = y + 9 + (i as i32 / cols) * 52;
                self.hint((bx, top, col - 4, 23), t(label));
                self.text((bx, top + 26, col - 4, 25), a.reading(n));
                self.copy_last();
            }
            y += height + 14;
        }
        let mut codes = engine::BASICS.to_vec();
        if active {
            codes.extend(&info.codes);
            codes.extend(info.values.keys());
            codes.sort();
            codes.dedup();
        }
        let entered = commands::code(a.field(0));
        let restricted = entered.and_then(commands::restriction);
        let hint = if let Some(n) = entered {
            let mut label = format!("0x{n:02X} · {}", a.feature(n));
            if let Some(k) = restricted.or_else(|| (n == 0x52).then_some("vcpEventHint")) {
                label.push_str(&format!(" · {}", t(k)));
            }
            label
        } else {
            t("vcpHint").into()
        };
        let detailed = loaded && !info.codes.is_empty();
        let hint_extra = match (narrow, detailed) {
            (true, true) => 26,
            (false, true) => 0,
            (true, false) => -17,
            (false, false) => -34,
        };
        self.panel((x, y, w, 175 + hint_extra + codes.len() as i32 * 39));
        self.glyph((x + 18, y + 20, 22, 37), "search", c.key);
        self.sub((x + 49, y + 20, w - 332, 37), t("vcpExplorer"));
        self.entry((r - 269, y + 20, 125, 38), a, 0, t("vcpCode"));
        self.nodes.last_mut().unwrap().cue = t("codeExample").into();
        self.button(
            (r - 132, y + 20, 110, 38),
            t("readCode"),
            "",
            Plain,
            Act::Manual,
        )
        .enabled = !a.busy && entered.is_some() && restricted.is_none();
        self.glyph(
            (x + 19, y + 60, 21, if narrow { 38 } else { 27 }),
            "shield-check",
            if restricted.is_some() {
                c.warn
            } else {
                c.muted
            },
        );
        self.words(
            (x + 46, y + 60, w - 68, if narrow { 38 } else { 27 }),
            hint,
            13,
            400,
            if restricted.is_some() {
                c.warn
            } else {
                c.muted
            },
        );
        if detailed {
            self.hint(
                (
                    x + 22,
                    y + if narrow { 99 } else { 85 },
                    w - 44,
                    if narrow { 48 } else { 37 },
                ),
                t("batchHint"),
            );
        }
        y += hint_extra;
        self.line(x + 22, y + 122, w - 44);
        let advertised = if narrow { w - 247 } else { w - 354 };
        let output = advertised + if narrow { 80 } else { 109 };
        for (n, width, k) in [
            (21, 62, "vcpCode"),
            (88, advertised - 94, "vcpFeature"),
            (advertised, output - advertised - 4, "advertised"),
            (output, w - output - 35, "readingValue"),
        ] {
            self.hint((x + n, y + 122, width, 39), t(k));
        }
        y += 161;
        for n in codes {
            self.line(x + 21, y, w - 42);
            self.words((x + 21, y, 78, 38), format!("0x{n:02X}"), 13, 600, c.key);
            self.copy_last();
            self.text((x + 88, y, advertised - 94, 38), a.feature(n));
            self.copy_last();
            let listed = active && info.codes.contains(&n);
            self.words(
                (x + advertised, y, output - advertised - 4, 38),
                if listed { t("listed") } else { "—" },
                13,
                400,
                if listed { c.key } else { c.muted },
            );
            if let Some(reason) = commands::restriction(n) {
                self.shapes.push(Shape::Glyph(
                    (x + output, y, 16, 38),
                    "lock-keyhole",
                    13,
                    c.muted,
                ));
                self.hint((x + output + 22, y, w - output - 42, 38), t(reason));
            } else {
                let value = a.vcp_result(n);
                let failed = active && matches!(info.values.get(&n), Some(None));
                self.words(
                    (x + output, y, w - output - 57, 38),
                    value,
                    if narrow { 12 } else { 13 },
                    400,
                    if failed {
                        c.warn
                    } else if !info.values.contains_key(&n) {
                        c.muted
                    } else {
                        c.ink
                    },
                );
                self.copy_last();
                let read = self.button(
                    (r - 54, y + 2, 33, 33),
                    "",
                    "refresh-cw",
                    Icon,
                    Act::Inspect(Some(n)),
                );
                read.enabled = !a.busy;
                read.name = format!("{} 0x{n:02X} · {}", t("readCode"), a.feature(n));
            }
            y += 39;
        }
        self.bottom = if active && !info.values.is_empty() {
            self.report_panel(a, x, y + 30, w)
        } else {
            y + 17
        };
    }
    pub fn settings(&mut self, a: &App) {
        let (x, w) = (self.x, self.w);
        let r = x + w;
        let t = |k: &str| a.t(k);
        let cfg = &a.cfg;
        self.panel((x, 79, w, 287));
        self.sub((x + 21, 91, w - 42, 32), t("appearance"));
        self.line(x + 21, 134, w - 42);
        self.text((x + 21, 149, 200, 39), t("language"));
        let name = a.languages.label(&cfg.lang);
        self.button(
            (r - 196, 150, 175, 39),
            name,
            "",
            Drop,
            Act::Choice("language"),
        );
        if !a.languages.available(&cfg.lang) {
            self.words(
                (x + 21, 190, w - 42, 39),
                format!("{} · {}", t("languageUnavailable"), cfg.lang),
                13,
                500,
                self.colors.warn,
            );
        } else if a.languages.partial {
            self.words(
                (x + 21, 190, w - 42, 39),
                t("languagePartial"),
                13,
                500,
                self.colors.warn,
            );
        } else {
            self.hint((x + 21, 191, w - 42, 26), t("help"));
        }
        self.text((x + 21, 233, 180, 38), t("theme"));
        let mut edge = r - 21;
        for (i, k) in ["system", "light", "dark"].iter().enumerate().rev() {
            let width = (paint::label_width(t(k), 13, 600) + 44).min((w - 179) / 3);
            edge -= width + 6;
            self.button(
                (edge + 6, 233, width, 36),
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
        self.update_settings(a, 384);
        let shapes = self.shapes.len();
        let nodes = self.nodes.len();
        self.panel((x, 384, w, 215));
        self.heading(a, 384, "storage");
        self.shapes.push(Shape::Panel(
            (r - 159, 402, 138, 25),
            self.colors.soft,
            self.colors.soft,
            12,
        ));
        self.glyph(
            (r - 152, 398, 19, 32),
            if a.store.portable {
                "hard-drive"
            } else {
                "user-round"
            },
            self.colors.key,
        );
        self.words(
            (r - 129, 398, 108, 32),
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
        self.shapes.push(Shape::Panel(
            (x + 21, 523, w - 42, 62),
            self.colors.bg,
            self.colors.edge,
            8,
        ));
        self.hint((x + 32, 530, w - 315, 23), t("configFile"));
        self.text(
            (x + 32, 551, w - 315, 22),
            if a.store.sandbox {
                "simulator.json".into()
            } else {
                a.store.file(a.real).display().to_string()
            },
        );
        self.copy_last();
        self.button(
            (r - 278, 535, 247, 38),
            t("openConfig"),
            "folder-open",
            Plain,
            Act::Folder,
        );
        self.panel((x, 617, w, 201));
        self.heading(a, 617, "backups");
        self.hint((x + 21, 682, w - 42, 60), t("backupHint"));
        let backup_width = ((w - 66) / 3).min(193);
        self.button(
            (x + 21, 757, backup_width, 37),
            t("backupExport"),
            "download",
            Plain,
            Act::Export,
        );
        self.button(
            (x + 33 + backup_width, 757, backup_width, 37),
            t("backupImport"),
            "upload",
            Plain,
            Act::Import,
        );
        self.button(
            (x + 45 + 2 * backup_width, 757, backup_width, 37),
            t("openBackups"),
            "folder-open",
            Plain,
            Act::BackupFolder,
        );
        self.panel((x, 834, w, 279));
        self.heading(a, 834, "integrations");
        self.toggle(a, 900, "localApi", cfg.api, Act::Toggle("localApi"));
        self.hint((x + 21, 937, w - 42, 46), t("apiHint"));
        self.button(
            (x + 21, 988, 184, 36),
            t("apiOpen"),
            "plug",
            Plain,
            Act::LaunchApi,
        );
        self.hint((x + 222, 988, w - 243, 36), t("pipeAddress"));
        self.copy_last();
        self.hint((x + 21, 1034, w - 42, 66), t("deckHint"));
        self.panel((x, 1131, w, 197));
        self.heading(a, 1131, "languageHelp");
        self.hint((x + 21, 1195, w - 42, 59), t("languageTip"));
        self.button(
            (x + 21, 1268, 219, 36),
            t("openLanguages"),
            "folder-open",
            Plain,
            Act::LanguageFolder,
        );
        self.button(
            (x + 252, 1268, 160, 36),
            t("reloadLanguages"),
            "refresh-cw",
            Plain,
            Act::Reload,
        );
        self.panel((x, 1346, w, 398));
        self.heading(a, 1346, "win");
        for (i, (key, value, hint)) in [
            ("auto", a.autostart, "startHint"),
            ("hide", cfg.hide, "hideHint"),
            ("direct", cfg.confirm, "directHint"),
            ("localKeys", cfg.shortcuts, ""),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 1404 + 70 * i as i32;
            self.toggle(a, y, key, value, Act::Toggle(key));
            if !hint.is_empty() {
                self.hint((x + 21, y + 28, w - 45, 37), t(hint));
            }
        }
        self.button(
            (x + 21, 1691, 154, 36),
            t("inTray"),
            "panel-bottom",
            Plain,
            Act::Hide,
        );
        self.button((r - 161, 1691, 140, 36), t("appQuit"), "", Plain, Act::Quit);
        self.access_panel(a, 1762);
        if !a.offline() {
            self.power_settings(a, self.bottom + 18);
        }
        for shape in &mut self.shapes[shapes..] {
            shape.shift(update_ui::SPACE);
        }
        for node in &mut self.nodes[nodes..] {
            node.rect.1 += update_ui::SPACE;
        }
        self.bottom += update_ui::SPACE;
    }

    fn power_settings(&mut self, a: &App, top: i32) {
        let pos = self.shapes.len();
        let start = self.nodes.len();
        let (x, w) = (self.x + 21, self.w - 42);
        self.heading(a, top, "powerControl");
        let mut y = top + 67;
        for key in ["powerHint", "powerRisk"] {
            for line in paint::lines(a.t(key), w - 12) {
                self.hint((x, y, w, 21), line);
                y += 21;
            }
            y += 6;
        }
        for i in a.order() {
            let m = &a.panels[i];
            let label = a.power_label(i);
            let d = a.cfg.devices.get(&m.id);
            let allowed = d.is_some_and(|p| p.power);
            if a.power_jump == Some(i) {
                self.power_top =
                    Some(update_ui::SPACE + if y - top < 260 { top - 20 } else { y - 24 });
            }
            self.line(x, y, w);
            self.words((x, y + 6, w, 26), &label, 14, 600, self.colors.ink);
            y += 32;
            for (key, value, external) in [
                ("powerAllow", allowed, false),
                (
                    "powerExternal",
                    allowed && d.is_some_and(|p| p.external_sleep),
                    true,
                ),
            ] {
                self.toggle(
                    a,
                    y,
                    key,
                    value,
                    Act::PowerPermission(i, external, a.power_generation),
                );
                let n = self.nodes.last_mut().unwrap();
                n.name = format!("{} · {label}", a.t(key));
                n.enabled = !m.blocked
                    && !a.locked_save
                    && !a.read_only_start
                    && !a.layout_dirty
                    && a.jobs == 0
                    && (!external || allowed);
                y += 37;
            }
            y += 10;
        }
        self.bottom = y + 6;
        for node in &mut self.nodes[start..] {
            node.surface = self.colors.panel;
        }
        self.shapes.insert(
            pos,
            Shape::Panel(
                (self.x, top, self.w, self.bottom - top),
                self.colors.panel,
                self.colors.edge,
                14,
            ),
        );
    }

    fn access_panel(&mut self, a: &App, top: i32) {
        let t = |k: &str| a.t(k);
        let c = self.colors;
        let (x, w) = (self.x, self.w);
        let r = x + w - 21;
        let fixed = a.read_only_start || a.locked_save;
        let status = t(a.mode_label());
        let badge = (paint::label_width(status, 13, 600) + 44).min(w / 2);
        let icon = if !a.real {
            "laptop"
        } else if !a.can_write() {
            "eye"
        } else if a.unlocked {
            "calendar-clock"
        } else {
            "monitor-cog"
        };
        let pos = self.shapes.len();
        self.heading(a, top, "mode");
        self.shapes.push(Shape::Panel(
            (r - badge, top + 14, badge, 28),
            c.soft,
            c.soft,
            14,
        ));
        self.glyph((r - badge + 10, top + 14, 18, 28), icon, c.key);
        self.words(
            (r - badge + 33, top + 14, badge - 37, 28),
            status,
            13,
            600,
            c.key,
        );
        let mut y = top + 67;
        let rows = &[
            (
                if a.real { "real" } else { "simulation" },
                if a.real {
                    "windowsModeHelp"
                } else {
                    "simulationHelp"
                },
                if a.real { "simulation" } else { "firstStep" },
                Act::Mode,
            ),
            (
                if a.can_write() {
                    "manualMode"
                } else {
                    "readonly"
                },
                if a.read_only_start {
                    "readOnlyLaunch"
                } else if a.locked_save {
                    "settingsError"
                } else if a.can_write() {
                    "manualHint"
                } else {
                    "readOnlyHelp"
                },
                if a.can_write() {
                    "readonly"
                } else {
                    "manualEnable"
                },
                Act::ManualMode,
            ),
            (
                "automationAccess",
                if a.unlocked {
                    "automationOnHelp"
                } else {
                    "unlockHint"
                },
                if a.unlocked {
                    "automationOff"
                } else {
                    "unlock"
                },
                Act::Unlock,
            ),
        ];
        for (i, &(title, detail, action, act)) in
            rows.iter().enumerate().take(if a.real { 3 } else { 1 })
        {
            let bw = (paint::label_width(t(action), 13, 600) + 35).clamp(210, 260);
            let tw = w - 62 - bw;
            let lines = paint::lines(t(detail), tw - 12);
            let h = 40 + (lines.len() as i32 * 19).max(38);
            if i > 0 {
                self.line(x + 21, y - 4, w - 42);
            }
            self.words((x + 21, y + 2, tw, 23), t(title), 14, 600, c.ink);
            for (j, text) in lines.into_iter().enumerate() {
                self.hint((x + 21, y + 26 + j as i32 * 19, tw, 19), text);
            }
            self.button(
                (r - bw, y + (h - 44) / 2, bw, 36),
                t(action),
                "",
                Plain,
                act,
            )
            .enabled = a.jobs == 0 && (i == 0 || !fixed) && (!a.store.sandbox || a.real);
            y += h;
        }
        if !a.real {
            self.line(x + 21, y - 4, w - 42);
            self.button(
                (r - 226, y + 10, 226, 36),
                t("scenario"),
                "",
                Drop,
                Act::Test,
            );
            self.button(
                (x + 21, y + 10, 216, 36),
                t(if a.single { "allScreens" } else { "single" }),
                "",
                Plain,
                Act::ViewOne,
            );
            y += 56;
        }
        self.bottom = y + 12;
        for node in self.nodes.iter_mut().filter(|n| n.rect.1 >= top) {
            node.surface = c.panel;
        }
        self.shapes.insert(
            pos,
            Shape::Panel((x, top, w, self.bottom - top), c.panel, c.edge, 14),
        );
    }

    pub fn news(&mut self, a: &App) {
        let t = |k: &str| a.t(k);
        let (x, w, c) = (self.x, self.w, self.colors);
        let right = x + w;
        self.entry(
            (right - 260, self.top() - 1, 260, 38),
            a,
            0,
            t("searchHistory"),
        );
        let field = self.nodes.last_mut().unwrap();
        field.rect.0 += 25;
        field.rect.2 -= if a.field(0).is_empty() { 25 } else { 52 };
        self.glyph((right - 253, self.top() + 1, 24, 34), "search", c.muted);
        if !a.field(0).is_empty() {
            self.button(
                (right - 34, self.top() + 1, 34, 34),
                "",
                "x",
                Icon,
                Act::ClearHistorySearch,
            )
            .name = t("clearSearch").into();
        }
        let filter = a.field(0).trim().to_lowercase();
        let mut y = self.row_start() + 2;
        if filter.is_empty() {
            y = self.update_news(a, y);
        }
        let first_y = y;
        let left = x + 32;
        let width = w - 32;
        let mut dot = None;
        let changed = if c.dark { 0xb2bfff } else { 0x464fa5 };
        let fixed = if c.dark { 0xffbf89 } else { 0x91520a };
        let groups = [
            ("changesAdded", "plus", c.key),
            ("changesChanged", "pencil-line", changed),
            ("changesFixed", "wrench", fixed),
        ];
        type ReleaseNotes = (
            &'static str,
            &'static str,
            &'static str,
            [&'static [&'static str]; 3],
        );
        let versions: [ReleaseNotes; 28] = [
            (
                env!("CARGO_PKG_VERSION"),
                "buildDay20270102",
                "newsLanguageTitle",
                [&[], &["newsFirstLanguage", "newsSavedLanguage"], &[]],
            ),
            (
                "0.5.1",
                "buildDay29",
                "newsProfileLayoutTitle",
                [
                    &[],
                    &["newsProfileRows", "newsProfileFocus"],
                    &["newsProfilePercent"],
                ],
            ),
            (
                "0.5.0",
                "buildDay29",
                "newsProfileTitle",
                [
                    &["newsProfileLevels", "newsProfileCapture"],
                    &["newsProfileApply", "newsProfileConfirm"],
                    &[],
                ],
            ),
            (
                "0.4.7",
                "buildDay28",
                "newsAutostartTitle",
                [&[], &[], &["newsAutostartFix"]],
            ),
            (
                "0.4.6",
                "buildDay28",
                "newsStorageTitle",
                [&[], &["newsStoragePaths", "newsStorageBackup"], &[]],
            ),
            (
                "0.4.5",
                "buildDay27",
                "newsMotionTitle",
                [
                    &[],
                    &["newsMotion", "newsCalendarWheel", "newsBackgroundSave"],
                    &["newsSmallDeltas"],
                ],
            ),
            (
                "0.4.4",
                "buildDay27",
                "newsPowerTitle",
                [&["newsPower", "newsPowerCli"], &["newsTrayQuit"], &[]],
            ),
            (
                "0.4.3",
                "buildDay27",
                "newsUpdatePreviewTitle",
                [&["newsUpdateDirect"], &["newsUpdateReadability"], &[]],
            ),
            (
                "0.4.2",
                "buildDay27",
                "newsUpdateConsentTitle",
                [&[], &[], &["newsUpdateConsentFix"]],
            ),
            (
                "0.4.1",
                "buildDay27",
                "newsUpdatesTitle",
                [&["newsUpdateChecks", "newsUpdatePrivacy"], &[], &[]],
            ),
            (
                "0.4.0",
                "buildDay26",
                "newsNameTitle",
                [&[], &["newsNameChange"], &[]],
            ),
            (
                "0.3.15",
                "buildDay26",
                "newsHistoryPrompt",
                [&[], &[], &["newsHistoryConfirm"]],
            ),
            (
                "0.3.14",
                "buildDay26",
                "newsPromptTitle",
                [&[], &[], &["newsPromptClick"]],
            ),
            (
                "0.3.13",
                "buildDay25",
                "newsRestoreTitle",
                [&["newsRestoreValue"], &[], &[]],
            ),
            (
                "0.3.12",
                "buildDay25",
                "newsMonitorHistory",
                [&["newsValueChanges"], &["newsHistoryMove"], &[]],
            ),
            (
                "0.3.11",
                "buildDay25",
                "newsWindowState",
                [&["newsRestoreWindow"], &[], &[]],
            ),
            (
                "0.3.10",
                "buildDay24",
                "newsOneRead",
                [&[], &["newsSingleButton", "newsFirstValues"], &[]],
            ),
            (
                "0.3.9",
                "buildDay24",
                "newsLimits",
                [
                    &["newsQuickResults"],
                    &["newsFieldLengths"],
                    &["newsSaveReason", "newsStableScroll"],
                ],
            ),
            (
                "0.3.8",
                "buildDay24",
                "newsDiagnosticsProfiles",
                [
                    &["newsOfflinePages", "newsDiagnosticErrors"],
                    &["newsReadQueue", "newsConnections", "newsReadStatus"],
                    &["newsCapture", "newsPlacementNames", "newsRefreshLock"],
                ],
            ),
            (
                "0.3.7",
                "buildDay24",
                "newsControlHistory",
                [
                    &["newsRunStatus", "newsCopyValue"],
                    &["newsAccessDetails", "newsRuleRow"],
                    &["newsLinkLock", "newsFadeOverlap"],
                ],
            ),
            (
                "0.3.6",
                "buildDay24",
                "newsCalendarSearch",
                [
                    &["newsVacation", "newsSearchExe"],
                    &["newsOnceDate"],
                    &["newsPausedRules", "newsProgramStart"],
                ],
            ),
            (
                "0.3.5",
                "buildDay24",
                "newsInspection",
                [
                    &["newsReport", "newsInputSummary", "newsXmlReview"],
                    &[
                        "newsAgenda",
                        "newsSettingsHint",
                        "newsProgramRules",
                        "newsGroupLock",
                        "newsApiStatus",
                    ],
                    &[
                        "newsReportFilter",
                        "newsSkipDate",
                        "newsLogin",
                        "newsSent",
                        "newsTabWidth",
                    ],
                ],
            ),
            (
                "0.3.4",
                "buildDay24",
                "newsPlanner",
                [
                    &[
                        "newsManual",
                        "newsClock",
                        "newsPlaces",
                        "newsPlanPreview",
                        "newsReadOnly",
                    ],
                    &["newsTimeline", "newsPalette"],
                    &["newsWheel", "newsMargin", "newsPartial", "newsSolar"],
                ],
            ),
            (
                "0.3.3",
                "buildDay24",
                "newsScale",
                [
                    &["newsVcp", "newsValues"],
                    &["newsNarrow", "newsSlider", "newsSymbol", "newsSetupScale"],
                    &["newsDpi"],
                ],
            ),
            (
                "0.3.2",
                "buildDay24",
                "newsInstaller",
                [
                    &[
                        "newsSetup",
                        "newsHotplug",
                        "newsInputs",
                        "newsStore",
                        "newsProfiles",
                    ],
                    &["newsPlugin"],
                    &["newsFrame", "newsAutorun"],
                ],
            ),
            (
                "0.3.1",
                "buildDay23",
                "newsLocal",
                [
                    &["newsMigration", "newsMode"],
                    &["newsLayouts"],
                    &["newsWindow"],
                ],
            ),
            (
                "0.3.0",
                "buildDay23",
                "newsTitle",
                [
                    &["newsTray", "newsRead", "newsInspect", "newsRules"],
                    &["newsLook"],
                    &[],
                ],
            ),
            (
                "0.1.0",
                "buildDay23",
                "newsStart",
                [&["newsDemo"], &[], &[]],
            ),
        ];
        let mut layouts = a.news_layout.borrow_mut();
        for (i, (version, date, title, sections)) in versions.into_iter().enumerate() {
            let installed = version == env!("CARGO_PKG_VERSION");
            let headline = t("releaseVersion").replace("{version}", version);
            let matches = |text: &str| text.to_lowercase().contains(&filter);
            let whole = [headline.as_str(), t(date), t(title)]
                .into_iter()
                .any(matches);
            let sections = groups
                .into_iter()
                .zip(sections)
                .filter_map(|(group, items)| {
                    let all = whole || matches(t(group.0));
                    let visible = items
                        .iter()
                        .copied()
                        .filter(|k| all || matches(t(k)))
                        .collect::<Vec<_>>();
                    (!visible.is_empty()).then_some((group, visible))
                })
                .collect::<Vec<_>>();
            if !whole && sections.is_empty() {
                continue;
            }
            let expanded = a.history_expanded(i);
            let header = if installed { 100 } else { 82 };
            let mut row = y + header;
            let order = self.shapes.len();
            if expanded {
                self.line(left + 1, row, width - 2);
                for ((name, icon, color), items) in sections {
                    row += 14;
                    if icon == "plus" {
                        self.shapes.push(Shape::Panel(
                            (left + 25, row + 6, 15, 15),
                            c.panel,
                            color,
                            8,
                        ));
                    }
                    self.shapes.push(Shape::Glyph(
                        (left + 21, row, 23, 27),
                        icon,
                        if icon == "plus" { 12 } else { 16 },
                        color,
                    ));
                    for (dx, span) in paint::match_spans(t(name), &filter, 14, 600) {
                        self.shapes.push(Shape::Panel(
                            (left + 47 + dx, row + 4, span + 2, 20),
                            c.soft,
                            c.soft,
                            4,
                        ));
                    }
                    self.words((left + 48, row, width - 73, 27), t(name), 14, 600, color);
                    row += 29;
                    for k in items {
                        self.shapes
                            .push(Shape::ColorDot(left + 33, row + 11, 2, c.muted));
                        let space = width - 77;
                        let bullet_start = row;
                        for line in layouts.entry(k).or_default().layout(t(k), space - 12) {
                            for (dx, span) in paint::match_spans(line, &filter, 14, 400) {
                                self.shapes.push(Shape::Panel(
                                    (left + 49 + dx, row + 1, span + 2, 19),
                                    c.soft,
                                    c.soft,
                                    4,
                                ));
                            }
                            self.text((left + 50, row, space, 21), line);
                            row += 21;
                        }
                        self.shapes.push(Shape::CopyArea(
                            (left + 50, bullet_start, space, row - bullet_start),
                            t(k).to_string(),
                        ));
                        row += 5;
                    }
                }
                row += 16;
            }
            let edge = if installed {
                paint::blend(c.edge, c.key, 0.36)
            } else {
                c.edge
            };
            self.shapes.insert(
                order,
                Shape::Panel((left, y, width, row - y), c.panel, edge, 14),
            );
            if let Some(prev) = dot {
                self.shapes.push(Shape::Panel(
                    (x + 8, prev + 10, 2, y + 24 - prev),
                    c.edge,
                    c.edge,
                    1,
                ));
            }
            dot = Some(y + 34);
            for (size, ink) in if installed {
                [(10, c.soft), (6, c.key)]
            } else {
                [(6, c.muted), (4, c.bg)]
            } {
                self.shapes.push(Shape::ColorDot(x + 9, y + 34, size, ink));
            }
            let label = format!(
                "{}\n{}\n{}\n{}",
                headline,
                t(date),
                t(title),
                t("installed")
            );
            let n = self.button(
                (left, y, width, header),
                label,
                "",
                Release(installed, expanded),
                Act::HistoryEntry(i),
            );
            n.cue = filter.clone();
            n.name = format!("{} · {} · {}", headline, t(title), t(date));
            n.surface = c.bg;
            y = row + 16;
        }
        if y == first_y {
            self.panel((left, y, width, 120));
            self.sub((left + 22, y + 15, width - 42, 40), t("noChanges"));
            self.hint((left + 22, y + 56, width - 42, 34), t("searchAgain"));
            y += 132;
        }
        self.bottom = y;
    }
}
