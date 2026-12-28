use super::*;
use commands::Update;
use engine::{Diagnostics, Job, Reply, Worker};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use workspace::Profile;

// Each input card has its own field range. Only the draft fields are edited
// until the user saves that card.
pub const SOURCE_FIELDS: usize = 512;
pub const SOURCE_CODE: usize = 300;
pub const SOURCE_OPEN: usize = 301;
pub const SOURCE_SHOWN: usize = 302;
pub const SOURCE_SAVED: usize = 303;

pub const POSITION: [&str; 9] = [
    "topLeft",
    "top",
    "topRight",
    "left",
    "middle",
    "right",
    "bottomLeft",
    "bottom",
    "bottomRight",
];
pub fn unique() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{time}-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}
pub fn today() -> (String, u16) {
    let (date, seconds) = timestamp();
    (date, (seconds / 60) as u16)
}
pub fn timestamp() -> (String, u32) {
    let mut d = SYSTEMTIME::default();
    unsafe {
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut d);
    }
    (
        format!("{:04}-{:02}-{:02}", d.wYear, d.wMonth, d.wDay),
        u32::from(d.wHour) * 3600 + u32::from(d.wMinute) * 60 + u32::from(d.wSecond),
    )
}
pub struct App {
    pub power_question: Option<power::Request>,
    pub power_generation: u64,
    pub power_jump: Option<usize>,
    pub power_pending: Option<String>,
    pub hwnd: HWND,
    pub cfg: Config,
    pub store: store::Store,
    pub updates: update_ui::Updates,
    pub page: Page,
    pub tab: usize,
    pub dialog: Option<Dialog>,
    pub delete_pending: bool,
    pub delete_from_list: bool,
    pub sync_started: bool,
    pub sync_error: Option<&'static str>,
    pub panels: Vec<ddc::Display>,
    pub selected: usize,
    pub pending: Option<u8>,
    pub real: bool,
    pub unlocked: bool,
    pub manual: bool,
    pub read_only_start: bool,
    pub probe_layout: bool,
    pub layout_dirty: bool,
    pub refreshing: bool,
    pub single: bool,
    pub identifying: bool,
    pub autostart: bool,
    pub fields: BTreeMap<usize, String>,
    pub program_list: Option<program_list::Picker>,
    pub calendar: Option<datepick::Cursor>,
    pub info: Diagnostics,
    pub report_open: bool,
    accept_readings: bool,
    reports: BTreeMap<String, Diagnostics>,
    pub languages: lang::Languages,
    pub news_layout: RefCell<BTreeMap<&'static str, pages::NoteLines>>,
    pub problems: Vec<(String, ddc::DdcFailure, bool)>,
    pub more: bool,
    pub reveal: bool,
    pub progress: Option<engine::ReadStage>,
    pub finding_ports: bool,
    pub scroll: i32,
    pub motion: scroll::Motion,
    pub error: bool,
    pub notice: String,
    pub limit_field: Option<usize>,
    pub busy: bool,
    pub sync_fields: Option<BTreeMap<usize, String>>,
    pub staged_groups: Vec<workspace::Group>,
    pub preview: import::Preview,
    pub pending_config: Option<Config>,
    pub worker: Worker,
    pub jobs: usize,
    pub job_runs: std::collections::VecDeque<timeline::Receipt>,
    pub timeline: timeline::History,
    pub osd: std::collections::VecDeque<(usize, Vec<String>)>,
    pub notice_at: Instant,
    pub key_ids: Vec<i32>,
    pub tester: Option<tester::Tester>,
    pub api: pipe::Server,
    pub active_rules: BTreeMap<usize, bool>,
    pub tick: u32,
    pub last_minute: Option<(String, u16)>,
    pub timer_seen: Instant,
    pub locked_save: bool,
    pub refresh_access: bool,
    pub saving_notice: bool,
    pub run_login: bool,
    pub fading: Vec<Fade>,
    pub start_args: Vec<String>,
    pub monitor_mode: Option<(bool, Config)>,
    pub nav_dirty: bool,
    pub expanded: Option<usize>,
    pub wheel_offset: [i32; 3],
    pub wheel_source: [Option<(usize, Vec<String>)>; 3],
}
fn same_displays(previous: &[ddc::Display], current: &[ddc::Display]) -> bool {
    let key = |d: &ddc::Display| (d.x, d.y, d.width, d.height, d.blocked);
    previous.len() == current.len()
        && previous.iter().all(|d| {
            current
                .iter()
                .any(|other| other.id == d.id && other.number == d.number && key(other) == key(d))
        })
}
impl App {
    #[cfg(test)]
    pub fn new(hwnd: HWND, sandbox: bool) -> Self {
        Self::with_store(hwnd, store::Store::new(sandbox))
    }
    pub fn with_store(hwnd: HWND, store: store::Store) -> Self {
        let addr = hwnd as usize;
        let autostart = !store.sandbox && store::registered();
        let real = store.windows();
        let loaded = store.load(real);
        let locked = loaded.is_err();
        let cfg = loaded.unwrap_or_else(|_| {
            if real {
                Config::default()
            } else {
                Config::demo()
            }
        });
        let mut m = Self {
            power_question: None,
            power_generation: 0,
            power_jump: None,
            power_pending: None,
            hwnd,
            cfg,
            languages: lang::Languages::load(&store, false).unwrap_or_default(),
            updates: update_ui::Updates::load(&store),
            store,
            page: Page::Home,
            tab: 0,
            dialog: None,
            delete_pending: false,
            delete_from_list: false,
            sync_started: false,
            sync_error: None,
            panels: if real {
                Self::waiting()
            } else {
                engine::demo()
            },
            selected: 0,
            pending: (!real).then_some(15),
            real,
            unlocked: false,
            manual: false,
            read_only_start: false,
            probe_layout: false,
            layout_dirty: false,
            refreshing: false,
            single: false,
            identifying: false,
            autostart,
            fields: BTreeMap::new(),
            program_list: None,
            calendar: None,
            info: Diagnostics::default(),
            report_open: false,
            accept_readings: false,
            reports: BTreeMap::new(),
            news_layout: RefCell::default(),
            problems: vec![],
            more: false,
            reveal: false,
            progress: None,
            finding_ports: false,
            scroll: 0,
            motion: Default::default(),
            error: false,
            notice: String::new(),
            limit_field: None,
            busy: false,
            sync_fields: None,
            staged_groups: vec![],
            preview: Default::default(),
            pending_config: None,
            worker: Worker::start(move || unsafe {
                PostMessageW(addr as HWND, REPLY, 0, 0);
            }),
            jobs: 0,
            job_runs: Default::default(),
            timeline: Default::default(),
            osd: Default::default(),
            notice_at: Instant::now(),
            key_ids: vec![],
            tester: None,
            api: pipe::Server::default(),
            active_rules: BTreeMap::new(),
            tick: 0,
            last_minute: None,
            timer_seen: Instant::now(),
            locked_save: locked,
            refresh_access: false,
            saving_notice: false,
            run_login: false,
            fading: vec![],
            start_args: vec![],
            monitor_mode: None,
            nav_dirty: false,
            expanded: None,
            wheel_offset: [0; 3],
            wheel_source: Default::default(),
        };
        m.merge_ports();
        if locked {
            m.notify("storageFailed", true);
        }
        m
    }
    pub fn refresh_autostart(&mut self) -> bool {
        if self.store.sandbox
            || (self.page != Page::Settings && self.dialog != Some(Dialog::Session))
        {
            return false;
        }
        let enabled = store::registered();
        let changed = self.autostart != enabled;
        self.autostart = enabled;
        changed
    }
    pub fn waiting() -> Vec<ddc::Display> {
        vec![ddc::Display {
            blocked: true,
            width: 1,
            height: 1,
            ..Default::default()
        }]
    }
    pub fn offline(&self) -> bool {
        self.panels
            .get(self.selected)
            .is_none_or(|d| self.real && d.id.is_empty())
    }
    pub fn current(&self) -> &ddc::Display {
        &self.panels[self.selected]
    }
    pub fn dark(&self) -> bool {
        match self.cfg.theme.as_str() {
            "light" => false,
            "system" => store::system_dark(),
            _ => true,
        }
    }
    pub fn t(&self, k: &str) -> &str {
        self.languages.lookup(&self.cfg.lang, k)
    }
    pub fn name(&self, i: usize) -> String {
        let d = &self.panels[i];
        if let Some(p) = self.cfg.devices.get(&d.id)
            && !p.name.is_empty()
            && !p.automatic
        {
            return p.name.clone();
        }
        let key = if !self.real {
            ["middle", "top", "left", "right"].get(i).copied()
        } else {
            let mut row: Vec<_> = self
                .order()
                .into_iter()
                .filter(|&j| {
                    self.panels[j].y + self.panels[j].height
                        > self.panels.iter().map(|m| m.y).max().unwrap_or_default() + 80
                })
                .collect();
            row.sort_by_key(|&j| self.panels[j].x);
            if row.len() + 1 == self.panels.len() && !row.contains(&i) {
                Some("top")
            } else if (2..=3).contains(&row.len()) && row.contains(&i) {
                Some(if row.first() == Some(&i) {
                    "left"
                } else if row.last() == Some(&i) {
                    "right"
                } else {
                    "middle"
                })
            } else {
                None
            }
        };
        let mut label = key.map_or_else(
            || self.t("genericDevice").replace("{number}", &d.number),
            |k| self.t(k).to_string(),
        );
        let taken = |label: &str| {
            self.cfg.devices.iter().any(|(id, device)| {
                id != &d.id
                    && (!device.automatic || !self.panels.iter().any(|p| &p.id == id))
                    && device.name.eq_ignore_ascii_case(label)
            })
        };
        if taken(&label) {
            label.push_str(&format!(" · {}", d.number));
            while taken(&label) && label.chars().count() < workspace::NAME_LIMIT {
                label.push('·');
            }
        }
        label
    }
    pub fn order(&self) -> Vec<usize> {
        if self.offline() {
            return vec![];
        }
        let mut ids = (0..self.panels.len()).collect::<Vec<_>>();
        ids.sort_by_key(|&i| (self.panels[i].y, self.panels[i].x));
        ids
    }
    pub fn standard(&self, n: u8) -> String {
        let key = lang::port_key(n);
        if key.is_empty() {
            format!("0x{n:02X}")
        } else {
            self.t(key).into()
        }
    }
    pub fn port(&self, i: usize, n: u8) -> String {
        self.cfg
            .devices
            .get(&self.panels[i].id)
            .and_then(|d| d.labels.get(&n))
            .cloned()
            .unwrap_or_else(|| self.standard(n))
    }
    pub fn describe(&self, i: usize, n: u8, active: bool) -> String {
        let mut value = self.standard(n);
        let alias = self.port(i, n);
        if value != alias {
            value.push_str(" · ");
            value.push_str(&alias);
        }
        if active && self.panels[i].input == Some(u32::from(n)) {
            value.push_str(" · ");
            value.push_str(self.t(if self.panels[i].input_requested {
                "applying"
            } else {
                "activeInput"
            }));
        }
        value
    }
    pub fn active(&self, i: usize) -> String {
        self.panels[i]
            .input
            .and_then(|n| u8::try_from(n).ok())
            .map(|n| self.port(i, n))
            .unwrap_or_else(|| self.t("unknown").into())
    }
    pub fn ports(&self, i: usize) -> Vec<u8> {
        let d = &self.panels[i];
        let mut list = d.ports.clone();
        if let Some(p) = self.cfg.devices.get(&d.id) {
            list.extend(&p.ports);
        }
        if let Some(n) = d.input
            && let Ok(n) = u8::try_from(n)
        {
            list.push(n)
        }
        list.sort();
        list.retain(|n| *n > 0);
        list.dedup();
        list
    }
    pub fn profile_name(&self, p: &Profile) -> String {
        if p.name.is_empty() {
            self.t(&p.id).into()
        } else {
            p.name.clone()
        }
    }
    pub fn profile_label(&self, id: &str) -> String {
        self.cfg
            .profiles
            .iter()
            .find(|p| p.id == id)
            .map(|p| self.profile_name(p))
            .unwrap_or_else(|| self.t("noAction").into())
    }
    pub fn target_name(&self, id: &str) -> String {
        if id.is_empty() {
            return self.t("allScreens").into();
        }
        if let Some(i) = self.panels.iter().position(|m| m.id == id) {
            return self.name(i);
        }
        self.cfg
            .groups
            .iter()
            .chain(&self.staged_groups)
            .find(|g| g.id == id)
            .map(|g| g.name.clone())
            .or_else(|| {
                self.cfg
                    .devices
                    .get(id)
                    .filter(|m| !m.name.is_empty())
                    .map(|m| format!("{} · {}", m.name, self.t("offline")))
            })
            .unwrap_or(self.t("offline").into())
    }
    pub fn members(&self, id: &str) -> Vec<String> {
        if id.is_empty() {
            return self
                .panels
                .iter()
                .filter(|d| !d.blocked)
                .map(|d| d.id.clone())
                .collect();
        }
        if let Some(g) = self
            .cfg
            .groups
            .iter()
            .chain(&self.staged_groups)
            .find(|g| g.id == id)
        {
            return g.members.clone();
        }
        vec![id.to_string()]
    }
    pub fn merge_ports(&mut self) -> bool {
        if self.offline() {
            return false;
        }
        let mut changed = false;
        for i in 0..self.panels.len() {
            let ports = self.ports(i);
            let name = self.name(i);
            let device = self
                .cfg
                .devices
                .entry(self.panels[i].id.clone())
                .or_default();
            if self.real
                && (device.name.is_empty() || device.automatic)
                && workspace::clean(&name, workspace::NAME_LIMIT)
                && device.name != name
            {
                device.name = name;
                device.automatic = true;
                changed = true;
            }
            if device.ports != ports {
                device.ports = ports;
                changed = true;
            }
        }
        changed
    }
    pub fn feature(&self, n: u8) -> String {
        let key = match n {
            16 => "brightness",
            18 => "contrast",
            20 => "colorPreset",
            22 => "redGain",
            24 => "greenGain",
            26 => "blueGain",
            96 => "trayInput",
            98 => "volume",
            172 => "hFrequency",
            174 => "vFrequency",
            214 => "powerMode",
            223 => "vcpVersion",
            224.. => "vendorCode",
            _ => "",
        };
        let label = if key.is_empty() {
            self.t(&format!("vcp{n:02X}"))
        } else {
            self.t(key)
        };
        if label == "…" {
            self.t("vcpUnknown").into()
        } else {
            label.into()
        }
    }
    pub fn reading(&self, n: u8) -> String {
        if n == 96 {
            if self.info.id == self.current().id
                && let Some(Some((v, _))) = self.info.values.get(&96)
                && *v > 0
                && let Ok(port) = u8::try_from(*v)
            {
                return self.port(self.selected, port);
            }
            return if self.info.id == self.current().id && self.info.values.contains_key(&96) {
                "—".into()
            } else {
                self.active(self.selected)
            };
        }
        if self.info.id != self.current().id {
            return "—".into();
        }
        let Some(Some((v, max))) = self.info.values.get(&n).copied() else {
            return "—".into();
        };
        let separator = match self.cfg.lang.as_str() {
            "de" | "es" => ".",
            "fr" => " ",
            _ => ",",
        };
        let decimal = if ["de", "es", "fr"].contains(&self.cfg.lang.as_str()) {
            ","
        } else {
            "."
        };
        let high = if max == 0xffff { 0 } else { max };
        let raw = high.saturating_mul(65536).saturating_add(v);
        let feature = match n {
            182 => [
                "",
                "shadowMask",
                "apertureGrille",
                "activeMatrix",
                "techLcos",
                "techPlasma",
                "techOled",
                "techEl",
                "techMoving",
                "techStatic",
            ]
            .get((v & 255) as usize)
            .copied(),
            214 => ["", "powerOn", "powerStandby", "powerSuspend", "powerOff"]
                .get(v as usize)
                .copied(),
            _ => None,
        };
        if let Some(label) = feature.filter(|k| !k.is_empty()) {
            return self.t(label).into();
        }
        match n {
            172 | 174 | 192 if v > 65535 || max > 65535 || (max == 65535 && v == 65535) => {
                "—".into()
            }
            192 if high > 255 => "—".into(),
            192 => {
                let mut hours = raw.to_string();
                let mut at = hours.len();
                while at > 3 && (self.cfg.lang != "es" || raw >= 10000) {
                    at -= 3;
                    hours.insert_str(at, separator);
                }
                format!("{} {}", hours, self.t("unitHour"))
            }
            172 | 174 if raw == 0 => "—".into(),
            172 | 174 => {
                let (factor, unit) = if n == 174 {
                    (100.0, "Hz")
                } else {
                    (1000.0, "kHz")
                };
                let value = format!("{:.3}", raw as f64 / factor);
                format!(
                    "{} {unit}",
                    value
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .replace('.', decimal)
                )
            }
            201 | 223 if v == 0 || v >= 65535 => "—".into(),
            201 | 223 => format!("{}.{}", v >> 8, v & 255),
            204 if (1..=37).contains(&v) => {
                let lang = if v == 16
                    && self
                        .info
                        .values
                        .get(&223)
                        .copied()
                        .flatten()
                        .is_some_and(|p| p.0 == 0x0201)
                {
                    10
                } else {
                    v
                };
                self.t(&format!("menuLocale{lang}")).into()
            }
            _ if max == 0 => v.to_string(),
            _ => format!("{v} / {max}"),
        }
    }
    pub fn field(&self, i: usize) -> &str {
        self.fields.get(&i).map(String::as_str).unwrap_or("")
    }
    pub fn history_key(&self, i: usize) -> usize {
        if self.field(0).trim().is_empty() {
            1 + i
        } else {
            100 + i
        }
    }
    pub fn history_expanded(&self, i: usize) -> bool {
        match self.field(self.history_key(i)) {
            "1" => true,
            "0" => false,
            _ => i < 3 || !self.field(0).trim().is_empty(),
        }
    }
    pub fn put(&mut self, i: usize, value: impl ToString) {
        if self.page == Page::News && self.dialog.is_none() && i == 0 {
            self.fields.retain(|&key, _| key < 100);
        }
        if i == planner::FIND && matches!(self.dialog, Some(Dialog::Location | Dialog::Schedule(_)))
        {
            self.fields.remove(&36);
        }
        if i == program_list::SEARCH
            && let Some(p) = &mut self.program_list
        {
            p.reset_cursor();
        }
        self.fields.insert(i, value.to_string());
    }
    pub fn clear_reports(&mut self) {
        if self.progress.take().is_some() {
            self.stop_batch();
        }
        self.accept_readings = false;
        self.info = Diagnostics::default();
        self.report_open = false;
        self.reports.clear();
        self.more = false;
    }
    pub fn select_report(&mut self) {
        if self.info.id == self.current().id {
            return;
        }
        self.accept_readings = false;
        let previous = std::mem::take(&mut self.info);
        if !previous.id.is_empty() {
            self.reports.insert(previous.id.clone(), previous);
        }
        let id = self.current().id.clone();
        self.info = self.reports.remove(&id).unwrap_or_default();
        self.report_open = false;
        self.more = false;
        self.progress = None;
    }
    pub fn reset(&mut self) {
        self.updates.details = false;
        if self.limit_field.is_some() {
            self.notify("", false);
        }
        self.calendar = None;
        self.program_list = None;
        self.reveal = false;
        if self.progress.is_some() {
            self.info.stopped = true;
            self.stop_batch();
        }
        self.fields.clear();
        self.expanded = None;
        self.scroll = 0;
        self.nav_dirty = false;
        self.dialog = None;
        self.timeline.restore = None;
        self.power_question = None;
        self.power_jump = None;
        self.delete_pending = false;
        self.delete_from_list = false;
        self.staged_groups.clear();
        self.sync_fields = None;
        self.preview = Default::default();
        self.pending_config = None;
        if self.page == Page::Inputs && !self.offline() {
            for i in 0..self.panels.len() {
                self.reset_source(i);
            }
        } else if self.page == Page::Controls {
            self.put(
                0,
                if self.tab == 3 {
                    self.cfg.duration
                } else {
                    self.cfg.steps as u32
                },
            );
            self.put(1, self.cfg.toggle[0]);
            self.put(2, self.cfg.toggle[1]);
            self.put(3, self.cfg.step(1));
            self.put(4, self.cfg.step(2));
        }
    }
    pub fn notify(&mut self, k: &str, error: bool) {
        self.limit_field = None;
        self.saving_notice = k == "savingSettings";
        self.error = error;
        self.notice = if k.is_empty() {
            String::new()
        } else {
            self.t(k).into()
        };
        self.notice_at = Instant::now();
    }
    pub fn allow_manual(&mut self) {
        self.manual =
            self.real && !self.store.sandbox && !self.read_only_start && !self.locked_save;
    }
    pub fn mode_label(&self) -> &'static str {
        if !self.real {
            "simulation"
        } else if !self.can_write() {
            "readonly"
        } else if self.unlocked {
            "activeMode"
        } else {
            "manualMode"
        }
    }
    pub fn can_automate(&self) -> bool {
        self.can_write() && (!self.real || self.unlocked)
    }
    pub fn can_write(&self) -> bool {
        !self.store.guarded()
            && (!self.real
                || !self.read_only_start
                    && !self.locked_save
                    && (self.unlocked || self.manual)
                    && !self.offline()
                    && !self.layout_dirty
                    && !self.refreshing)
            && self.monitor_mode.is_none()
    }
    pub fn reading_status(&self) -> &str {
        self.t(if self.power_pending.is_some() {
            "powerRequested"
        } else if self.finding_ports {
            "portsLoading"
        } else if self.progress == Some(engine::ReadStage::Basics) {
            "readingBasics"
        } else if self.progress == Some(engine::ReadStage::Features) {
            "batchWaiting"
        } else {
            "reading"
        })
    }
    pub fn inspecting(&self) -> bool {
        self.accept_readings
    }
    pub fn stop_batch(&self) {
        self.worker
            .stop
            .store(true, std::sync::atomic::Ordering::Release);
    }
    pub fn send(&mut self, job: Job) -> Check<()> {
        if self.power_pending.is_some() {
            return Err("busyError");
        }
        if (self.monitor_mode.is_some() || self.offline())
            && !matches!(job, Job::Scan(_) | Job::Startup(_))
        {
            return Err("busyError");
        }
        if (matches!(job, Job::Apply(_) | Job::Adjust(..)) && !self.can_write())
            || (matches!(job, Job::Sync { .. })
                && (!self.can_automate() || self.cfg.paused(&today().0)))
        {
            return Err("realNotice");
        }
        if self.jobs > 20 || (self.accept_readings && !matches!(job, Job::Inspect(..))) {
            return Err("busyError");
        }
        if matches!(job, Job::Inspect(..)) {
            if self.jobs > 0 || self.layout_dirty {
                return Err("busyError");
            }
            if self.current().blocked {
                return Err("monitorMissing");
            }
            self.accept_readings = true;
            self.worker
                .stop
                .store(false, std::sync::atomic::Ordering::Release);
            if matches!(job, Job::Inspect(_, None)) {
                self.progress = Some(engine::ReadStage::Basics);
                self.info = Diagnostics::default();
                self.report_open = false;
                self.more = false;
                if self.page == Page::Diagnostics {
                    self.put(0, "");
                }
            }
        }
        self.busy |= matches!(
            job,
            Job::Scan(_) | Job::Startup(_) | Job::Inspect(..) | Job::Test(..)
        );
        if let Job::Power(ref request) = job {
            self.check_power(request)?;
            self.power_pending = Some(
                self.panels[request.locate(&self.panels, self.real)?]
                    .number
                    .clone(),
            );
            self.busy = true;
        }
        let receipt = timeline::Receipt::new(&job);
        if self.worker.send.send(job).is_err() {
            self.power_pending = None;
            self.accept_readings = false;
            self.busy = false;
            self.progress = None;
            self.finding_ports = false;
            return Err("platformError");
        }
        self.job_runs.push_back(receipt);
        self.jobs += 1;
        Ok(())
    }
    pub fn direct_change(&mut self, ops: Vec<Update>, ask: bool) -> Check<()> {
        self.direct_named(ops, ask, "")
    }
    fn direct_named(&mut self, ops: Vec<Update>, ask: bool, name: &str) -> Check<()> {
        let fields = ops
            .iter()
            .flat_map(|op| {
                op.levels
                    .iter()
                    .enumerate()
                    .filter(|(_, level)| level.is_some())
                    .map(|(k, _)| (op.id.clone(), k))
            })
            .collect::<Vec<_>>();
        self.named_change(ops, ask, name)?;
        for (id, k) in fields {
            self.interrupt_fades(&[id], Some(k), "interrupted");
        }
        Ok(())
    }
    pub fn change(&mut self, ops: Vec<Update>, ask: bool) -> Check<()> {
        self.named_change(ops, ask, "")
    }
    fn named_change(&mut self, ops: Vec<Update>, ask: bool, name: &str) -> Check<()> {
        if !self.can_write() {
            return Err("realNotice");
        }
        engine::validate_targets(&self.panels, &ops)?;
        if ask
            && (!name.is_empty() || ops.iter().any(|o| o.input.is_some()))
            && self.confirm_inputs(name, &ops, prompt::SwitchReason::Manual)?
        {
            let mut cfg = self.cfg.clone();
            cfg.confirm = false;
            self.persist(cfg)?;
        }
        self.send(Job::Apply(ops))
    }
    pub fn activate(&mut self, id: &str) -> Check<()> {
        let p = self
            .cfg
            .profiles
            .iter()
            .find(|p| p.id == id)
            .ok_or("cliProfile")?;
        self.direct_named(
            commands::profile_plan(p),
            self.cfg.confirm,
            &self.profile_name(p),
        )
    }
    // A caller can require a decision, but cannot suppress the user's confirmation setting.
    pub fn requested_profile(&mut self, id: &str, require_confirmation: bool) -> Check<()> {
        if !self.can_automate() {
            return Err("realNotice");
        }
        if !require_confirmation {
            return self.activate(id);
        }
        let p = self
            .cfg
            .profiles
            .iter()
            .find(|p| p.id == id)
            .ok_or("cliProfile")?;
        let ops = commands::profile_plan(p);
        engine::validate_targets(&self.panels, &ops)?;
        self.confirm_inputs(&self.profile_name(p), &ops, prompt::SwitchReason::External)?;
        self.direct_change(ops, false)
    }
    fn cli_profile_id(&self, flag: &str, value: &str) -> Check<String> {
        if flag == "--profile-id" {
            return Ok(value.to_owned());
        }
        let mut matches = self
            .cfg
            .profiles
            .iter()
            .filter(|p| self.profile_name(p).to_lowercase() == value.trim().to_lowercase());
        let p = matches.next().ok_or("cliProfile")?;
        if matches.next().is_some() {
            return Err("cliProfile");
        }
        Ok(p.id.clone())
    }
    pub fn targets(&self) -> Vec<commands::Target> {
        self.panels
            .iter()
            .enumerate()
            .map(|(i, d)| commands::Target {
                names: vec![self.name(i), d.model.clone(), d.number.clone()],
                key: d.id.clone(),
                levels: engine::levels(d),
                ports: self
                    .ports(i)
                    .into_iter()
                    .map(|n| (n, self.port(i, n)))
                    .collect(),
            })
            .collect()
    }
    pub fn cli(&mut self, args: &[String]) -> Check<()> {
        self.run_cli(args, false)
    }
    pub fn run_cli(&mut self, args: &[String], forwarded: bool) -> Check<()> {
        if let Some((selector, command)) = commands::power_args(args) {
            let i = commands::power_target(selector, &self.targets())?;
            return self.request_power(i, command, Some(selector.to_owned()));
        }
        if self.real
            && !self.can_automate()
            && !args.is_empty()
            && args != ["--tray"]
            && args != ["--diagnose"]
        {
            return Err("realNotice");
        }
        match args {
            [flag, value] if matches!(flag.as_str(), "--profile-id" | "--profile") => {
                let id = self.cli_profile_id(flag, value)?;
                self.requested_profile(&id, forwarded && self.real)
            }
            [flag] if flag == "--tray" => self.action(Act::Hide),
            [flag] if flag == "--diagnose" => {
                if self.offline() || self.current().blocked {
                    return Err("monitorMissing");
                }
                if self.jobs > 0 || self.dialog.is_some() || self.nav_dirty {
                    return Err("busyError");
                }
                self.page = Page::Diagnostics;
                self.reset();
                self.send(Job::Inspect(self.current().id.clone(), None))
            }
            [] => Ok(()),
            _ => {
                self.direct_change(
                    commands::plan(args, &self.targets(), self.selected)?,
                    self.cfg.confirm,
                )?;
                self.mark_source(workspace::ChangeSource::Command);
                Ok(())
            }
        }
    }
    pub fn receive(&mut self) {
        while let Ok(reply) = self.worker.receive.try_recv() {
            match reply {
                Reply::LayoutChanged => {
                    self.power_generation = self.power_generation.wrapping_add(1);
                    if self.real && self.monitor_mode.is_none() {
                        self.layout_dirty = true;
                        self.unlocked = false;
                        self.manual = false;
                        self.interrupt_fades(&[], None, "interrupted");
                        self.keys();
                        self.update_api();
                    }
                }
                Reply::FindingPorts => self.finding_ports = true,
                Reply::ScanFailed => {
                    self.power_generation = self.power_generation.wrapping_add(1);
                    self.refreshing = false;
                    self.layout_dirty = false;
                    self.monitor_mode = None;
                    self.start_args.clear();
                    self.run_login = false;
                    self.unlocked = false;
                    self.manual = false;
                    self.interrupt_fades(&[], None, "interrupted");
                    if self.real {
                        self.panels = Self::waiting();
                        self.selected = 0;
                        self.pending = None;
                        self.clear_reports();
                        self.problems.clear();
                        if self.dialog.is_none() && !self.nav_dirty {
                            self.reset();
                        }
                    }
                }
                Reply::Panels(list) => {
                    if self.refreshing
                        || self.monitor_mode.is_some()
                        || !same_displays(&self.panels, &list)
                    {
                        self.power_generation = self.power_generation.wrapping_add(1);
                    }
                    let switching = self.monitor_mode.is_some();
                    if let Some((new, cfg)) = self.monitor_mode.take()
                        && list
                            .first()
                            .is_some_and(|p| p.id.starts_with("panel-") == new)
                    {
                        self.real = new;
                        if let Err(k) = self.store.choose(new) {
                            self.notify(k, true)
                        }
                        self.cfg = cfg;
                        self.problems.clear();
                        self.locked_save = false;
                        self.last_minute = None;
                        self.unlocked = false;
                        self.manual = false;
                        self.single = false;
                        self.fading.clear();
                        self.active_rules.clear();
                        self.sync_started = false;
                        self.sync_error = None;
                        self.allow_manual();
                        if self.page != Page::Diagnostics {
                            self.page = Page::Home;
                        }
                        self.clear_reports();
                        self.reset();
                    }
                    let id = self.current().id.clone();
                    let prev = self.current().input;
                    if self.refreshing
                        && self.real
                        && !self.offline()
                        && !switching
                        && !same_displays(&self.panels, &list)
                    {
                        self.unlocked = false;
                        self.manual = false;
                        self.active_rules.clear();
                        self.interrupt_fades(&[], None, "interrupted");
                        self.keys();
                        self.update_api();
                    }
                    self.panels = list;
                    self.selected = self
                        .panels
                        .iter()
                        .position(|m| m.id == id)
                        .or_else(|| self.panels.iter().position(|m| m.x == 0 && m.y == 0))
                        .unwrap_or(0);
                    if self.current().id != id || self.current().input != prev {
                        self.pending = self.current().input.and_then(|n| n.try_into().ok());
                    }
                    let discovery = self.refreshing || id.is_empty() || switching;
                    if self.merge_ports()
                        && discovery
                        && self.real
                        && !self.read_only_start
                        && !self.locked_save
                        && self.panels.iter().all(|d| d.id.starts_with("panel-"))
                        && self.store.save(&self.cfg, true).is_err()
                    {
                        self.notify("storageWriteError", true);
                    }
                    if self.refreshing {
                        self.refreshing = false;
                        self.clear_reports();
                        self.reveal = false;
                        self.problems.retain(|(id, failure, _)| {
                            let Some(d) = self.panels.iter().find(|m| &m.id == id) else {
                                return false;
                            };
                            let ddc::DdcFailure::Read { code, .. } = failure else {
                                return true;
                            };
                            d.blocked
                                || match code {
                                    0x10 => d.brightness.is_none(),
                                    0x12 => d.contrast.is_none(),
                                    0x62 => d.volume.is_none(),
                                    0x60 => !matches!(d.input, Some(1..=255)),
                                    _ => true,
                                }
                        });
                        if self.page == Page::Inputs {
                            self.reset();
                        }
                    }
                }
                Reply::Progress(data, stage) => {
                    if self.accept_readings
                        && self.current().id == data.id
                        && self.progress.is_some()
                    {
                        self.info = data;
                        self.progress = Some(stage);
                    }
                }
                Reply::Report(data) => {
                    if self.accept_readings && self.current().id == data.id {
                        self.problems.retain(|(id, issue, _)| {
                            let ddc::DdcFailure::Read { code, .. } = issue else {
                                return true;
                            };
                            *id != data.id || !data.usable(*code)
                        });
                        self.info.merge(data);
                    }
                }
                Reply::Feedback(id, error) => {
                    let mut expanded = false;
                    self.problems.retain(|(device, _, open)| {
                        if device == &id {
                            expanded = *open;
                            false
                        } else {
                            true
                        }
                    });
                    if let Some(failure) = error {
                        self.problems.insert(0, (id, failure, expanded));
                    }
                }
                Reply::Synced(group, result) => self.record_sync(&group, result),
                Reply::Changes(changes) => self.record_values(changes),
                Reply::Adjusted(ok) => {
                    if let Some((i, ids)) = self.osd.pop_front()
                        && ok
                        && self.cfg.osd
                        && !self.store.sandbox
                    {
                        for id in ids {
                            if let Some(j) = self.panels.iter().position(|m| m.id == id) {
                                self.overlay_at(j, i);
                                if !self.real {
                                    break;
                                }
                            }
                        }
                    }
                }
                Reply::Notice(k) => {
                    self.finding_ports = false;
                    if self.real && self.accept_readings && k == "monitorMissing" {
                        self.probe_layout = true;
                    }
                    self.complete_runs(k);
                    self.flush_values(false);
                    if k == "batchStopped" && self.accept_readings && self.progress.is_some() {
                        self.info.stopped = true;
                    }
                    self.accept_readings = false;
                    self.progress = None;
                    self.jobs = self.jobs.saturating_sub(1);
                    self.busy = self.jobs != 0;
                    if let Some(number) = self.power_pending.take() {
                        self.notify(
                            k,
                            !k.starts_with("powerConfirmed") && !k.starts_with("powerRead"),
                        );
                        self.notice = format!("{} {} · {}", self.t("display"), number, self.notice);
                    } else if !k.is_empty() || !self.error {
                        self.notify(
                            k,
                            !matches!(k, "" | "sent" | "ready" | "retry" | "batchStopped"),
                        );
                    }
                }
            }
        }
    }
    pub fn overlay(&self, i: usize) {
        self.overlay_at(self.selected, i);
    }
    fn overlay_at(&self, j: usize, i: usize) {
        let d = &self.panels[j];
        if let Some(value) = engine::levels(d)[i] {
            let (x, y, width, height) = if self.real {
                (d.x, d.y, d.width, d.height)
            } else {
                (0, 0, unsafe { GetSystemMetrics(SM_CXSCREEN) }, unsafe {
                    GetSystemMetrics(SM_CYSCREEN)
                })
            };
            osd::display(osd::Overlay {
                x,
                y,
                width,
                height,
                title: self.name(j),
                label: self.t(LEVELS[i]).into(),
                value,
                dark: match self.cfg.osd_theme {
                    1 => false,
                    2 => true,
                    _ => self.dark(),
                },
                position: self.cfg.position,
                duration: self.cfg.duration,
            });
        }
    }
    pub fn expire(&mut self) -> bool {
        if !self.notice.is_empty()
            && self.notice_at.elapsed() > Duration::from_secs(if self.error { 9 } else { 4 })
        {
            self.limit_field = None;
            self.notice.clear();
            return true;
        }
        false
    }
}
pub struct Fade {
    pub run: Option<activity::Tracking>,
    pub begin: Instant,
    pub seconds: u64,
    pub initial: Vec<Update>,
    pub final_values: [Option<u8>; 3],
}
