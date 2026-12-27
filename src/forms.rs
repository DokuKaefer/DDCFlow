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
        self.calendar = None;
        self.program_list = None;
        self.delete_pending = false;
        self.delete_from_list = false;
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
                    let n = p
                        .as_ref()
                        .and_then(|p| p.inputs.get(&m.id).copied().flatten());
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
            Dialog::Schedule(i) => self.begin_plan(i),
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
            Vacation => self.begin_vacation(),
            Sync => {
                self.put(3, self.cfg.sync_seconds);
                if let Some((source, group)) = self
                    .cfg
                    .sync
                    .clone()
                    .or_else(|| self.cfg.saved_sync.clone())
                {
                    self.put(0, source);
                    self.put(1, group);
                    self.put(2, bit(self.cfg.sync.is_some()));
                } else if let Some(source) = self
                    .panels
                    .iter()
                    .find(|m| m.id == self.current().id && !m.blocked && m.brightness.is_some())
                {
                    self.put(0, source.id.clone());
                }
            }
            _ => {}
        }
    }
    // Build the same draft for the inline check and for Save. Offline inputs
    // remain valid until the user explicitly removes them.
    pub fn profile_draft(&self, i: usize) -> Check<workspace::Profile> {
        let mut p = self.cfg.profiles.get(i).cloned().unwrap_or_default();
        p.name = self.field(0).trim().to_owned();
        p.shortcut = self.field(100).trim().to_owned();
        p.favorite = self.field(101) == "1";
        if p.name.chars().count() > workspace::NAME_LIMIT {
            return Err("nameTooLong");
        }
        if !workspace::clean(&p.name, workspace::NAME_LIMIT) {
            return Err("needName");
        }
        let name = p.name.to_lowercase();
        if self
            .cfg
            .profiles
            .iter()
            .enumerate()
            .any(|(j, q)| i != j && self.profile_name(q).to_lowercase() == name)
        {
            return Err("profileNameTaken");
        }
        for (j, m) in self.panels.iter().enumerate() {
            if !m.blocked {
                let v = self
                    .field(j + 1)
                    .trim()
                    .parse::<u8>()
                    .ok()
                    .filter(|n| *n != 0);
                p.inputs.insert(m.id.clone(), v);
            }
        }
        for (j, (id, _)) in self.offline_assignments(i).iter().enumerate() {
            if self.field(1000 + j) == "1" {
                p.inputs.remove(id);
            }
        }
        if !p.inputs.values().any(Option::is_some) {
            return Err("profileInputNeeded");
        }
        if !p.shortcut.is_empty() {
            let key = workspace::parse_shortcut(&p.shortcut).ok_or("profileWarn")?;
            if self
                .cfg
                .profiles
                .iter()
                .enumerate()
                .any(|(j, q)| i != j && workspace::parse_shortcut(&q.shortcut) == Some(key))
            {
                return Err("profileWarn");
            }
        }
        Ok(p)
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
                let mut p = self.profile_draft(i)?;
                if i == cfg.profiles.len() {
                    p.id = unique();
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
                let (plan, loc, _) = self.preview_plan(i)?;
                if !workspace::clean(&plan.name, workspace::NAME_LIMIT) {
                    return Err("needName");
                }
                if plan.sun != 0 {
                    cfg.location = loc;
                }
                if i == cfg.plans.len() {
                    cfg.plans.push(plan)
                } else {
                    cfg.plans[i] = plan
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
            Vacation => cfg.vacation = self.vacation_dates()?,
            Session => {
                cfg.login = f(1);
                cfg.shutdown = f(2);
            }
            Sync => {
                if f(2) == "1"
                    && (!self
                        .panels
                        .iter()
                        .any(|m| m.id == f(0) && !m.blocked && m.brightness.is_some())
                        || !cfg
                            .groups
                            .iter()
                            .any(|g| g.id == f(1) && g.members.iter().any(|m| m != &f(0))))
                {
                    return Err("syncRequired");
                }
                cfg.sync_seconds = f(3).parse().map_err(|_| "syncRequired")?;
                cfg.sync = (f(2) == "1").then(|| (f(0), f(1)));
                cfg.saved_sync = (cfg.sync.is_none() && !f(0).is_empty() && !f(1).is_empty())
                    .then(|| (f(0), f(1)));
            }
            Import => self.import_profiles(cfg)?,
            Restore => {
                let mut new = self.remapped()?;
                self.store.backup(cfg)?;
                new.history.clone_from(&cfg.history);
                new.events.clone_from(&cfg.events);
                new.changes.clone_from(&cfg.changes);
                *cfg = new;
            }
            Power | HistoryRestore | UpdateConsent { .. } => return Err("invalidChange"),
            Api => {}
        }
        Ok(())
    }
    pub fn choose(&mut self, k: &str) -> Check<()> {
        if k == "wheelTarget" && matches!(self.dialog, Some(Dialog::Schedule(_))) {
            if let Some(id) = self.pick_target(self.field(4), false) {
                self.put(4, id);
            }
            return Ok(());
        }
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
                } else {
                    list.push((self.t("ruleOff").into(), String::new()));
                }
                if k != "syncGroup" {
                    for j in self.order() {
                        let m = &self.panels[j];
                        let name = if k == "syncSource" {
                            let Some(n) = m.brightness.filter(|_| !m.blocked) else {
                                continue;
                            };
                            format!("{} · {n} %", self.name(j))
                        } else {
                            self.name(j)
                        };
                        list.push((name, m.id.clone()));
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
                if k != "planProfile" {
                    list.push((self.t("noAction").into(), String::new()));
                }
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
            if k == "trigger" {
                self.put(planner::PICKER, "");
            }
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
        self.preference(cfg, !matches!(k, "language" | "osdPosition"))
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
                    d.automatic = false;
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
