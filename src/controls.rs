use super::*;
use engine::Job;
use view::{Shape, Style::*};
use workspace::{Binding, Symbol};
pub const GESTURE: usize = 0x10000;
const ORDER: [u8; 8] = [0, 1, 2, 4, 5, 3, 6, 7];
pub const COLORS: [u32; 6] = [0x62d9c6, 0xffc561, 0x87bcff, 0xcda8ff, 0xff94a0, 0xa0dc72];
const ICONS: [&str; 3] = ["sun", "contrast", "volume-2"];
const PERIODS: [u32; 8] = [500, 750, 1000, 1500, 2000, 2500, 3000, 5000];

impl App {
    pub fn numeric_fields(&self, c: &mut Config) -> Check<()> {
        let number = |i| self.field(i).trim().parse::<u8>().map_err(|_| "wheelRange");
        if self.tab == 0 {
            c.steps = number(0)?;
            c.other_steps = [Some(number(3)?), Some(number(4)?)];
            c.toggle = [number(1)?, number(2)?];
        } else if self.tab == 2
            && let Some(i) = self.expanded
        {
            let s = &mut c
                .devices
                .entry(self.current().id.clone())
                .or_default()
                .options[i];
            s.step = Some(number(10)?);
            s.pair = Some([number(11)?, number(12)?]);
            if !self.field(13).is_empty() {
                s.color = Some(
                    u32::from_str_radix(self.field(13).trim().trim_start_matches('#'), 16)
                        .map_err(|_| "invalidChange")?,
                );
            }
        }
        c.check()
    }
    pub fn save_numbers(&mut self) -> Check<()> {
        if self.page != Page::Controls || self.dialog.is_some() || !self.nav_dirty {
            return Ok(());
        }
        let mut c = self.cfg.clone();
        self.numeric_fields(&mut c)?;
        self.persist(c)?;
        self.nav_dirty = false;
        Ok(())
    }
    pub fn turn(&mut self, which: usize, delta: isize) -> Check<()> {
        if !self.can_write() {
            return Err("realNotice");
        }
        let mut options = Symbol::default();
        let (mut ids, k) = if which == 0 || which >= GESTURE {
            let (target, k) = if which == 0 {
                (&self.cfg.target, self.cfg.field)
            } else {
                let val = which - GESTURE;
                let row = self
                    .cfg
                    .bindings
                    .get(val / 8)
                    .and_then(|list| list.iter().find(|r| r.mods == val as u8 % 8))
                    .ok_or("wheelNoTarget")?;
                (&row.target, row.field)
            };
            let ids = match target.as_str() {
                "pointer" | "primary" => {
                    let mut pt = POINT::default();
                    if target == "pointer" && self.real {
                        unsafe {
                            GetCursorPos(&mut pt);
                        }
                    }
                    let j = self
                        .panels
                        .iter()
                        .position(|m| {
                            pt.x >= m.x
                                && pt.x < m.x + m.width
                                && pt.y >= m.y
                                && pt.y < m.y + m.height
                        })
                        .unwrap_or(self.selected);
                    vec![self.panels[j].id.clone()]
                }
                id => self.members(id),
            };
            (ids, k)
        } else if which > 3 {
            let m = self.panels.get((which - 4) / 3).ok_or("monitorMissing")?;
            let k = (which - 4) % 3;
            if let Some(device) = self.cfg.devices.get(&m.id) {
                options = device.options[k].clone();
            }
            if delta == 0 && !options.middle || delta != 0 && !options.wheel {
                return Ok(());
            }
            (vec![m.id.clone()], k)
        } else {
            (vec![self.current().id.clone()], which - 1)
        };
        ids.retain(|id| {
            self.panels
                .iter()
                .any(|m| m.id == *id && !m.blocked && engine::levels(m)[k].is_some())
        });
        if ids.is_empty() {
            return Err("wheelNoTarget");
        }
        let steps = if delta == 0 {
            0
        } else {
            if !self.wheel_source[k]
                .as_ref()
                .is_some_and(|(source, targets)| *source == which && *targets == ids)
            {
                self.wheel_source[k] = Some((which, ids.clone()));
                self.wheel_offset[k] = 0;
            }
            let val = &mut self.wheel_offset[k];
            *val += delta.clamp(-2400, 2400) as i32;
            let count = *val / 120;
            *val %= 120;
            if count == 0 {
                return Ok(());
            }
            count as i16
        };
        let change = (steps * i16::from(options.step.unwrap_or(self.cfg.step(k)))).clamp(-100, 100);
        let pair = options.pair.unwrap_or(self.cfg.toggle);
        self.send(Job::Adjust(
            ids.clone(),
            k,
            change,
            (delta == 0).then_some(pair),
        ))?;
        self.interrupt_fades(&ids, Some(k), "interrupted");
        self.osd.push_back((k, ids));
        Ok(())
    }
    pub fn combination(&self, mods: u8) -> String {
        let mut parts = vec![];
        for (flag, label) in [(1, "ctrlKey"), (2, "shiftKey"), (4, "altKey")] {
            if mods & flag != 0 {
                parts.push(self.t(label));
            }
        }
        parts.push(self.t("wheel"));
        parts.join(" + ")
    }
    fn wheel_name(&self, id: &str) -> String {
        match id {
            "pointer" => self.t("underPointer").into(),
            "primary" => self.t("primaryScreen").into(),
            _ => self.target_name(id),
        }
    }
    pub fn binding(&mut self, scope: usize, row: usize, col: usize) -> Check<()> {
        self.save_numbers()?;
        let mut c = self.cfg.clone();
        if col == 4 {
            let Some(m) = ORDER
                .into_iter()
                .find(|m| *m >= scope as u8 && !c.bindings[scope].iter().any(|v| v.mods == *m))
            else {
                return Ok(());
            };
            c.bindings[scope].push(Binding::new(m, 0));
            return self.persist(c);
        }
        if col == 3 {
            c.bindings[scope].remove(row);
            return self.persist(c);
        }
        let mut v = if scope == 2 {
            Binding {
                mods: 0,
                field: c.field,
                target: c.target.clone(),
            }
        } else {
            c.bindings[scope][row].clone()
        };
        match col {
            0 => {
                let mods = &ORDER[scope..];
                let taken = mods
                    .iter()
                    .enumerate()
                    .filter(|(_, m)| {
                        c.bindings[scope]
                            .iter()
                            .any(|q| q.mods == **m && q.mods != v.mods)
                    })
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>();
                let labels = mods
                    .iter()
                    .map(|m| self.combination(*m))
                    .collect::<Vec<_>>();
                if let Some(i) = dropdown::pick(self.hwnd, &labels, &taken) {
                    v.mods = mods[i];
                } else {
                    return Ok(());
                }
            }
            1 => {
                if let Some(i) = menu(self.hwnd, &LEVELS.map(|k| self.t(k).into())) {
                    v.field = i;
                } else {
                    return Ok(());
                }
            }
            _ => {
                if let Some(id) = self.pick_target(&v.target, true) {
                    v.target = id
                } else {
                    return Ok(());
                }
            }
        }
        if scope == 2 {
            c.target = v.target;
            c.field = v.field;
        } else {
            c.bindings[scope][row] = v;
        }
        self.persist(c)
    }
    pub fn symbol(&mut self, k: usize, col: usize) -> Check<()> {
        self.save_numbers()?;
        let mut c = self.cfg.clone();
        if col == 5 {
            for d in c.devices.values_mut() {
                d.symbols = [false; 3];
            }
            return self.preference(c, true);
        }
        let step = c.step(k);
        let device = c.devices.entry(self.current().id.clone()).or_default();
        let s = &mut device.options[k];
        match col {
            0 => device.symbols[k] = !device.symbols[k],
            1 => {
                let marked = COLORS.iter().position(|&rgb| rgb == s.ink(k));
                let labels = COLORS.map(|color| format!("#{color:06X}"));
                let Some(i) = dropdown::decorated(
                    self.hwnd,
                    &labels,
                    &[],
                    marked,
                    dropdown::Decoration::Palette(&COLORS),
                ) else {
                    return Ok(());
                };
                s.color = Some(COLORS[i]);
                if self.expanded == Some(k) {
                    self.put(13, format!("#{:06X}", COLORS[i]));
                }
            }
            2 => {
                if self.expanded == Some(k) {
                    self.expanded = None;
                    return Ok(());
                }
                self.expanded = Some(k);
                self.put(10, s.step.unwrap_or(step));
                let pair = s.pair.unwrap_or(c.toggle);
                self.put(11, pair[0]);
                self.put(12, pair[1]);
                self.put(13, format!("#{:06X}", s.ink(k)));
                return Ok(());
            }
            3 => s.wheel = !s.wheel,
            4 => s.middle = !s.middle,
            _ => return Err("invalidChange"),
        }
        self.preference(c, true)
    }
    pub fn osd_setting(&mut self, duration: bool) -> Check<()> {
        let mut cfg = self.cfg.clone();
        if duration {
            if let Some(i) = menu(self.hwnd, &PERIODS.map(|n| format!("{n} ms"))) {
                cfg.duration = PERIODS[i];
            } else {
                return Ok(());
            }
        } else if let Some(i) = menu(
            self.hwnd,
            &["appTheme", "light", "dark"].map(|k| self.t(k).into()),
        ) {
            cfg.osd_theme = i;
        } else {
            return Ok(());
        }
        self.preference(cfg, false)
    }
}
impl Scene {
    pub fn section(&mut self, a: &App, y: i32, icon: &'static str, k: &str) {
        self.glyph((self.x + 19, y + 15, 23, 36), icon, self.colors.key);
        self.sub((self.x + 49, y + 15, self.w - 147, 36), a.t(k));
    }
    pub fn wheel_page(&mut self, a: &App, mut y: i32) -> i32 {
        let (x, w, c) = (self.x, self.w, self.colors);
        let r = x + w;
        let cfg = &a.cfg;
        let t = |k: &str| a.t(k);
        let stacked = w < 721;
        self.panel((x, y, w, if stacked { 138 } else { 114 }));
        self.section(a, y, "mouse", "wheelSteps");
        self.words((r - 208, y + 15, 139, 36), t("overSliders"), 13, 400, c.ink);
        self.button(
            (r - 72, y + 15, 55, 36),
            t("overSliders"),
            "",
            Toggle(cfg.wheel),
            Act::Toggle("overSliders"),
        );
        let col = (w - 24) / 3;
        for (i, key) in LEVELS.iter().enumerate() {
            let left = x + 19 + col * i as i32;
            if stacked {
                self.words((left, y + 55, col - 8, 20), t(key), 13, 600, c.ink);
                self.entry((left, y + 82, col - 32, 34), a, [0, 3, 4][i], t(key));
                self.text((left + col - 26, y + 82, 22, 34), "%");
                continue;
            }
            self.glyph((left, y + 61, 20, 34), ICONS[i], c.muted);
            self.words((left + 25, y + 61, col - 125, 34), t(key), 13, 600, c.ink);
            self.entry((left + col - 98, y + 61, 62, 34), a, [0, 3, 4][i], t(key));
            self.text((left + col - 28, y + 61, 20, 34), "%");
        }
        y += if stacked {
            138 + self.gap()
        } else {
            114 + self.gap()
        };
        for scope in 0..2 {
            let global = scope == 1;
            let key = if global { "globalWheel" } else { "trayWheel" };
            let on = if global { cfg.global } else { cfg.tray_wheel };
            let rows = &cfg.bindings[scope];
            let h = if on {
                147 + 43 * rows.len() as i32 + if global { 8 } else { 101 }
            } else {
                93
            };
            self.panel((x, y, w, h));
            self.section(a, y, if global { "globe" } else { "panel-bottom" }, key);
            self.button(
                (r - 72, y + 15, 55, 36),
                t(key),
                "",
                Toggle(on),
                Act::Toggle(key),
            );
            self.hint(
                (x + 21, y + 49, w - 42, 31),
                t(if global {
                    "globalWheelHint"
                } else {
                    "trayWheelHint"
                }),
            );
            if on {
                let cw = w - 75;
                let m1 = cw * 37 / 100;
                let m2 = cw * 27 / 100;
                let a1 = x + 21;
                let a2 = a1 + m1;
                let a3 = a2 + m2;
                for (start, label) in [(a1, "wheelCombo"), (a2, "wheelAction"), (a3, "wheelTarget")]
                {
                    self.hint((start, y + 81, 145, 25), t(label));
                }
                let mut yy = y + 108;
                for (i, v) in rows.iter().enumerate() {
                    for (j, (left, width, val)) in [
                        (a1, m1 - 10, a.combination(v.mods)),
                        (a2, m2 - 10, t(LEVELS[v.field]).into()),
                        (a3, r - 60 - a3, a.wheel_name(&v.target)),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        self.button(
                            (left, yy, width, 33),
                            val,
                            "",
                            Drop,
                            Act::Binding(scope, i, j),
                        );
                    }
                    self.button(
                        (r - 52, yy, 32, 33),
                        "",
                        "trash-2",
                        Icon,
                        Act::Binding(scope, i, 3),
                    )
                    .name = t("remove").into();
                    yy += 43;
                }
                if rows.len() < 8 - scope {
                    self.button(
                        (x + 16, yy - 5, 169, 32),
                        t("addBinding"),
                        "plus",
                        Flat,
                        Act::Binding(scope, 0, 4),
                    );
                }
                if !global {
                    self.line(x + 21, yy + 33, w - 42);
                    self.sub((a1, yy + 42, 200, 34), t("middleClick"));
                    self.button(
                        (r - 72, yy + 42, 55, 36),
                        t("middleClick"),
                        "",
                        Toggle(cfg.middle),
                        Act::Toggle("middleClick"),
                    );
                    yy += 86;
                    for (j, key) in ["firstValue", "secondValue"].iter().enumerate() {
                        let left = a1 + 109 * j as i32;
                        self.entry((left, yy, 62, 33), a, j + 1, t(key));
                        self.hint((left + 66, yy, 33, 33), if j == 0 { "%   ↔" } else { "%" });
                    }
                    self.button(
                        (a2, yy, m2 - 10, 33),
                        t(LEVELS[cfg.field]),
                        "",
                        Drop,
                        Act::Binding(2, 0, 1),
                    );
                    self.button(
                        (a3, yy, r - 60 - a3, 33),
                        a.wheel_name(&cfg.target),
                        "",
                        Drop,
                        Act::Binding(2, 0, 2),
                    );
                }
            }
            y += h + 18;
        }
        y
    }
    pub fn symbol_page(&mut self, a: &App, y: i32) -> i32 {
        let (x, w, c) = (self.x, self.w, self.colors);
        let r = x + w;
        let t = |k: &str| a.t(k);
        let height = if a.expanded.is_some() { 463 } else { 374 };
        self.panel((x, y, w, height));
        self.section(a, y, "panel-bottom", "symbols");
        self.button(
            (r - 145, y + 15, 124, 32),
            t("hideSymbols"),
            "",
            Plain,
            Act::Symbol(0, 5),
        )
        .enabled = a.cfg.devices.values().any(|d| d.symbols.contains(&true));
        self.hint((x + 21, y + 50, w - 42, 34), t("symbolHint"));
        self.x += 21;
        self.w -= 42;
        self.devices(a, y + 89);
        self.x = x;
        self.w = w;
        let device = &a.cfg.devices[&a.current().id];
        let mut yy = y + 136;
        for (i, key) in LEVELS.iter().enumerate() {
            let cfg = &device.options[i];
            self.button(
                (x + 15, yy + 5, 55, 36),
                t(key),
                "",
                Toggle(device.symbols[i]),
                Act::Symbol(i, 0),
            );
            self.glyph((x + 76, yy + 6, 21, 34), ICONS[i], c.muted);
            self.text((x + 106, yy + 6, 175, 34), t(key));
            self.shapes.push(Shape::Number(
                (r - 192, yy + 7, 32, 32),
                engine::levels(a.current())[i],
                cfg.ink(i),
            ));
            self.button(
                (r - 150, yy + 6, 83, 34),
                t("symbolColor"),
                "",
                Swatch(cfg.ink(i)),
                Act::Symbol(i, 1),
            );
            self.button(
                (r - 58, yy + 6, 36, 34),
                "",
                "sliders-horizontal",
                if a.expanded == Some(i) {
                    Tab(true)
                } else {
                    Icon
                },
                Act::Symbol(i, 2),
            )
            .name = t("settings").into();
            yy += 51;
            if a.expanded == Some(i) {
                for (j, (label, on)) in [("wheel", cfg.wheel), ("middleClick", cfg.middle)]
                    .into_iter()
                    .enumerate()
                {
                    self.button(
                        (x + 21, yy, 149, 35),
                        t(label),
                        "",
                        CheckBox(on),
                        Act::Symbol(i, 3 + j),
                    );
                    if j == 0 {
                        self.hint((r - 254, yy, 178, 35), t("wheelSteps"));
                        self.entry((r - 88, yy, 64, 34), a, 10, t("wheelSteps"));
                        self.entry((x + 176, yy, 110, 34), a, 13, t("customColor"));
                    } else {
                        self.entry((r - 198, yy, 65, 34), a, 11, t("firstValue"));
                        self.text((r - 122, yy, 27, 34), "↔");
                        self.entry((r - 88, yy, 64, 34), a, 12, t("secondValue"));
                    }
                    yy += 43;
                }
            }
            if i < 2 {
                self.line(x + 21, yy - 3, w - 42);
            }
        }
        self.hint((x + 21, yy + 8, w - 42, 62), t("symbolHelp"));
        y + height
    }
    pub fn osd_page(&mut self, a: &App, y: i32) -> i32 {
        let (x, w) = (self.x, self.w);
        let r = x + w;
        let t = |k: &str| a.t(k);
        self.panel((x, y, w, 472));
        self.section(a, y, "panel-top", "osdShow");
        self.button(
            (r - 72, y + 15, 55, 35),
            t("osdShow"),
            "",
            Toggle(a.cfg.osd),
            Act::Toggle("osdShow"),
        );
        self.hint((x + 21, y + 49, w - 42, 27), t("osdHint"));
        self.shapes.push(Shape::Grid((x + 21, y + 82, w - 42, 139)));
        let pos = a.cfg.position as i32;
        let ox = x + 34 + (w - 385) * (pos % 3) / 2;
        let oy = y + 91 + (pos / 3) * 17;
        let colors = view::Colors::new(match a.cfg.osd_theme {
            1 => false,
            2 => true,
            _ => a.dark(),
        });
        self.shapes.push(Shape::Panel(
            (ox, oy, 317, 86),
            colors.panel,
            colors.edge,
            13,
        ));
        let value = a.current().brightness.unwrap_or(50);
        self.words(
            (ox + 18, oy + 6, 175, 28),
            t("brightness"),
            15,
            620,
            colors.ink,
        );
        self.words(
            (ox + 255, oy + 6, 54, 28),
            format!("{value} %"),
            14,
            600,
            colors.key,
        );
        self.shapes.push(Shape::Panel(
            (ox + 18, oy + 37, 276, 6),
            colors.edge,
            colors.edge,
            3,
        ));
        self.shapes.push(Shape::Panel(
            (ox + 18, oy + 37, 276 * value as i32 / 100, 6),
            colors.key,
            colors.key,
            3,
        ));
        self.hint(
            (ox + 18, oy + 48, 277, 25),
            format!("{} · {}", a.name(a.selected), a.current().model),
        );
        self.text((x + 21, y + 248, 192, 42), t("osdPosition"));
        for (i, key) in POSITION.iter().enumerate() {
            self.button(
                (
                    r - 193 + 59 * (i as i32 % 3),
                    y + 232 + 27 * (i as i32 / 3),
                    54,
                    23,
                ),
                t(key),
                "",
                Position(pos == i as i32),
                Act::Position(i),
            );
        }
        for (j, (key, value)) in [
            ("osdDuration", format!("{} ms", a.cfg.duration)),
            (
                "theme",
                t(["appTheme", "light", "dark"][a.cfg.osd_theme]).into(),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let yy = y + 322 + j as i32 * 48;
            self.text((x + 21, yy, 235, 36), t(key));
            self.button(
                (r - 195, yy, 174, 36),
                value,
                "",
                Drop,
                Act::OsdSetting(j == 0),
            );
        }
        self.button(
            (r - 344, y + 419, 323, 36),
            t("osdPreview"),
            "eye",
            Plain,
            Act::Osd,
        );
        y + 472
    }
}
