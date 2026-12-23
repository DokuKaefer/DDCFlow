use super::*;
use view::Dialog::*;
fn bit(value: bool) -> String {
    u8::from(value).to_string()
}
impl App {
    pub fn templates(&self) -> Vec<(u8, String)> {
        let live: Vec<_> = self
            .order()
            .into_iter()
            .filter(|&j| !self.panels[j].blocked)
            .collect();
        let Some(&first) = live.first() else {
            return vec![];
        };
        let common: Vec<_> = live.iter().map(|&i| self.ports(i)).collect();
        common[0]
            .iter()
            .filter(|n| common.iter().all(|list| list.contains(n)))
            .map(|&n| {
                let label = self
                    .t(if live.len() == 1 {
                        "profileOne"
                    } else {
                        "profileAll"
                    })
                    .replace("{monitor}", &self.name(first))
                    .replace("{input}", &self.standard(n));
                (n, label)
            })
            .collect()
    }
    pub fn offline_assignments(&self, i: usize) -> Vec<(String, u8)> {
        let Some(profile) = self.cfg.profiles.get(i) else {
            return Vec::new();
        };
        profile
            .inputs
            .iter()
            .filter_map(|(id, port)| {
                let n = (*port)?;
                (!self.panels.iter().any(|m| &m.id == id && !m.blocked)).then(|| (id.clone(), n))
            })
            .collect()
    }
    pub fn edit(&mut self, d: Dialog) {
        self.dialog = Some(d);
        self.delete_pending = false;
        self.fields.clear();
        self.scroll = 0;
        match d {
            Dialog::Profile(i) => {
                let p = self.cfg.profiles.get(i).cloned();
                if let Some(p) = &p {
                    self.put(0, self.profile_name(p));
                    self.put(100, &p.shortcut);
                    self.put(101, bit(p.favorite));
                }
                for j in 0..self.panels.len() {
                    let m = &self.panels[j];
                    let n = if let Some(p) = &p {
                        p.inputs.get(&m.id).copied().flatten()
                    } else {
                        m.input
                            .filter(|_| !m.blocked)
                            .and_then(|n| n.try_into().ok())
                    };
                    self.put(j + 1, n.unwrap_or(0));
                }
            }
            Dialog::Group(i) => {
                if let Some(g) = self.cfg.groups.get(i).cloned() {
                    self.put(0, g.name);
                    for j in 0..self.panels.len() {
                        self.put(j + 1, bit(g.members.contains(&self.panels[j].id)));
                    }
                }
            }
            Dialog::Schedule(i) => {
                let p = self
                    .cfg
                    .plans
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| workspace::Schedule {
                        time: "18:00".into(),
                        days: 127,
                        enabled: true,
                        ask: true,
                        ..Default::default()
                    });
                self.put(0, p.name);
                self.put(1, p.time);
                self.put(2, p.date);
                self.put(3, p.profile);
                self.put(4, p.target);
                for (k, v) in p.levels.iter().enumerate() {
                    if let Some(n) = v {
                        self.put(5 + k, n)
                    }
                }
                self.put(8, bit(p.ask));
                self.put(9, bit(p.enabled));
                self.put(10, p.sun);
                self.put(11, p.offset);
                self.put(12, p.fade);
                for n in 0..7 {
                    self.put(20 + n, bit(p.days & (1 << n) != 0));
                }
            }
            Dialog::Rule(i) => {
                let r = self
                    .cfg
                    .rules
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| workspace::Rule {
                        enabled: true,
                        ..Default::default()
                    });
                self.put(0, r.program);
                self.put(1, r.enter);
                self.put(2, r.leave);
                self.put(3, bit(r.maximized));
                self.put(4, bit(r.enabled));
            }
            Session => {
                self.put(1, self.cfg.login.clone());
                self.put(2, self.cfg.shutdown.clone());
            }
            Location => {
                if let Some((lat, lon)) = self.cfg.location {
                    self.put(0, lat);
                    self.put(1, lon);
                }
            }
            Vacation => {
                self.put(0, self.cfg.vacation[0].clone());
                self.put(1, self.cfg.vacation[1].clone());
            }
            Sync => {
                self.put(3, self.cfg.sync_seconds);
                self.put(0, self.current().id.clone());
                if let Some(group) = self.cfg.groups.first() {
                    self.put(1, group.id.clone());
                }
                if let Some((source, group)) = self.cfg.sync.clone() {
                    self.put(0, source);
                    self.put(1, group);
                    self.put(2, 1);
                }
            }
            _ => {}
        }
    }
    pub fn save_form(&mut self, cfg: &mut Config, d: Dialog) -> Check<()> {
        let f = |i| self.field(i).trim().to_owned();
        match d {
            Templates => {
                if !cfg.profiles.is_empty() {
                    return Err("duplicate");
                }
                for (n, name) in self.templates() {
                    let inputs = self
                        .panels
                        .iter()
                        .filter(|m| !m.blocked)
                        .map(|m| (m.id.clone(), Some(n)))
                        .collect();
                    cfg.profiles.push(workspace::Profile {
                        id: unique(),
                        name,
                        inputs,
                        ..Default::default()
                    });
                }
                if cfg.profiles.is_empty() {
                    return Err("noSource");
                }
            }
            Dialog::Profile(i) => {
                let mut p = cfg
                    .profiles
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| workspace::Profile {
                        id: unique(),
                        ..Default::default()
                    });
                p.name = f(0);
                p.shortcut = f(100);
                p.favorite = f(101) == "1";
                if !workspace::clean(&p.name, 64) {
                    return Err("needName");
                }
                if cfg.profiles.iter().enumerate().any(|(j, q)| {
                    i != j && self.profile_name(q).to_lowercase() == p.name.to_lowercase()
                }) {
                    return Err("duplicate");
                }
                for (j, m) in self.panels.iter().enumerate() {
                    if m.blocked {
                        continue;
                    }
                    let v = f(j + 1).parse::<u8>().ok().filter(|n| *n != 0);
                    p.inputs.insert(m.id.clone(), v);
                }
                for (j, (id, _)) in self.offline_assignments(i).iter().enumerate() {
                    if self.field(1000 + j) == "1" {
                        p.inputs.remove(id);
                    }
                }
                if i == cfg.profiles.len() {
                    cfg.profiles.push(p)
                } else {
                    cfg.profiles[i] = p
                }
            }
            Dialog::Group(i) => {
                let mut g = cfg
                    .groups
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| workspace::Group {
                        id: unique(),
                        ..Default::default()
                    });
                g.name = f(0);
                if cfg
                    .groups
                    .iter()
                    .enumerate()
                    .any(|(j, q)| j != i && q.name.to_lowercase() == g.name.to_lowercase())
                {
                    return Err("groupDuplicate");
                }
                g.members
                    .retain(|id| !self.panels.iter().any(|m| &m.id == id));
                for (j, m) in self.panels.iter().enumerate() {
                    if f(j + 1) == "1" {
                        g.members.push(m.id.clone())
                    }
                }
                if i == cfg.groups.len() {
                    cfg.groups.push(g)
                } else {
                    cfg.groups[i] = g
                }
            }
            Dialog::Schedule(i) => {
                let mut p = workspace::Schedule {
                    name: f(0),
                    time: f(1),
                    date: f(2),
                    profile: f(3),
                    target: f(4),
                    ask: f(8) == "1",
                    enabled: f(9) == "1",
                    sun: f(10).parse().unwrap_or_default(),
                    offset: f(11).parse().map_err(|_| "planInvalid")?,
                    fade: f(12).parse().map_err(|_| "planInvalid")?,
                    ..Default::default()
                };
                if p.enabled && !self.schedule_ready(&p) {
                    return Err("missingTarget");
                }
                if p.sun != 0 && cfg.location.is_none() {
                    return Err("needLocation");
                }
                for n in 0..7 {
                    if f(20 + n) == "1" {
                        p.days |= 1 << n;
                    }
                }
                if p.profile.is_empty() {
                    for (n, slot) in p.levels.iter_mut().enumerate() {
                        if !f(5 + n).is_empty() {
                            *slot = Some(f(5 + n).parse().map_err(|_| "planInvalid")?)
                        }
                    }
                }
                if cfg.plans.iter().enumerate().any(|(j, q)| {
                    i != j
                        && p.enabled
                        && q.enabled
                        && p.time == q.time
                        && p.sun == q.sun
                        && p.offset == q.offset
                        && p.date == q.date
                        && (!p.date.is_empty() || p.days & q.days != 0)
                        && ((!p.profile.is_empty() && !q.profile.is_empty())
                            || (p.target == q.target
                                && p.levels
                                    .iter()
                                    .zip(q.levels)
                                    .any(|(l, r)| l.is_some() && r.is_some())))
                }) {
                    return Err("scheduleOverlap");
                }
                if i == cfg.plans.len() {
                    cfg.plans.push(p)
                } else {
                    cfg.plans[i] = p
                }
            }
            Dialog::Rule(i) => {
                let r = workspace::Rule {
                    program: f(0).to_lowercase(),
                    enter: f(1),
                    leave: f(2),
                    maximized: f(3) == "1",
                    enabled: f(4) == "1",
                };
                if cfg
                    .rules
                    .iter()
                    .enumerate()
                    .any(|(j, q)| i != j && q.program == r.program && q.maximized == r.maximized)
                {
                    return Err("ruleDuplicate");
                }
                if i == cfg.rules.len() {
                    cfg.rules.push(r)
                } else {
                    cfg.rules[i] = r
                }
            }
            Location => {
                let num = |n| {
                    f(n).replace(',', ".")
                        .parse::<f64>()
                        .map_err(|_| "locationRange")
                };
                cfg.location = if f(0).is_empty() && f(1).is_empty() {
                    None
                } else {
                    Some((num(0)?, num(1)?))
                };
            }
            Vacation => {
                if !(f(0).is_empty() && f(1).is_empty()
                    || workspace::valid_date(&f(0)) && workspace::valid_date(&f(1)) && f(0) <= f(1))
                {
                    return Err("planInvalid");
                }
                cfg.vacation = [f(0), f(1)];
            }
            Session => {
                cfg.login = f(1);
                cfg.shutdown = f(2);
            }
            Sync => {
                if f(2) == "1"
                    && (!self
                        .panels
                        .iter()
                        .any(|m| m.id == f(0) && m.brightness.is_some())
                        || !cfg
                            .groups
                            .iter()
                            .any(|g| g.id == f(1) && g.members.iter().any(|m| m != &f(0))))
                {
                    return Err("syncRequired");
                }
                cfg.sync_seconds = f(3).parse().map_err(|_| "syncRequired")?;
                cfg.sync = (f(2) == "1").then(|| (f(0), f(1)));
            }
            Import => self.import_profiles(cfg)?,
            Restore => {
                let mut new = self.remapped()?;
                self.store.backup(cfg)?;
                new.history.clone_from(&cfg.history);
                *cfg = new;
            }
            Api => {}
        }
        Ok(())
    }
    pub fn choose(&mut self, k: &str) -> Check<()> {
        let mut list = Vec::<(String, String)>::new();
        let mut field = match k {
            "syncSource" => 0,
            "syncGroup" | "enterRule" | "loginRule" => 1,
            "exitRule" | "shutdownRule" => 2,
            "planProfile" | "syncInterval" => 3,
            "wheelTarget" => 4,
            "trigger" => 10,
            _ => 0,
        };
        match k {
            "language" => {
                list = self.languages.choices();
            }
            "osdPosition" | "wheelAction" => {
                for (i, label) in (if k == "wheelAction" {
                    &LEVELS[..]
                } else {
                    &POSITION[..]
                })
                .iter()
                .enumerate()
                {
                    list.push((self.t(label).into(), i.to_string()))
                }
            }
            "syncInterval" => {
                for n in [5, 10, 15, 30, 60, 120, 300] {
                    list.push((
                        self.t("syncEvery").replace("{seconds}", &n.to_string()),
                        n.to_string(),
                    ));
                }
            }
            "trigger" => {
                for (name, value) in [("clockTime", "0"), ("sunrise", "-1"), ("sunset", "1")] {
                    list.push((self.t(name).into(), value.into()))
                }
            }
            "wheelTarget" | "syncSource" | "syncGroup" => {
                if k == "wheelTarget" {
                    list.push((self.t("allScreens").into(), String::new()))
                }
                if k != "syncGroup" {
                    for j in self.order() {
                        list.push((self.name(j), self.panels[j].id.clone()));
                    }
                }
                if k != "syncSource" {
                    for g in self.cfg.groups.iter().chain(&self.staged_groups) {
                        list.push((g.name.clone(), g.id.clone()));
                    }
                }
            }
            _ => {
                if self.dialog == Some(Api) {
                    field = 3;
                }
                list.push((self.t("noAction").into(), String::new()));
                for p in &self.cfg.profiles {
                    list.push((self.profile_name(p), p.id.clone()));
                }
            }
        }
        if list.is_empty() {
            return Err("groupFirst");
        }
        let Some(i) = menu(
            self.hwnd,
            &list
                .iter()
                .map(|(name, _)| name.clone())
                .collect::<Vec<_>>(),
        ) else {
            return Ok(());
        };
        let v = list[i].1.clone();
        if self.tester.is_some() && k == "language" {
            self.cfg.lang = v;
            return Ok(());
        }
        if self.dialog.is_some() {
            self.put(field, v);
            return Ok(());
        }
        let mut cfg = self.cfg.clone();
        match k {
            "language" => cfg.lang = v,
            "osdPosition" => cfg.position = i as u8,
            "wheelAction" => cfg.field = i,
            "wheelTarget" => cfg.target = v,
            _ => return Err("invalidChange"),
        }
        self.persist(cfg)
    }
    pub fn pick_input(&mut self, index: Option<usize>) {
        let j = index.unwrap_or(self.selected);
        let mut values = self.ports(j);
        let mut list = values
            .iter()
            .map(|n| self.describe(j, *n, index.is_none()))
            .collect::<Vec<_>>();
        if index.is_some() {
            values.insert(0, 0);
            list.insert(0, self.t("keep").into());
        }
        if let Some(i) = menu(self.hwnd, &list) {
            if index.is_some() {
                self.put(j + 1, values[i]);
            } else {
                self.pending = Some(values[i]);
            }
        }
    }
    pub fn reset_source(&mut self, i: usize) {
        let start = i * SOURCE_FIELDS;
        self.fields.retain(|k, _| *k / SOURCE_FIELDS != i);
        self.put(start, self.name(i));
        for n in self.ports(i) {
            let text = self
                .cfg
                .devices
                .get(&self.panels[i].id)
                .and_then(|d| d.labels.get(&n))
                .cloned()
                .unwrap_or_default();
            self.put(start + 1 + n as usize, text);
        }
    }
    pub fn draft_ports(&self, i: usize) -> Vec<u8> {
        let start = i * SOURCE_FIELDS + 1;
        self.fields
            .range((start + 1)..=(start + 255))
            .map(|(k, _)| (k - start) as u8)
            .collect()
    }
    pub fn source_dirty(&self, i: usize) -> bool {
        let start = i * SOURCE_FIELDS;
        let display = &self.panels[i];
        let saved = self.cfg.devices.get(&display.id);
        self.field(start) != self.name(i)
            || self.draft_ports(i) != self.ports(i)
            || self.draft_ports(i).into_iter().any(|n| {
                let label = saved
                    .and_then(|d| d.labels.get(&n))
                    .map(String::as_str)
                    .unwrap_or("");
                self.field(start + 1 + n as usize) != label
            })
    }
    pub fn source_changed(&mut self) {
        self.nav_dirty = (0..self.panels.len()).any(|i| {
            self.source_dirty(i) || !self.field(i * SOURCE_FIELDS + SOURCE_CODE).is_empty()
        });
    }
    pub fn removable(&self, i: usize, n: u8) -> bool {
        let d = &self.panels[i];
        !d.ports.contains(&n)
            && d.input != Some(n as u32)
            && (!self.ports(i).contains(&n)
                || self
                    .cfg
                    .devices
                    .get(&d.id)
                    .is_some_and(|p| p.extra.contains(&n)))
    }
    pub fn source_action(&mut self, i: usize, act: Act) -> Check<()> {
        if self.page != Page::Inputs
            || self.dialog.is_some()
            || self.panels.get(i).is_none_or(|d| d.blocked)
        {
            return Err("monitorMissing");
        }
        let start = i * SOURCE_FIELDS;
        let id = self.panels[i].id.clone();
        let key = |n: u8| start + 1 + n as usize;
        match act {
            Act::SourceMore(_) | Act::SourceSerial(_) => {
                let field = start
                    + if matches!(act, Act::SourceMore(_)) {
                        SOURCE_OPEN
                    } else {
                        SOURCE_SHOWN
                    };
                self.put(field, usize::from(self.field(field) != "1"));
            }
            Act::SourceCancel(_) => self.reset_source(i),
            Act::AddPort(_) => {
                let n = commands::code(self.field(start + SOURCE_CODE))
                    .filter(|&n| n > 0 && !self.fields.contains_key(&key(n)))
                    .ok_or("invalidCode")?;
                self.put(key(n), "");
                self.put(start + SOURCE_CODE, "");
            }
            Act::RemovePort(_, n) => {
                if !self.removable(i, n) {
                    return Err("invalidChange");
                }
                if self
                    .cfg
                    .profiles
                    .iter()
                    .any(|p| p.inputs.get(&id) == Some(&Some(n)))
                {
                    return Err("inUse");
                }
                self.fields.remove(&key(n));
            }
            Act::CommitInputs(_) => {
                if !self.field(start + SOURCE_CODE).trim().is_empty() {
                    return Err("invalidCode");
                }
                let mut cfg = self.cfg.clone();
                let name = self.field(start).trim();
                if name.is_empty() {
                    return Err("required");
                }
                let folded = name.to_lowercase();
                if self
                    .order()
                    .into_iter()
                    .any(|j| j != i && self.name(j).to_lowercase() == folded)
                    || cfg
                        .devices
                        .iter()
                        .any(|(k, d)| *k != id && d.name.to_lowercase() == folded)
                {
                    return Err("duplicateMonitor");
                }
                let d = cfg.devices.entry(id.clone()).or_default();
                if name != self.name(i) {
                    d.name = name.into();
                }
                let ports = self.draft_ports(i);
                for n in self.ports(i) {
                    if !ports.contains(&n) {
                        if !self.removable(i, n)
                            || cfg
                                .profiles
                                .iter()
                                .any(|p| p.inputs.get(&id) == Some(&Some(n)))
                        {
                            return Err("inUse");
                        }
                        d.ports.retain(|k| *k != n);
                        d.extra.retain(|k| *k != n);
                        d.labels.remove(&n);
                    }
                }
                for n in ports {
                    if !d.ports.contains(&n) {
                        d.ports.push(n);
                        if !self.panels[i].ports.contains(&n) && !d.extra.contains(&n) {
                            d.extra.push(n);
                        }
                    }
                    let text = self.field(key(n)).trim();
                    if text.is_empty() {
                        d.labels.remove(&n);
                    } else {
                        d.labels.insert(n, text.into());
                    }
                }
                self.persist(cfg)?;
                if self.selected == i && self.pending.is_some_and(|n| !self.ports(i).contains(&n)) {
                    self.pending = self.current().input.and_then(|v| u8::try_from(v).ok());
                }
                self.reset_source(i);
                self.put(start + SOURCE_SAVED, "1");
            }
            _ => return Err("invalidChange"),
        }
        self.source_changed();
        Ok(())
    }
    pub fn import_file(&mut self, xml: bool) -> Check<()> {
        let Some(path) = store::pick(self.hwnd, xml) else {
            return Ok(());
        };
        let data = store::limited(&path, if xml { 1 } else { 8 })?;
        if xml {
            self.preview_xml(&data)
        } else {
            self.preview_backup(&data)
        }
    }
}
