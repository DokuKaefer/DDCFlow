//! Import choices are transient. Only validated profiles or remapped settings are saved.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use view::Style::*;

#[derive(Default)]
pub struct Preview {
    sources: Vec<String>,
    rows: Vec<Row>,
}
struct Row {
    changes: Vec<(usize, u8)>,
    command: String,
}
const MAPPING: usize = 1000;
const SELECT: usize = 2000;
const LABEL: usize = 3000;
impl App {
    pub fn preview_xml(&mut self, bytes: &[u8]) -> Check<()> {
        let items = commands::entries(bytes)?;
        let mut preview = Preview::default();
        let mut names = vec![];
        for (i, (name, words)) in items.into_iter().enumerate() {
            let mut row = Row {
                changes: vec![],
                command: words.join(" "),
            };
            for chunk in words.chunks(3) {
                let source = if chunk.len() == 2 { "" } else { &chunk[0] };
                let code =
                    commands::port(chunk.last().ok_or("importInvalid")?).ok_or("importInvalid")?;
                let index = preview
                    .sources
                    .iter()
                    .position(|k| k.eq_ignore_ascii_case(source))
                    .unwrap_or_else(|| {
                        preview.sources.push(source.to_string());
                        preview.sources.len() - 1
                    });
                if index >= 128 {
                    return Err("importTooLarge");
                }
                row.changes.push((index, code));
            }
            preview.rows.push(row);
            names.push(if name.is_empty() {
                self.t("importDefaultName")
                    .replace("{number}", &(i + 1).to_string())
            } else {
                name
            });
        }
        self.edit(Dialog::Import);
        let targets = self.targets();
        for (i, source) in preview.sources.iter().enumerate() {
            let mut matches = targets.iter().filter(|t| {
                if source.is_empty() {
                    targets.len() == 1
                } else {
                    t.names
                        .iter()
                        .take(2)
                        .any(|s| s.eq_ignore_ascii_case(source))
                }
            });
            if let Some(t) = matches.next()
                && matches.next().is_none()
            {
                self.put(MAPPING + i, &t.key);
            }
        }
        self.preview = preview;
        let mut cfg = self.cfg.clone();
        for (i, name) in names.into_iter().enumerate() {
            self.put(LABEL + i, name);
            if let Ok(p) = self.row_profile(i, &cfg) {
                cfg.profiles.push(p);
                self.put(SELECT + i, 1);
            }
        }
        Ok(())
    }
    fn row_profile(&self, i: usize, cfg: &Config) -> Check<workspace::Profile> {
        let name = self.field(LABEL + i).trim();
        if name.is_empty() || name.chars().count() > 48 || name.chars().any(char::is_control) {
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
                .position(|m| m.id == id)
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
    pub fn import_profiles(&self, cfg: &mut Config) -> Check<()> {
        let mut count = 0;
        for i in 0..self.preview.rows.len() {
            if self.field(SELECT + i) == "1" {
                let mut p = self.row_profile(i, cfg)?;
                p.id = unique();
                cfg.profiles.push(p);
                count += 1;
            }
        }
        if count == 0 {
            return Err("noMapping");
        }
        cfg.check()
    }
    pub fn preview_backup(&mut self, data: &[u8]) -> Check<()> {
        let c = Config::for_review(data)?;
        let sources: BTreeSet<_> = c
            .devices
            .keys()
            .chain(c.profiles.iter().flat_map(|p| p.inputs.keys()))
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
        list.extend(
            self.panels
                .iter()
                .enumerate()
                .map(|(i, m)| format!("{} · {} · {}", m.number, self.name(i), m.model)),
        );
        if let Some(j) = menu(self.hwnd, &list) {
            self.put(
                MAPPING + index,
                if j == 0 {
                    String::new()
                } else {
                    self.panels[j - 1].id.clone()
                },
            );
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
        self.sub((x, y, w, 28), t("importMonitors"));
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
            self.text((x, y, w / 2 - 12, 36), source);
            self.button((x + w / 2, y, w / 2, 36), dest, "", Drop, Act::Mapping(i));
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
        let selected = (0..a.preview.rows.len())
            .filter(|i| a.field(SELECT + i) == "1")
            .count();
        self.sub((x, y, w / 2, 34), t("importPreview"));
        self.hint(
            (x + w / 2, y, w / 2, 34),
            t("importCount")
                .replace("{selected}", &selected.to_string())
                .replace("{total}", &a.preview.rows.len().to_string()),
        );
        y += 40;
        let mut cfg = a.cfg.clone();
        for (i, row) in a.preview.rows.iter().enumerate() {
            let checked = a.field(SELECT + i) == "1";
            self.button(
                (x, y, 32, 36),
                "",
                "",
                CheckBox(checked),
                Act::Key(SELECT + i),
            )
            .name = t("importItem").replace("{number}", &(i + 1).to_string());
            let lw = (w / 3).min(230);
            self.entry(
                (x + 38, y, lw, 36),
                a,
                LABEL + i,
                &t("importName").replace("{number}", &(i + 1).to_string()),
            );
            let (label, ink) = match a.row_profile(i, &cfg) {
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
                    if checked {
                        cfg.profiles.push(p);
                    }
                    (labels, self.colors.key)
                }
                Err(k) => (t(k).to_string(), self.colors.warn),
            };
            self.words((x + lw + 50, y, w - lw - 90, 44), label, 12, 500, ink);
            self.button(
                (x + w - 34, y, 34, 36),
                "",
                "file-text",
                Icon,
                Act::Key(4000 + i),
            )
            .name = t("importCommand").into();
            y += 50;
            if a.field(4000 + i) == "1" {
                self.hint((x + 38, y, w - 40, 46), &row.command);
                y += 50;
            }
        }
        self.hint((x, y, w, 40), t("importNotice"));
        y + 45
    }
}
