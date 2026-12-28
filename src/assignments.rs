//! Profile controls only edit draft fields. Even a slider drag never queues a device job.
use super::*;
use view::Style::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Expand(usize),
    Toggle(usize, usize),
    Copy(usize),
    Category(usize),
}

const CAPTURE: usize = 200;
const CATEGORY: usize = 201;
const BINDING: usize = 2000;
const OPEN: usize = 2100;
const ENABLED: usize = 2200;
pub const FIRST_LEVEL: usize = 2500;
const WHEEL: usize = 2800;
const ICONS: [&str; 3] = ["sun", "contrast", "volume-2"];

pub fn field(j: usize, k: usize) -> usize {
    FIRST_LEVEL + 3 * j + k
}
fn checked(j: usize, k: usize) -> usize {
    ENABLED + 3 * j + k
}
fn current_input(m: &ddc::Display) -> Option<u8> {
    m.input
        .filter(|n| !m.input_requested && (1..=255).contains(n))
        .map(|n| n as u8)
}
impl App {
    pub fn assignment_height(&self, i: usize) -> i32 {
        let mut h = if self.field(CAPTURE) == "1" { 99 } else { 0 };
        for j in self
            .order()
            .into_iter()
            .filter(|&j| !self.panels[j].blocked)
        {
            h += 48
                + if self.field(OPEN + j) == "1" {
                    162
                } else if (0..3).any(|k| self.field(checked(j, k)) == "1") {
                    24
                } else {
                    0
                };
        }
        h + 67 * self.offline_assignments(i).len() as i32
    }
    pub fn begin_assignments(&mut self, p: Option<&workspace::Profile>) {
        for j in 0..self.panels.len() {
            let m = &self.panels[j];
            let id = m.id.clone();
            let input = p.and_then(|p| p.inputs.get(&id).copied().flatten());
            let saved = p
                .and_then(|p| p.levels.get(&id).copied())
                .unwrap_or_default();
            let live = engine::levels(m);
            self.put(BINDING + j, id);
            self.put(j + 1, input.unwrap_or(0));
            for (k, v) in saved.into_iter().enumerate() {
                self.put(checked(j, k), u8::from(v.is_some()));
                if let Some(n) = v.or(live[k]) {
                    self.put(field(j, k), n);
                }
            }
        }
    }
    fn bound(&self, j: usize) -> Check<&ddc::Display> {
        self.panels
            .get(j)
            .filter(|m| self.field(BINDING + j) == m.id)
            .ok_or("monitorMissing")
    }
    fn draft_levels(&self, j: usize) -> Check<[Option<u8>; 3]> {
        let mut values = [None; 3];
        for (k, slot) in values.iter_mut().enumerate() {
            if self.field(checked(j, k)) == "1" {
                let text = self.field(field(j, k));
                *slot = Some(
                    text.parse::<u8>()
                        .ok()
                        .filter(|v| *v <= 100 && text.bytes().all(|b| b.is_ascii_digit()))
                        .ok_or("profileRange")?,
                );
            }
        }
        Ok(values)
    }
    pub fn save_assignments(&self, p: &mut workspace::Profile) -> Check<()> {
        for j in 0..self.panels.len() {
            let m = self.bound(j)?;
            if m.blocked || m.id.is_empty() {
                continue;
            }
            let n = self
                .field(j + 1)
                .parse::<u8>()
                .map_err(|_| "invalidChange")?;
            if n != 0 || p.inputs.contains_key(&m.id) {
                p.inputs.insert(m.id.clone(), (n != 0).then_some(n));
            }
            let values = self.draft_levels(j)?;
            if values.iter().any(Option::is_some) {
                p.levels.insert(m.id.clone(), values);
            } else {
                p.levels.remove(&m.id);
            }
        }
        Ok(())
    }
    pub fn begin_capture(&mut self) -> Check<()> {
        self.put(CAPTURE, 1);
        let available = self
            .panels
            .iter()
            .any(|m| !m.blocked && current_input(m).is_some());
        self.capture_category(0, available)
    }
    fn capture_category(&mut self, category: usize, active: bool) -> Check<()> {
        if self.field(CAPTURE) != "1" || category > 3 {
            return Err("invalidChange");
        }
        self.put(CATEGORY + category, u8::from(active));
        for j in 0..self.panels.len() {
            let m = self.bound(j)?;
            if m.blocked {
                continue;
            }
            if category == 0 {
                let input = current_input(m).filter(|_| active).unwrap_or(0);
                self.put(j + 1, input);
            } else {
                let k = category - 1;
                let v = engine::levels(m)[k].filter(|_| active);
                self.put(checked(j, k), u8::from(v.is_some()));
                if let Some(value) = v {
                    self.put(field(j, k), value);
                }
            }
        }
        Ok(())
    }
    pub fn profile_action(&mut self, action: Action) -> Check<()> {
        if !matches!(self.dialog, Some(Dialog::Profile(_))) {
            return Err("invalidChange");
        }
        match action {
            Action::Expand(j) => {
                self.bound(j)?;
                self.put(OPEN + j, u8::from(self.field(OPEN + j) != "1"));
                return Ok(());
            }
            Action::Category(c) => self.capture_category(c, self.field(CATEGORY + c) != "1")?,
            Action::Copy(j) => {
                let m = self.bound(j)?;
                if m.blocked {
                    return Err("monitorMissing");
                }
                for (k, v) in engine::levels(m).into_iter().enumerate() {
                    if let Some(n) = v {
                        self.put(checked(j, k), 1);
                        self.put(field(j, k), n);
                    }
                }
            }
            Action::Toggle(j, k) if k < 3 => {
                let m = self.bound(j)?;
                let enable = self.field(checked(j, k)) != "1";
                if m.blocked
                    || (enable
                        && engine::levels(m)[k].is_none()
                        && self.field(field(j, k)).is_empty())
                {
                    return Err("cliControl");
                }
                self.put(checked(j, k), u8::from(enable));
            }
            _ => return Err("invalidChange"),
        }
        self.nav_dirty = true;
        Ok(())
    }
    pub fn profile_level(&mut self, j: usize, k: usize, v: u8) -> Check<bool> {
        if !matches!(self.dialog, Some(Dialog::Profile(_)))
            || k >= 3
            || self.field(OPEN + j) != "1"
            || self.field(checked(j, k)) != "1"
        {
            return Ok(false);
        }
        let m = self.bound(j)?;
        if m.blocked || engine::levels(m)[k].is_none() {
            return Err("cliControl");
        }
        self.put(field(j, k), v.min(100));
        self.nav_dirty = true;
        Ok(true)
    }
    pub fn profile_wheel(&mut self, j: usize, k: usize, delta: isize) -> Check<bool> {
        if k >= 3 || !matches!(self.dialog, Some(Dialog::Profile(_))) {
            return Ok(false);
        }
        let idx = WHEEL + 3 * j + k;
        let part =
            self.field(idx).parse::<i32>().unwrap_or_default() + delta.clamp(-2400, 2400) as i32;
        self.put(idx, part % 120);
        let v = self.field(field(j, k)).parse::<u8>().unwrap_or_default();
        self.profile_level(
            j,
            k,
            (i32::from(v) + part / 120 * i32::from(self.cfg.step(k))).clamp(0, 100) as u8,
        )
    }
}

impl Scene {
    pub fn profile_editor(&mut self, a: &App, i: usize, left: i32, mut y: i32, w: i32) -> i32 {
        let t = |key: &str| a.t(key);
        let right = left + w;
        let c = self.colors;
        if a.field(CAPTURE) == "1" {
            self.hint((left, y, w, 23), t("profileCapture"));
            y += 25;
            for (k, key) in ["sources", "brightness", "contrast", "volume"]
                .iter()
                .enumerate()
            {
                let x = left + (k % 2) as i32 * w / 2;
                let top = y + (k / 2) as i32 * 32;
                self.button(
                    (x, top, w / 2 - 5, 30),
                    t(key),
                    "",
                    CheckBox(a.field(CATEGORY + k) == "1"),
                    Act::Profile(Action::Category(k)),
                )
                .enabled = a.panels.iter().any(|m| {
                    !m.blocked
                        && if k == 0 {
                            current_input(m).is_some()
                        } else {
                            engine::levels(m)[k - 1].is_some()
                        }
                });
            }
            y += 74;
        }
        for j in a.order().into_iter().filter(|&j| !a.panels[j].blocked) {
            let name = a.name(j);
            let input = a.field(j + 1).parse::<u8>().unwrap_or_default();
            let label = if input == 0 {
                t("keep").into()
            } else if a.ports(j).contains(&input) {
                a.describe(j, input, false)
            } else {
                format!("{} · {}", a.standard(input), t("unavailable"))
            };
            self.text((left, y, 138, 37), &name);
            self.button(
                (left + 144, y, w - 252, 37),
                &label,
                "",
                Drop,
                Act::Key(j + 1),
            )
            .name = format!("{name} · {} · {label}", t("trayInput"));
            let open = a.field(OPEN + j) == "1";
            let title = t(if open {
                "profileCollapse"
            } else {
                "profileExpand"
            });
            let levels = a.draft_levels(j);
            let details = match &levels {
                Ok(v) => v
                    .iter()
                    .enumerate()
                    .filter_map(|(k, n)| n.map(|v| format!("{} {v} %", t(LEVELS[k]))))
                    .collect::<Vec<_>>()
                    .join(" · "),
                Err(key) => t(key).to_owned(),
            };
            self.button(
                (right - 100, y, 100, 37),
                t("profileValues"),
                if open { "chevron-up" } else { "chevron-down" },
                if open { Tab(true) } else { Plain },
                Act::Profile(Action::Expand(j)),
            )
            .name = format!("{title} · {name} {details}");
            y += 42;
            if open {
                let live = engine::levels(&a.panels[j]);
                for (k, key) in LEVELS.iter().enumerate() {
                    let enabled = a.field(checked(j, k)) == "1";
                    let available = live[k].is_some();
                    let title = format!("{name} · {}", t(key));
                    let check = self.button(
                        (left, y, 134, 34),
                        t(key),
                        "",
                        CheckBox(enabled),
                        Act::Profile(Action::Toggle(j, k)),
                    );
                    check.name = format!("{} · {title}", t("profileInclude"));
                    check.enabled = available || enabled || !a.field(field(j, k)).is_empty();
                    self.glyph((left + 136, y, 20, 34), ICONS[k], c.muted);
                    if available {
                        let value = a
                            .field(field(j, k))
                            .parse::<u8>()
                            .ok()
                            .filter(|v| *v <= 100);
                        let slider = self.button(
                            (left + 162, y, w - 244, 34),
                            &title,
                            "",
                            Slider(value),
                            Act::ProfileSlider(j, k),
                        );
                        slider.enabled = enabled;
                        // An unchecked value is a preview. Let the scene draw it in
                        // the current theme instead of disabling a native EDIT.
                        let index = field(j, k);
                        let digits = (right - 64, y + 7, 34, 20);
                        if enabled {
                            let edge = if a.limit_field == Some(index) {
                                c.warn
                            } else {
                                c.edge
                            };
                            self.shapes.push(view::Shape::Panel(
                                (right - 72, y, 72, 34),
                                c.panel,
                                edge,
                                8,
                            ));
                            let edit =
                                self.button(digits, a.field(index), "", Edit, Act::Field(index));
                            edit.name = format!("{title} (%)");
                            edit.right_align = true;
                        } else {
                            self.shapes.push(view::Shape::Text(
                                digits,
                                a.field(index).into(),
                                14,
                                400,
                                c.muted,
                                DT_RIGHT,
                            ));
                        }
                        self.words((right - 25, y, 18, 34), "%", 14, 400, c.muted);
                    } else {
                        let mut label = t("unavailable").to_string();
                        if enabled {
                            label.push_str(&format!(" · {} %", a.field(field(j, k))));
                        }
                        self.words(
                            (left + 164, y, w - 164, 34),
                            label,
                            13,
                            500,
                            if enabled { c.warn } else { c.muted },
                        );
                    }
                    y += 39;
                }
                let copy = self.button(
                    (left, y, w, 32),
                    t("profileCopy"),
                    "copy",
                    Flat,
                    Act::Profile(Action::Copy(j)),
                );
                copy.name = format!("{} · {name}", t("profileCopy"));
                copy.enabled = live.iter().any(Option::is_some);
                y += 40;
                self.line(left, y, w);
                y += 5;
            } else if !details.is_empty() {
                match levels {
                    Ok(v) => self.profile_values(left, y, v),
                    Err(key) => self.words((left, y, w, 22), t(key), 13, 500, c.warn),
                }
                y += 24;
            }
            y += 6;
        }
        for (j, op) in a.offline_assignments(i).into_iter().enumerate() {
            if a.field(1000 + j) == "1" {
                continue;
            }
            let title = a.offline_name(&op.id);
            self.hint((left, y, w - 120, 36), &title);
            self.button(
                (right - 115, y, 115, 36),
                t("remove"),
                "",
                Flat,
                Act::ForgetInput(j),
            )
            .name = format!("{} · {title}", t("remove"));
            y += 35;
            let mut dx = 0;
            if let Some(n) = op.input {
                self.glyph((left, y, 18, 22), "cable", c.muted);
                self.hint((left + 22, y, 110, 22), a.standard(n));
                dx = 135;
            }
            self.profile_values(left + dx, y, op.levels);
            y += 32;
        }
        y
    }
    pub fn profile_value(&mut self, x: i32, y: i32, k: usize, n: u8) {
        self.glyph((x, y, 18, 22), ICONS[k], self.colors.muted);
        self.words(
            (x + 22, y, 47, 22),
            format!("{n} %"),
            13,
            550,
            self.colors.ink,
        );
    }
    pub fn profile_values(&mut self, mut x: i32, y: i32, values: [Option<u8>; 3]) {
        for (k, v) in values.into_iter().enumerate() {
            if let Some(n) = v {
                self.profile_value(x, y, k, n);
                x += 72;
            }
        }
    }
}
impl App {
    pub fn offline_name(&self, id: &str) -> String {
        let name = self
            .cfg
            .devices
            .get(id)
            .map(|d| d.name.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.t("monitor"));
        format!("{name} · {}", self.t("offline"))
    }
}
