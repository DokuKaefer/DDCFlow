use super::*;
pub type Rect = (i32, i32, i32, i32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Profiles,
    Inputs,
    Controls,
    Auto,
    History,
    Diagnostics,
    Settings,
    News,
}
pub const PAGES: [(Page, &str, &str); 9] = [
    (Page::Home, "overview", "monitor"),
    (Page::Profiles, "profiles", "layers"),
    (Page::Inputs, "sources", "cable"),
    (Page::Controls, "controls", "mouse"),
    (Page::Auto, "schedules", "calendar-clock"),
    (Page::History, "runHistory", "history"),
    (Page::Diagnostics, "diagnostics", "activity"),
    (Page::Settings, "settings", "settings"),
    (Page::News, "whatsNew", "file-text"),
];
pub const LEVELS: [&str; 3] = ["brightness", "contrast", "volume"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    Templates,
    Profile(usize),
    Group(usize),
    Schedule(usize),
    Rule(usize),
    Sync,
    Location,
    Vacation,
    Session,
    Import,
    Restore,
    HistoryRestore,
    Power,
    UpdateConsent { scroll: i32 },
    Api,
}

impl Dialog {
    pub fn is_confirmation(self) -> bool {
        matches!(
            self,
            Self::Power | Self::HistoryRestore | Self::UpdateConsent { .. }
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Nav(Page),
    MonitorHistory,
    PowerMenu,
    ConfirmPower,
    PowerPermission(usize, bool, u64),
    HistoryMonitor,
    HistoryField,
    ClearValues,
    RestoreValue(usize),
    ConfirmRestore,
    ConfirmUpdates,
    Tab(usize),
    Select(usize),
    Refresh,
    Identify,
    Choose,
    Switch,
    Run(usize),
    Edit(Dialog),
    CaptureProfile,
    Profile(assignments::Action),
    ProfileSlider(usize, usize),
    Favorite(usize),
    Cancel,
    Save,
    Remove,
    ConfirmRemove,
    Field(usize),
    Toggle(&'static str),
    Set(&'static str, usize),
    Choice(&'static str),
    Slider(usize),
    PlanSlider(usize),
    Plan(planner::Action),
    Date(datepick::Action),
    Name,
    SourceMore(usize),
    SourceSerial(usize),
    SourceCancel(usize),
    AddPort(usize),
    RemovePort(usize, u8),
    StopBatch,
    HistoryEntry(usize),
    ClearHistorySearch,
    ForgetInput(usize),
    Mapping(usize),
    Reload,
    NewSyncGroup,
    ManageGroups,
    Problem(usize, bool),
    CopyApi,
    LaunchApi,
    PickProgram,
    Programs(program_list::Action),
    Reveal,
    Hide,
    Open,
    Quit,
    Inspect(Option<u8>),
    Manual,
    Copy,
    Report,
    More,
    Mode,
    ModeSettings,
    Updates(update_ui::Action),
    Unlock,
    ManualMode,
    Test,
    ViewOne,
    Export,
    Import,
    Xml,
    Folder,
    LanguageFolder,
    BackupFolder,
    Osd,
    Enable(usize),
    EnableRule(usize),
    DeleteRule(usize),
    Skip(usize),
    Key(usize),
    CommitInputs(usize),
    Shortcut(usize),
    ClearShortcut,
    TryApi(usize),
    Binding(usize, usize, usize),
    Symbol(usize, usize),
    Position(usize),
    OsdSetting(bool),
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Plain,
    Primary,
    Flat,
    Muted,
    Danger,
    Nav(bool),
    Tab(bool),
    Tile(usize, bool),
    Follower,
    ErrorCard,
    Toggle(bool),
    CheckBox(bool),
    Swatch(u32),
    ClockPart,
    DayTile(datepick::Cell),
    Program(bool),
    Section(bool),
    Device(bool),
    Position(bool),
    Slider(Option<u8>),
    Edit,
    Drop,
    Icon,
    Star(bool),
    Brand,
    ScheduleBar,
    Link,
    Static,
    ReleaseNote,
    History(bool),
    Release(bool, bool),
}
#[derive(Clone)]
pub struct Node {
    pub rect: Rect,
    pub value: String,
    pub name: String,
    pub icon: &'static str,
    pub style: Style,
    pub action: Act,
    pub enabled: bool,
    pub surface: u32,
    pub cue: String,
    pub right_align: bool,
    pub limit: edit::Limit,
}
pub enum Shape {
    Panel(Rect, u32, u32, i32),
    Text(Rect, String, i32, i32, u32, u32),
    CopyArea(Rect, String),
    Glyph(Rect, &'static str, i32, u32),
    Grid(Rect),
    Mark(Rect),
    Number(Rect, Option<u8>, u32),
    Level(Rect, usize, bool),
    Dot(i32, i32, u32),
    ColorDot(i32, i32, i32, u32),
}
#[derive(Clone, Copy)]
pub struct Colors {
    pub bg: u32,
    pub panel: u32,
    pub side: u32,
    pub ink: u32,
    pub muted: u32,
    pub edge: u32,
    pub key: u32,
    pub on: u32,
    pub soft: u32,
    pub warn: u32,
    pub dark: bool,
}
impl Colors {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                bg: 0x15181d,
                panel: 0x20242b,
                side: 0x1a1e24,
                ink: 0xf1f5fb,
                muted: 0xabb7c8,
                edge: 0x373d47,
                key: 0x66d7c6,
                on: 0x07302d,
                soft: 0x173d3c,
                warn: 0xffbf83,
                dark,
            }
        } else {
            Self {
                bg: 0xf6f8fa,
                panel: 0xffffff,
                side: 0xeef1f5,
                ink: 0x192533,
                muted: 0x526174,
                edge: 0xdce2e9,
                key: 0x026d68,
                on: 0xffffff,
                soft: 0xd6eee9,
                warn: 0x86471f,
                dark,
            }
        }
    }
}
pub struct Scene {
    pub side: i32,
    pub moving_nodes: std::ops::Range<usize>,
    pub moving_shapes: std::ops::Range<usize>,
    pub thumb: Option<usize>,
    pub calendar_area: Option<Rect>,
    pub power_top: Option<i32>,
    pub under: Option<Box<Scene>>,
    pub colors: Colors,
    pub shapes: Vec<Shape>,
    pub nodes: Vec<Node>,

    pub x: i32,
    pub w: i32,
    pub h: i32,
    pub bottom: i32,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            colors: Colors::new(true),
            side: 0,
            moving_nodes: 0..0,
            moving_shapes: 0..0,
            thumb: None,
            calendar_area: None,
            power_top: None,
            under: None,
            shapes: vec![],
            nodes: vec![],

            x: 0,
            w: 0,
            h: 0,
            bottom: 0,
        }
    }
}
impl Scene {
    pub fn limit(&self) -> i32 {
        (self.bottom + 38 - self.h).max(0)
    }
    pub fn translate(&mut self, shift: i32, position: i32) {
        if let Some(r) = &mut self.calendar_area {
            r.1 += shift;
        }
        for shape in &mut self.shapes[self.moving_shapes.clone()] {
            shape.shift(shift);
        }
        for node in &mut self.nodes[self.moving_nodes.clone()] {
            node.rect.1 += shift;
        }
        let limit = self.limit();
        if let Some(i) = self.thumb
            && let Shape::Panel(r, ..) = &mut self.shapes[i]
        {
            r.1 = (i64::from(self.h - r.3) * i64::from(position) / i64::from(limit)) as i32;
        }
    }
    pub fn panel(&mut self, r: Rect) {
        let c = self.colors;
        self.shapes.push(Shape::Panel(r, c.panel, c.edge, 14));
    }
    pub fn line(&mut self, x: i32, y: i32, w: i32) {
        let c = self.colors.edge;
        self.shapes.push(Shape::Panel((x, y, w, 1), c, c, 0));
    }
    pub fn words(&mut self, b: Rect, val: impl Into<String>, size: i32, weight: i32, col: u32) {
        self.shapes
            .push(Shape::Text(b, val.into(), size, weight, col, DT_LEFT));
    }
    pub fn copy_last(&mut self) {
        if let Some(Shape::Text(rect, text, ..)) = self.shapes.last()
            && !matches!(text.as_str(), "" | "—" | "••••••••")
        {
            self.shapes.push(Shape::CopyArea(*rect, text.clone()));
        }
    }
    pub fn copy_at(&self, x: i32, y: i32) -> Option<String> {
        let inside =
            |(left, top, w, h): Rect| (left..left + w).contains(&x) && (top..top + h).contains(&y);
        if let Some(node) = self.nodes.iter().rev().find(|n| inside(n.rect)) {
            if node.style == Style::ErrorCard {
                let top = y - node.rect.1;
                return match top {
                    0..=74 => Some(node.value.lines().take(2).collect::<Vec<_>>().join("\r\n")),
                    100.. if node.rect.3 > 108 => {
                        Some(node.value.lines().skip(3).collect::<Vec<_>>().join("\r\n"))
                    }
                    _ => None,
                };
            }
            return None;
        }
        self.shapes.iter().rev().find_map(|s| match s {
            Shape::CopyArea(rect, text) if inside(*rect) && !text.is_empty() => Some(text.clone()),
            _ => None,
        })
    }
    pub fn text(&mut self, b: Rect, val: impl Into<String>) {
        self.words(b, val, 14, 400, self.colors.ink);
    }
    pub fn hint(&mut self, b: Rect, val: impl Into<String>) {
        self.words(b, val, 13, 400, self.colors.muted);
    }
    pub fn sub(&mut self, b: Rect, val: impl Into<String>) {
        self.words(b, val, 15, 600, self.colors.ink);
    }
    pub fn glyph(&mut self, b: Rect, icon: &'static str, col: u32) {
        self.shapes.push(Shape::Glyph(b, icon, 16, col));
    }
    pub fn button(
        &mut self,
        r: Rect,
        label: impl Into<String>,
        icon: &'static str,
        style: Style,
        action: Act,
    ) -> &mut Node {
        let value = label.into();
        let (cx, cy) = (r.0 + r.2 / 2, r.1 + r.3 / 2);
        let surface = self
            .shapes
            .iter()
            .rev()
            .find_map(|s| match *s {
                Shape::Panel((x, y, w, h), color, _, _)
                    if cx >= x && cx < x + w && cy >= y && cy < y + h =>
                {
                    Some(color)
                }
                Shape::Grid((x, y, w, h)) if cx >= x && cx < x + w && cy >= y && cy < y + h => {
                    Some(self.colors.side)
                }
                _ => None,
            })
            .unwrap_or(self.colors.bg);
        self.nodes.push(Node {
            surface,
            cue: String::new(),
            right_align: false,
            limit: edit::Limit::Exact(0),
            rect: r,
            name: value.clone(),
            value,
            icon,
            style,
            action,
            enabled: true,
        });
        self.nodes.last_mut().unwrap()
    }
    pub fn counter(&mut self, a: &App, index: usize, right: i32, y: i32) {
        let used = a.field(index).chars().count();
        let limit = a.edit_limit(index).count();
        let color = if used >= limit {
            self.colors.warn
        } else {
            self.colors.muted
        };
        self.shapes.push(Shape::Text(
            (right - 62, y, 62, 24),
            format!("{used} / {limit}"),
            12,
            500,
            color,
            DT_RIGHT,
        ));
    }
    pub fn entry(&mut self, r: Rect, a: &App, i: usize, label: &str) {
        let (x, y, w, h) = r;
        let c = self.colors;
        let edge = if a.limit_field == Some(i) {
            c.warn
        } else {
            c.edge
        };
        self.shapes.push(Shape::Panel(r, c.panel, edge, 8));
        let n = self.button(
            (x + 10, y + 7, w - 20, h - 14),
            a.field(i),
            "",
            Style::Edit,
            Act::Field(i),
        );
        n.name = label.into();
        if a.dialog.is_none()
            && (a.page == Page::News
                || a.page == Page::Diagnostics
                || (a.page == Page::Inputs && !i.is_multiple_of(SOURCE_FIELDS)))
        {
            n.cue = label.into();
        }
    }
    pub fn tabs(&mut self, a: &App, keys: &[&str], mut y: i32) -> i32 {
        // Reserve the icon and the measured caption before distributing the gaps.
        let widths: Vec<_> = keys
            .iter()
            .map(|k| (paint::label_width(a.t(k), 13, 600) + 32).min(self.w))
            .collect();
        let mut start = 0;
        while start < keys.len() {
            let mut end = start + 1;
            let mut total = widths[start];
            while end < keys.len() && total + widths[end] + 6 * (end - start) as i32 <= self.w {
                total += widths[end];
                end += 1;
            }
            let gap = ((self.w - total) / (end - start - 1).max(1) as i32).min(18);
            let mut x = self.x;
            self.line(self.x, y + 36, self.w);
            for i in start..end {
                let key = keys[i];
                self.button(
                    (x, y, widths[i], 36),
                    a.t(key),
                    match key {
                        "wheel" => "mouse",
                        "groups" => "layers",
                        "symbols" => "panel-bottom",
                        "osd" => "panel-top",
                        "myPlans" => "calendar-days",
                        "autoRules" | "valueChanges" => "sliders-horizontal",
                        "allActivity" => "list",
                        "automationRuns" => "calendar-clock",
                        _ => "history",
                    },
                    Style::Section(a.tab == i),
                    Act::Tab(i),
                );
                x += widths[i] + gap;
            }
            y += 40;
            start = end;
        }
        y - 4
    }
    pub fn devices(&mut self, a: &App, y: i32) {
        let c = self.colors;
        self.shapes
            .push(Shape::Panel((self.x, y, self.w, 38), c.side, c.side, 10));
        let w = (self.w - 6) / a.panels.len().max(1) as i32;
        for (pos, i) in a.order().into_iter().enumerate() {
            self.button(
                (self.x + 3 + w * pos as i32, y + 4, w - 2, 30),
                format!("{}   {}", a.panels[i].number, a.name(i)),
                "",
                Style::Device(i == a.selected),
                Act::Select(i),
            )
            .enabled = !a.inspecting();
        }
    }
    pub fn compose(a: &App, width: i32, height: i32) -> Self {
        let c = Colors::new(a.dark());
        let compact = width <= 1020;
        let side = if compact { 170 } else { 198 };
        let margin = if compact { 20 } else { 32 };
        let w = (width - side - 2 * margin).min(1096);
        let x = side + (width - side - w) / 2;
        let mut v = Self {
            colors: c,
            side,
            x,
            w,
            h: height,
            ..Default::default()
        };
        let t = |k: &str| a.t(k);
        v.shapes
            .push(Shape::Panel((0, 0, side, height), c.side, c.side, 0));
        v.shapes
            .push(Shape::Panel((side - 1, 0, 1, height), c.edge, c.edge, 0));
        let brand = if compact { 18 } else { 22 };
        v.shapes.push(Shape::Mark((brand, 23, 34, 34)));
        v.words(
            (brand + 45, 23, side - brand - 45, 34),
            t("brand"),
            20,
            700,
            c.ink,
        );
        let (news, navigation) = PAGES.split_last().unwrap();
        let top = if height < 615 { 72 } else { 89 };
        let step = ((height - 133 - top) / navigation.len() as i32).min(49);
        for (i, &(page, key, icon)) in navigation.iter().enumerate() {
            v.button(
                (14, top + step * i as i32, side - 29, (step - 4).min(43)),
                t(key),
                icon,
                Style::Nav(page == a.page),
                Act::Nav(page),
            );
        }
        let foot = if a.real || !a.store.sandbox {
            height - 125
        } else {
            height - 119
        };
        v.line(14, foot, side - 29);
        v.shapes.push(Shape::Dot(
            27,
            foot + 26,
            if a.offline() {
                c.muted
            } else if a.real {
                c.key
            } else {
                0x20bb90
            },
        ));
        v.hint(
            (37, foot + 11, side - 48, 29),
            t("connected").replace(
                "{count}",
                &if a.offline() { 0 } else { a.panels.len() }.to_string(),
            ),
        );
        if !a.real && !a.store.sandbox {
            v.button(
                (14, height - 86, side - 29, 28),
                t("real"),
                "monitor",
                Style::Flat,
                Act::Mode,
            );
        } else if a.real {
            v.button(
                (14, height - 86, side - 29, 28),
                t(a.mode_label()),
                "",
                Style::Flat,
                Act::ModeSettings,
            );
        }
        let history = v.button(
            (
                14,
                if a.store.sandbox && !a.real {
                    height - 70
                } else {
                    height - 54
                },
                side - 29,
                48,
            ),
            if a.real {
                format!("{}\n{}", t("changelog"), env!("CARGO_PKG_VERSION"))
            } else {
                format!(
                    "{}\n{} · {}",
                    t("changelog"),
                    env!("CARGO_PKG_VERSION"),
                    t("demo")
                )
            },
            if a.updates.state.notice().is_some() {
                "bell"
            } else {
                news.2
            },
            Style::History(a.page == Page::News),
            Act::Nav(Page::News),
        );
        if let Some(label) = a.update_label() {
            history.name = format!("{} · {label}", history.name);
        }
        let mut offset = v.shapes.len();
        let mut fixed = v.nodes.len();
        {
            let title = PAGES.iter().find(|p| p.0 == a.page).unwrap().1;
            let wrapped = a.page == Page::Profiles && v.wrap_profile_actions(a);
            let y = v.top() + if wrapped { 22 } else { -1 };
            v.words((x, y, w, 38), t(title), 27, 650, c.ink);
            if a.offline()
                && (a.busy || matches!(a.page, Page::Home | Page::Inputs | Page::Diagnostics))
            {
                v.no_displays(a, v.row_start());
            } else {
                match a.page {
                    Page::Home => v.home(a),
                    Page::Profiles => v.profiles(a),
                    Page::Inputs => v.inputs(a),
                    Page::Controls => v.controls(a),
                    Page::Auto => v.automation(a),
                    Page::History => v.activity_history(a),
                    Page::Diagnostics => v.diagnostics(a),
                    Page::Settings => v.settings(a),
                    Page::News => v.news(a),
                }
            }
        }
        if let Some(d) = a.dialog {
            v = Self {
                under: Some(Box::new(v)),
                colors: c,
                x: 0,
                w: width,
                h: height,
                ..Default::default()
            };
            offset = 0;
            fixed = 0;
            if let Some(client) = &a.tester {
                v.under = None;
                v.test_page(a, client);
            } else {
                v.dialog(a, d);
            }
        }
        if a.offline() {
            for n in &mut v.nodes {
                n.enabled &= a.offline_available(n.action);
            }
        } else if a.refreshing || a.monitor_mode.is_some() {
            for n in &mut v.nodes {
                n.enabled = false;
            }
        }
        let inset = if a.dialog.is_none() && matches!(a.page, Page::Diagnostics | Page::Settings) {
            79 - v.row_start()
        } else {
            0
        };
        v.bottom -= inset;
        let position = a.scroll.clamp(0, v.limit());
        v.moving_shapes = offset..v.shapes.len();
        v.moving_nodes = fixed..v.nodes.len();
        if inset > 0
            && let Shape::Text(r, ..) = &mut v.shapes[offset]
        {
            r.1 += inset;
        }
        for n in &mut v.nodes[fixed..] {
            if let Act::Field(index) = n.action {
                n.limit = a.edit_limit(index);
            }
        }
        let extent = v.bottom + 38;
        if extent > height {
            let h = (height * height / extent).max(20);
            v.thumb = Some(v.shapes.len());
            v.shapes
                .push(Shape::Panel((width - 6, 0, 4, h), c.muted, c.muted, 2));
        }
        v.translate(-position - inset, position);
        let inline_limit = a.limit_field == Some(0)
            && matches!(a.dialog, Some(Dialog::Profile(_) | Dialog::Group(_)))
            && !a.delete_pending;
        let unsaved = a.store.writes.borrow().failed();
        if unsaved
            || ((!inline_limit && !a.notice.is_empty()) || a.busy)
                && !(a.offline() && a.busy || a.page == Page::Diagnostics && a.progress.is_some())
        {
            let text = if unsaved {
                a.t("settingsUnsaved")
            } else if a.busy {
                a.reading_status()
            } else {
                &a.notice
            };
            let x = if a.dialog.is_some() { 20 } else { x };
            let w = if a.dialog.is_some() { width - 40 } else { w };
            v.shapes
                .push(Shape::Panel((x, height - 33, w, 32), c.side, c.edge, 7));
            v.words(
                (x + 10, height - 33, w - 20, 32),
                text,
                13,
                500,
                if unsaved || a.error { c.warn } else { c.key },
            );
            v.copy_last();
        }
        if a.dialog.is_none() && a.page == Page::Home {
            let mut top = 79;
            for (i, (id, issue, show)) in a.problems.iter().enumerate() {
                let Some(j) = a.panels.iter().position(|m| m.id == *id) else {
                    continue;
                };
                let mut lines = vec![
                    t("ddcMonitor").replace("{name}", &a.name(j)),
                    t(issue.message()).to_string(),
                    t("ddcDetails").to_string(),
                ];
                if *show {
                    lines.push(format!("{}   0x{:02X}", t("ddcCode"), issue.code()));
                    if let ddc::DdcFailure::Read { attempts, .. } = issue {
                        lines.push(format!("{}   {attempts}", t("ddcAttempts")));
                    }
                    match issue {
                        ddc::DdcFailure::Read {
                            reason: ddc::ReadFailure::Invalid { current, max },
                            ..
                        } => {
                            let value = t("ddcRange")
                                .replace("{value}", &current.to_string())
                                .replace("{max}", &max.to_string());
                            lines.push(format!("{}   {value}", t("ddcInvalid")));
                        }
                        ddc::DdcFailure::Read {
                            reason: ddc::ReadFailure::System { windows },
                            ..
                        }
                        | ddc::DdcFailure::Write { windows, .. } => {
                            lines.push(format!("{}   {windows}", t("ddcWindows")));
                        }
                    }
                }
                let h = 107 + 22 * (lines.len() - 3) as i32;
                if top + h > height - 34 {
                    break;
                }
                v.button(
                    (width - 398, top, 379, h),
                    lines.join("\n"),
                    "triangle-alert",
                    Style::ErrorCard,
                    Act::Problem(i, false),
                );
                let close = v.button(
                    (width - 57, top + 6, 30, 30),
                    "",
                    "x",
                    Style::Icon,
                    Act::Problem(i, true),
                );
                close.name = format!("{} · {}", t("close"), lines[0]);
                close.surface = c.panel;
                top += h + 9;
            }
        }
        v
    }
    pub fn no_displays(&mut self, a: &App, y: i32) -> i32 {
        let (x, w, c) = (self.x, self.w, self.colors);
        let height = if a.busy { 172 } else { 237 };
        self.panel((x, y, w, height));
        self.shapes.push(Shape::Glyph(
            (x + w / 2 - 22, y + 26, 44, 44),
            if a.busy { "refresh-cw" } else { "monitor-cog" },
            34,
            c.key,
        ));
        self.shapes.push(Shape::Text(
            (x + 18, y + 77, w - 36, 35),
            if a.busy {
                a.reading_status()
            } else {
                a.t("notFound")
            }
            .into(),
            18,
            600,
            c.ink,
            DT_CENTER,
        ));
        if !a.busy {
            self.shapes.push(Shape::Text(
                (x + 24, y + 111, w - 48, 52),
                a.t("inactive").into(),
                13,
                400,
                c.muted,
                DT_CENTER,
            ));
            self.button(
                (x + w / 2 - 166, y + 175, 160, 36),
                a.t("refresh"),
                "refresh-cw",
                Style::Primary,
                Act::Refresh,
            );
            self.button(
                (x + w / 2 + 6, y + 175, 160, 36),
                a.t("simulation"),
                "laptop",
                Style::Plain,
                Act::Mode,
            );
        }
        self.bottom = y + height;
        self.bottom
    }
    pub fn top(&self) -> i32 {
        if self.w <= 810 && self.x == 190 {
            20
        } else {
            26
        }
    }
    pub fn gap(&self) -> i32 {
        if self.w <= 710 {
            12
        } else if self.top() == 20 {
            15
        } else {
            18
        }
    }
    pub fn row_start(&self) -> i32 {
        self.top() + 36 + self.gap()
    }
    fn home(&mut self, a: &App) {
        let (x, w, h, c) = (self.x, self.w, self.h, self.colors);
        let r = x + w;
        let t = |k: &str| a.t(k);
        self.button(
            (r - 125, self.top(), 125, 36),
            t("refresh"),
            "refresh-cw",
            Style::Plain,
            Act::Refresh,
        );
        let quick = self.row_start();
        self.sub((x, quick, 240, 30), t("quick"));
        self.button(
            (r - 146, quick, 146, 30),
            t("addProfile"),
            "plus",
            Style::Flat,
            Act::CaptureProfile,
        )
        .enabled = a.panels.iter().any(|d| !d.blocked);
        let (mut bx, mut y) = (x, quick + 38);
        for (i, p) in a.cfg.profiles.iter().enumerate() {
            let name = a.profile_name(p);
            let size = (25 + paint::label_width(&name, 13, 600)).min(250);
            if bx + size > r {
                bx = x;
                y += 44;
            }
            self.button((bx, y, size, 36), name, "", Style::Plain, Act::Run(i))
                .enabled = a.can_write();
            bx += size + 8;
        }
        if a.cfg.profiles.is_empty() {
            self.hint((x, y, w - 197, 36), t("captureHint"));
            if !a.templates().is_empty() {
                self.button(
                    (r - 185, y, 185, 36),
                    t("try"),
                    "layers",
                    Style::Plain,
                    Act::Edit(Dialog::Templates),
                );
            }
        }
        y += 36 + self.gap();
        let narrow = w <= 710;
        let compact = self.top() == 20;
        let gh = if narrow {
            181
        } else {
            (h * 34 / 100).clamp(181, 300)
        };
        self.shapes.push(Shape::Grid((x, y, w, gh + 54)));
        self.words((x + 18, y + 13, 200, 30), t("layout"), 13, 600, c.muted);
        self.button(
            (r - 143, y + 13, 127, 30),
            t("identify"),
            "scan",
            Style::Plain,
            Act::Identify,
        );
        let list = if a.single {
            vec![a.selected]
        } else {
            a.order()
        };
        let screens: Vec<_> = list
            .iter()
            .map(|&i| {
                let m = &a.panels[i];
                Bounds {
                    x: m.x,
                    y: m.y,
                    width: m.width,
                    height: m.height,
                }
            })
            .collect();
        let max = screens.iter().map(|b| b.width).max().unwrap_or(1).max(1);
        let left = screens.iter().map(|b| b.x).min().unwrap_or(0);
        let right = screens.iter().map(|b| b.x + b.width).max().unwrap_or(0);
        let aw = (w - 50).min(((right - left) as i64 * 230 / max as i64) as i32);
        let boxes = monitor_core::fit(&screens, aw, gh - 12);
        for (&i, b) in list.iter().zip(boxes) {
            let m = &a.panels[i];
            let chosen = i == a.selected;
            let state = match m.power {
                Some(2) => a.t("powerStandby").into(),
                Some(3) => a.t("powerSuspend").into(),
                Some(4) => a.t("powerOff").into(),
                _ => a.active(i),
            };
            let label = if a.identifying {
                m.number.clone()
            } else {
                format!("{}\n{}\n{}", m.number, a.name(i), state)
            };
            let n = self.button(
                (
                    x + (w - aw) / 2 + b.x + if chosen { 0 } else { 4 },
                    y + 50 + b.y + if chosen { 0 } else { 4 },
                    b.width + if chosen { 1 } else { -7 },
                    b.height + if chosen { 1 } else { -7 },
                ),
                label,
                "",
                Style::Tile(i, chosen),
                Act::Select(i),
            );
            n.name = format!(
                "{} {} · {} · {} · {} {} × {} · {} {}",
                t("display"),
                m.number,
                a.name(i),
                m.model,
                if chosen { t("chosen") } else { "" },
                m.width,
                m.height,
                state,
                if m.blocked {
                    t("notread")
                } else {
                    t("connectionLabel")
                }
            );
        }
        y += gh + 54 + self.gap();
        let d = &a.panels[a.selected];
        let height = if narrow {
            200
        } else if compact {
            138
        } else {
            144
        };
        self.panel((x, y, w, height));
        let split = x + 53 + ((w - 78) * 100 / 215).max(244);
        let pad = if compact { 19 } else { 25 };
        let left = x + pad;
        let caption = if narrow { left } else { left + 66 };
        let switch_right = if narrow { r - pad } else { split - pad - 3 };
        let switch_y = if narrow { y + 20 } else { y + 58 + pad };
        let input_x = if narrow { switch_right - 296 } else { left };
        let detail = if narrow {
            input_x - 48
        } else {
            switch_right - 35
        };
        if narrow {
            self.line(left, y + 78, w - 2 * pad);
        } else {
            self.shapes.push(Shape::Panel(
                (split, y + pad - 3, 1, height - 2 * pad + 6),
                c.edge,
                c.edge,
                0,
            ));
            self.shapes
                .push(Shape::Panel((left, y + pad, 53, 34), 0x0d827c, 0x0d827c, 5));
            self.shapes.push(Shape::Text(
                (left, y + pad - 1, 53, 34),
                d.number.clone(),
                17,
                600,
                0xffffff,
                DT_CENTER,
            ));
            self.shapes.push(Shape::Panel(
                (left + 24, y + pad + 34, 5, 4),
                c.muted,
                c.muted,
                0,
            ));
            self.shapes.push(Shape::Panel(
                (left + 16, y + pad + 38, 21, 2),
                c.muted,
                c.muted,
                0,
            ));
        }
        let history = detail - 76;
        let status = !compact && history - caption >= 174;
        let name_w = history - caption - if status { 74 } else { 3 };
        self.words(
            (caption, y + pad - 5, name_w, 27),
            a.name(a.selected),
            19,
            600,
            c.ink,
        );
        self.hint(
            (
                caption,
                if narrow { y + 55 } else { y + pad + 22 },
                if narrow {
                    input_x - caption - 6
                } else {
                    split - caption - 5
                },
                21,
            ),
            format!("{} · {} × {}", d.model, d.width, d.height),
        );
        self.copy_last();
        if status {
            let ok =
                !d.blocked && (d.input.is_some() || engine::levels(d).iter().any(Option::is_some));
            self.shapes.push(Shape::Dot(
                history - 66,
                y + 37,
                if ok { 0x20b98e } else { c.warn },
            ));
            self.words(
                (history - 56, y + 25, 56, 24),
                t("connectionLabel"),
                12,
                400,
                if ok { c.key } else { c.warn },
            );
        }
        self.button(
            (history, y + 18, 36, 36),
            "",
            "history",
            Style::Icon,
            Act::MonitorHistory,
        )
        .name = t("monitorHistory").replace("{monitor}", &a.name(a.selected));
        self.button(
            (history + 38, y + 18, 36, 36),
            "",
            "power",
            Style::Icon,
            Act::PowerMenu,
        );
        let power = self.nodes.last_mut().unwrap();
        power.name = format!("{} · {}", t("powerControl"), a.power_label(a.selected));
        power.enabled = !d.blocked && a.jobs == 0 && !a.layout_dirty;
        self.button(
            (detail, y + 18, 36, 36),
            "",
            "info",
            Style::Icon,
            Act::Nav(Page::Diagnostics),
        )
        .name = t("monitorDetails").into();
        let source = if let Some(n) = a.pending {
            a.describe(a.selected, n, true)
        } else {
            t("next").into()
        };
        self.button(
            (input_x, switch_y, switch_right - input_x - 126, 39),
            source,
            "",
            Style::Drop,
            Act::Choose,
        )
        .enabled = !d.blocked;
        self.button(
            (switch_right - 116, switch_y + 1, 116, 37),
            t("switch"),
            "arrow-right-left",
            Style::Plain,
            Act::Switch,
        )
        .enabled = a.can_write()
            && !d.blocked
            && a.pending.is_some()
            && a.pending.map(u32::from) != d.input;
        for (i, value) in engine::levels(d).into_iter().enumerate() {
            let (start, yy, line_h) = if narrow {
                (x + 13, y + 89 + 30 * i as i32, 30)
            } else {
                (split + pad - 5, y + pad - 8 + 38 * i as i32, 34)
            };
            let track = start + 117;
            let icon = ["sun", "contrast", "volume-2"][i];
            self.glyph((start, yy, 27, line_h), icon, c.muted);
            self.button(
                (start + 31, yy, 84, line_h),
                t(LEVELS[i]),
                "",
                Style::Static,
                Act::Name,
            );
            self.button(
                (track, yy, r - track - pad - 34, line_h),
                t(LEVELS[i]),
                "",
                Style::Slider(value),
                Act::Slider(i),
            )
            .enabled = value.is_some() && !d.blocked && a.can_write();
            self.shapes
                .push(Shape::Level((r - pad - 27, yy, 32, line_h), i, false));
        }
        self.bottom = y + height;
        if d.blocked || d.input_requested {
            self.words(
                (x, self.bottom + 5, w, 32),
                t(if d.blocked { "inactive" } else { "pendingHint" }),
                14,
                500,
                c.warn,
            );
            self.bottom += 37;
        }
    }
}

impl Shape {
    pub fn bounds(&self) -> Rect {
        match self {
            Shape::Panel(r, ..)
            | Shape::Text(r, ..)
            | Shape::CopyArea(r, ..)
            | Shape::Glyph(r, ..)
            | Shape::Grid(r)
            | Shape::Level(r, ..)
            | Shape::Number(r, ..)
            | Shape::Mark(r) => *r,
            Shape::ColorDot(x, y, r, _) => (x - r, y - r, 2 * r + 1, 2 * r + 1),
            Shape::Dot(x, y, _) => (x - 3, y - 3, 7, 7),
        }
    }
    pub fn shift(&mut self, amount: i32) {
        match self {
            Shape::Panel(r, ..)
            | Shape::Text(r, ..)
            | Shape::CopyArea(r, ..)
            | Shape::Glyph(r, ..)
            | Shape::Grid(r)
            | Shape::Level(r, ..)
            | Shape::Number(r, ..)
            | Shape::Mark(r) => r.1 += amount,
            Shape::ColorDot(_, y, ..) | Shape::Dot(_, y, _) => *y += amount,
        }
    }
}
