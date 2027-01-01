//! Import choices are transient. Only validated profiles or remapped settings are saved.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use view::Style::*;

#[derive(Default)]
pub struct Preview {
    version: String,
    sources: Vec<String>,
    rows: Vec<Row>,
}
struct Row {
    changes: Vec<(usize, u8)>,
    command: String,
}
fn normalize(value: &str) -> String {
    value.to_lowercase().split_whitespace().collect()
}
struct Review {
    profile: Check<workspace::Profile>,
    same: Option<String>,
    checked: bool,
}
const MAPPING: usize = 1000;
const SELECT: usize = 2000;
const LABEL: usize = 3000;
pub const NAME_LIMIT: usize = 48;
impl App {
    pub fn preview_xml(&mut self, bytes: &[u8]) -> Check<()> {
        let items = commands::entries(bytes)?;
        let mut preview = Preview {
            version: items.version,
            ..Default::default()
        };
        let mut names = vec![];
        for item in items.rows {
            let mut row = Row {
                changes: vec![],
                command: item.command,
            };
            for (source, code) in item.changes.unwrap_or_default() {
                let key = normalize(&source);
                let index = preview
                    .sources
                    .iter()
                    .position(|k| normalize(k) == key)
                    .unwrap_or_else(|| {
                        preview.sources.push(source);
                        preview.sources.len() - 1
                    });
                if index >= 128 {
                    return Err("importTooLarge");
                }
                row.changes.push((index, code));
            }
            preview.rows.push(row);
            names.push(if item.name.is_empty() {
                self.t("importDefaultName")
                    .replace("{number}", &item.slot.to_string())
            } else {
                item.name
            });
        }
        self.edit(Dialog::Import);
        self.nav_dirty = false;
        for (i, source) in preview.sources.iter().enumerate() {
            let key = normalize(source);
            // Ordinals in another utility need not be Windows display numbers.
            if key.is_empty() || (key.len() <= 2 && key.bytes().all(|v| v.is_ascii_digit())) {
                continue;
            }
            let matches_unit_code = self.panels.iter().any(|d| normalize(&d.unit_code) == key);
            let mut targets = self.panels.iter().filter(|d| {
                if matches_unit_code {
                    return normalize(&d.unit_code) == key;
                }
                normalize(&d.model) == key
                    || self
                        .cfg
                        .devices
                        .get(&d.id)
                        .is_some_and(|s| normalize(&s.name) == key)
            });
            if let Some(target) = targets.next()
                && targets.next().is_none()
                && !target.blocked
            {
                self.put(MAPPING + i, target.id.clone());
            }
        }
        self.preview = preview;
        for (i, name) in names.into_iter().enumerate() {
            self.put(LABEL + i, name);
        }
        Ok(())
    }
    fn row_profile(&self, i: usize, cfg: &Config) -> Check<workspace::Profile> {
        if self.preview.rows[i].changes.is_empty() {
            return Err("importUnsupported");
        }
        let name = self.field(LABEL + i).trim();
        if !workspace::clean(name, NAME_LIMIT) {
            return Err("importInvalidName");
        }
        if cfg
            .profiles
            .iter()
            .any(|p| self.profile_name(p).to_lowercase() == name.to_lowercase())
        {
            return Err("importDuplicate");
        }
        let mut inputs = BTreeMap::new();
        for &(src, port) in &self.preview.rows[i].changes {
            let id = self.field(MAPPING + src);
            let j = self
                .panels
                .iter()
                .position(|m| m.id == id && !m.blocked)
                .ok_or("importUnmapped")?;
            if !self.ports(j).contains(&port) {
                return Err("importMissingPort");
            }
            if inputs.insert(id.to_string(), Some(port)).is_some() {
                return Err("importCollision");
            }
        }
        Ok(workspace::Profile {
            name: name.into(),
            inputs,
            ..Default::default()
        })
    }
    fn review_xml(&self) -> Vec<Review> {
        let mut cfg = self.cfg.clone();
        (0..self.preview.rows.len())
            .map(|i| {
                let profile = self.row_profile(i, &cfg);
                let same = profile
                    .as_ref()
                    .ok()
                    .and_then(|p| {
                        self.cfg.profiles.iter().find(|q| {
                            q.levels.values().flatten().all(Option::is_none)
                                && q.inputs.values().flatten().count() == p.inputs.len()
                                && p.inputs.iter().all(|(id, n)| q.inputs.get(id) == Some(n))
                        })
                    })
                    .map(|p| self.profile_name(p));
                let checked = match self.field(SELECT + i) {
                    "1" => true,
                    "0" => false,
                    _ => profile.is_ok() && same.is_none(),
                };
                if checked && let Ok(p) = &profile {
                    cfg.profiles.push(p.clone());
                }
                Review {
                    profile,
                    same,
                    checked,
                }
            })
            .collect()
    }
    pub fn xml_ready(&self) -> bool {
        !self.preview.rows.is_empty()
    }
    pub fn xml_selection(&self) -> (usize, bool) {
        let review = self.review_xml();
        let count = review
            .iter()
            .filter(|r| r.checked && r.profile.is_ok())
            .count();
        let valid = review.iter().all(|r| !r.checked || r.profile.is_ok());
        (
            count,
            valid && count > 0 && self.cfg.profiles.len() + count <= 128,
        )
    }
    pub fn toggle_xml(&mut self, field: usize) -> Check<()> {
        let list = self.review_xml();
        let row = list.get(field - SELECT).ok_or("importInvalid")?;
        if !row.checked && row.profile.is_err() {
            return Err("importInvalid");
        }
        self.put(field, u8::from(!row.checked));
        Ok(())
    }
    pub fn import_profiles(&self, cfg: &mut Config) -> Check<()> {
        let before = cfg.profiles.len();
        for row in self.review_xml().into_iter().filter(|r| r.checked) {
            let mut profile = row.profile?;
            profile.id = unique();
            cfg.profiles.push(profile);
        }
        if cfg.profiles.len() == before {
            return Err("noMapping");
        }
        cfg.check()
    }
    pub fn preview_backup(&mut self, data: &[u8]) -> Check<()> {
        let c = Config::for_review(data, &self.cfg.lang)?;
        let sources: BTreeSet<_> = c
            .devices
            .keys()
            .chain(c.profiles.iter().flat_map(workspace::Profile::targets))
            .chain(c.groups.iter().flat_map(|g| g.members.iter()))
            .cloned()
            .collect();
        if sources.len() > 128 {
            return Err("backupInvalid");
        }
        self.edit(Dialog::Restore);
        for (i, id) in sources.iter().enumerate() {
            if self.panels.iter().any(|m| m.id == *id) {
                self.put(MAPPING + i, id);
            }
        }
        self.preview = Preview {
            version: String::new(),
            sources: sources.into_iter().collect(),
            rows: vec![],
        };
        self.pending_config = Some(c);
        Ok(())
    }
    pub fn remapped(&self) -> Check<Config> {
        let mut c = self.pending_config.clone().ok_or("backupFailed")?;
        if self.field(900) != "1" {
            c.disable_automation();
        }
        let mut used = BTreeSet::new();
        let mut ids = BTreeMap::new();
        for (i, source) in self.preview.sources.iter().enumerate() {
            let dest = self.field(MAPPING + i);
            if !dest.is_empty() && !self.panels.iter().any(|m| m.id == dest) {
                return Err("monitorMissing");
            }
            let dest = if dest.is_empty() {
                source.as_str()
            } else {
                dest
            };
            if !used.insert(dest) {
                return Err("mappingConflict");
            }
            ids.insert(source.as_str(), dest);
        }
        let mapped = |id: String| ids.get(id.as_str()).map(|v| v.to_string()).unwrap_or(id);
        c.devices = c
            .devices
            .into_iter()
            .map(|(id, v)| (mapped(id), v))
            .collect();
        for p in &mut c.profiles {
            p.levels = std::mem::take(&mut p.levels)
                .into_iter()
                .map(|(id, v)| (mapped(id), v))
                .collect();
            p.inputs = std::mem::take(&mut p.inputs)
                .into_iter()
                .map(|(id, v)| (mapped(id), v))
                .collect();
        }
        for g in &mut c.groups {
            for id in &mut g.members {
                *id = mapped(std::mem::take(id));
            }
        }
        for p in &mut c.plans {
            p.target = mapped(std::mem::take(&mut p.target));
        }
        if let Some((source, group)) = c.sync.take() {
            c.sync = Some((mapped(source), group));
        }
        if let Some((source, group)) = c.saved_sync.take() {
            c.saved_sync = Some((mapped(source), group));
        }
        c.target = mapped(c.target);
        for b in c.bindings.iter_mut().flatten() {
            b.target = mapped(std::mem::take(&mut b.target));
        }
        c.check()?;
        Ok(c)
    }
    pub fn choose_mapping(&mut self, index: usize) -> Check<()> {
        if index >= self.preview.sources.len() {
            return Err("noMapping");
        }
        let mut list = vec![
            self.t(if self.dialog == Some(Dialog::Import) {
                "importChoose"
            } else {
                "keep"
            })
            .into(),
        ];
        let xml = self.dialog == Some(Dialog::Import);
        let mut ids = vec![String::new()];
        for (i, d) in self
            .panels
            .iter()
            .enumerate()
            .filter(|(_, m)| !xml || !m.blocked)
        {
            list.push(format!("{} · {} · {}", d.number, self.name(i), d.model));
            ids.push(d.id.clone());
        }
        if let Some(j) = menu(self.hwnd, &list) {
            self.put(MAPPING + index, &ids[j]);
            self.nav_dirty = true;
        }
        Ok(())
    }
}
impl Scene {
    pub fn preview_rows(&mut self, a: &App, b: view::Rect) -> i32 {
        let (x, mut y, w, _) = b;
        let t = |k: &str| a.t(k);
        let xml = a.dialog == Some(Dialog::Import);
        if let Some(c) = &a.pending_config {
            self.sub(
                (x, y, w, 30),
                format!(
                    "{} {}     {} {}     {} {}     {} {}",
                    t("profiles"),
                    c.profiles.len(),
                    t("groups"),
                    c.groups.len(),
                    t("myPlans"),
                    c.plans.len(),
                    t("autoRules"),
                    c.rules.len()
                ),
            );
            y += 35;
        }
        if xml {
            if !a.xml_ready() {
                self.hint((x, y, w, 42), t("importStart"));
                self.hint((x, y + 43, w, 50), t("importLocation"));
                self.copy_last();
                self.button(
                    (x, y + 100, 244, 36),
                    t("importPick"),
                    "folder-open",
                    Primary,
                    Act::Xml,
                );
                return y + 142;
            }
            self.sub(
                (x, y, w - 175, 36),
                t("importSource").replace("{version}", &a.preview.version),
            );
            self.button(
                (x + w - 164, y, 164, 36),
                t("importOther"),
                "folder-open",
                Plain,
                Act::Xml,
            );
            y += 48;
            let total = a.preview.sources.len();
            let matched = (0..total)
                .filter(|i| {
                    a.panels
                        .iter()
                        .any(|m| !m.blocked && m.id == a.field(MAPPING + i))
                })
                .count();
            self.hint(
                (x + w / 2, y, w / 2, 28),
                t("importMapped")
                    .replace("{matched}", &matched.to_string())
                    .replace("{total}", &total.to_string()),
            );
        }
        self.sub((x, y, w / 2, 28), t("importMonitors"));
        y += 31;
        if !xml {
            self.hint((x, y, w, 28), t("mappingHint"));
            y += 32;
        }
        for (i, src) in a.preview.sources.iter().enumerate() {
            let source = if xml {
                if src.is_empty() {
                    t("importImplicit").into()
                } else {
                    src.clone()
                }
            } else {
                a.pending_config
                    .as_ref()
                    .and_then(|c| c.devices.get(src))
                    .map(|d| d.name.clone())
                    .filter(|v| !v.is_empty())
                    .unwrap_or_else(|| format!("{} {}", t("display"), i + 1))
            };
            let selected = a.field(MAPPING + i);
            let dest = a
                .panels
                .iter()
                .enumerate()
                .find(|(_, m)| m.id == selected)
                .map(|(j, m)| format!("{} · {} · {}", m.number, a.name(j), m.model))
                .unwrap_or_else(|| t(if xml { "importChoose" } else { "keep" }).into());
            let accessible = t("importMatch").replace("{source}", &source);
            self.text((x, y, w / 2 - 34, 36), source);
            self.copy_last();
            self.glyph(
                (x + w / 2 - 30, y, 22, 36),
                "arrow-right",
                self.colors.muted,
            );
            self.button((x + w / 2, y, w / 2, 36), &dest, "", Drop, Act::Mapping(i))
                .name = format!("{accessible} · {dest}");
            y += 44;
        }
        if !xml {
            self.button(
                (x, y, w, 34),
                t("allowRules"),
                "",
                CheckBox(a.field(900) == "1"),
                Act::Key(900),
            );
            self.hint((x, y + 35, w, 44), t("allowHint"));
            self.shapes.push(view::Shape::Panel(
                (x, y + 88, w, 64),
                self.colors.side,
                self.colors.edge,
                8,
            ));
            self.glyph((x + 10, y + 98, 20, 44), "triangle-alert", self.colors.warn);
            self.words(
                (x + 40, y + 95, w - 54, 52),
                t("backupWarning"),
                13,
                400,
                self.colors.warn,
            );
            return y + 162;
        }
        let review = a.review_xml();
        let selected = review
            .iter()
            .filter(|v| v.checked && v.profile.is_ok())
            .count();
        self.sub((x, y, w / 2, 34), t("importPreview"));
        self.hint(
            (x + w / 2, y, w / 2, 34),
            t("importCount")
                .replace("{selected}", &selected.to_string())
                .replace("{total}", &a.preview.rows.len().to_string()),
        );
        y += 40;
        for (i, (row, review)) in a.preview.rows.iter().zip(review).enumerate() {
            let checked = review.checked;
            self.button(
                (x, y, 32, 36),
                "",
                "",
                CheckBox(checked),
                Act::Key(SELECT + i),
            )
            .name = t("importItem").replace("{number}", &(i + 1).to_string());
            self.nodes.last_mut().unwrap().enabled = checked || review.profile.is_ok();
            let lw = (w / 3).min(230);
            self.entry(
                (x + 38, y, lw, 36),
                a,
                LABEL + i,
                &t("importName").replace("{number}", &(i + 1).to_string()),
            );
            let (label, ink) = match review.profile {
                Ok(p) => {
                    let labels =
                        p.inputs
                            .iter()
                            .filter_map(|(id, n)| {
                                a.panels.iter().position(|m| m.id == *id).map(|j| {
                                    format!("{} → {}", a.name(j), a.port(j, n.unwrap_or(0)))
                                })
                            })
                            .collect::<Vec<_>>()
                            .join("   ");
                    (labels, self.colors.key)
                }
                Err(k) => (t(k).to_string(), self.colors.warn),
            };
            let available = w - lw - 90;
            let rows = paint::lines(&label, available);
            for (j, text) in rows.iter().enumerate() {
                self.words(
                    (x + lw + 50, y + 7 + 19 * j as i32, available, 20),
                    text,
                    12,
                    500,
                    ink,
                );
            }
            self.button(
                (x + w - 34, y, 34, 36),
                "",
                "file-text",
                Icon,
                Act::Key(4000 + i),
            )
            .name = t("importCommand").into();
            y += (rows.len() as i32 * 19 + 15).max(46);
            if let Some(name) = review.same {
                self.hint(
                    (x + 38, y, w - 40, 25),
                    t("importSame").replace("{name}", &name),
                );
                y += 30;
            }
            if a.field(4000 + i) == "1" {
                let top = y;
                for line in paint::lines(&row.command, w - 40) {
                    self.hint((x + 38, y, w - 40, 22), line);
                    y += 22;
                }
                self.shapes.push(crate::view::Shape::CopyArea(
                    (x + 38, top, w - 40, y - top),
                    row.command.clone(),
                ));
                y += 6;
            }
        }
        self.hint((x, y, w, 40), t("importNotice"));
        y + 45
    }
}
