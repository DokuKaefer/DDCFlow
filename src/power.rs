//! Explicit one-panel requests. Never re-resolve a pending choice to a new device.
use super::*;
use commands::{Power, PowerCommand};

pub const ITEMS: [(PowerCommand, &str); 4] = [
    (PowerCommand::Set(Power::On), "powerTurnOn"),
    (PowerCommand::Set(Power::Standby), "powerStandby"),
    (PowerCommand::Set(Power::Off), "powerTurnOff"),
    (PowerCommand::Status, "powerStatus"),
];

pub struct Request {
    id: String,
    number: String,
    model: String,
    real: bool,
    index: usize,
    generation: u64,
    selector: Option<String>,
    command: PowerCommand,
    scroll: i32,
    pub label: String,
}

impl Request {
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn command(&self) -> PowerCommand {
        self.command
    }

    pub fn locate(&self, panels: &[ddc::Display], real: bool) -> Check<usize> {
        let d = panels.get(self.index).ok_or("monitorMissing")?;
        if real != self.real
            || self.id.is_empty()
            || d.blocked
            || d.id != self.id
            || d.model != self.model
            || d.number != self.number
            || panels.iter().filter(|m| m.id == self.id).count() != 1
        {
            return Err("monitorMissing");
        }
        Ok(self.index)
    }

    pub fn action(&self) -> &'static str {
        ITEMS
            .iter()
            .find(|(cmd, _)| *cmd == self.command)
            .unwrap()
            .1
    }

    pub fn darkens(&self) -> bool {
        matches!(self.command, PowerCommand::Set(Power::Standby | Power::Off))
    }

    pub fn warnings(&self, app: &App) -> Vec<&'static str> {
        let mut lines = vec![];
        if self.selector.is_some() {
            lines.push("powerExternalRequest");
        }
        if self.darkens() {
            // Unknown states cannot establish that a second screen will remain usable.
            if app.real
                || app.single
                || !app
                    .panels
                    .iter()
                    .any(|m| m.id != self.id && !m.blocked && m.power == Some(1))
            {
                lines.push("powerLast");
            }
            lines.push("powerRisk");
        }
        lines
    }
}

impl App {
    pub fn power_label(&self, index: usize) -> String {
        let d = &self.panels[index];
        format!("{} · {} · {}", d.number, self.name(index), d.model)
    }

    pub fn power_permission(&mut self, i: usize, external: bool, generation: u64) -> Check<()> {
        if self.page != Page::Settings
            || self.dialog.is_some()
            || self.jobs != 0
            || self.layout_dirty
            || self.power_generation != generation
            || self.read_only_start
            || self.locked_save
        {
            return Err("busyError");
        }
        let m = self.panels.get(i).ok_or("monitorMissing")?;
        if m.blocked || m.id.is_empty() || self.panels.iter().filter(|p| p.id == m.id).count() != 1
        {
            return Err("monitorMissing");
        }
        let mut cfg = self.cfg.clone();
        let d = cfg.devices.entry(m.id.clone()).or_default();
        if external {
            if !d.power {
                return Err("powerDisabled");
            }
            d.external_sleep = !d.external_sleep;
        } else {
            d.power = !d.power;
            d.external_sleep = false;
        }
        self.preference(cfg, true)
    }

    pub fn power_choices(&self) -> Vec<String> {
        let mut labels = ITEMS.map(|(_, key)| self.t(key).to_string()).to_vec();
        labels.push(self.t("powerSettings").into());
        labels
    }

    pub fn power_menu(&mut self) -> Check<()> {
        if self.page != Page::Home || self.dialog.is_some() || self.jobs != 0 {
            return Err("busyError");
        }
        let i = self.selected;
        let enabled = self
            .cfg
            .devices
            .get(&self.current().id)
            .is_some_and(|d| d.power)
            && self.can_write()
            && !self.read_only_start
            && !self.locked_save;
        let labels = self.power_choices();
        if let Some(choice) =
            dropdown::pick(self.hwnd, &labels, if enabled { &[] } else { &[0, 1, 2] })
        {
            if choice == ITEMS.len() {
                self.action(Act::ModeSettings)?;
                self.power_jump = Some(i);
                return Ok(());
            }
            self.request_power(i, ITEMS[choice].0, None)?;
        }
        Ok(())
    }

    pub fn request_power(
        &mut self,
        i: usize,
        command: PowerCommand,
        selector: Option<String>,
    ) -> Check<()> {
        let d = self.panels.get(i).ok_or("monitorMissing")?;
        let req = Request {
            id: d.id.clone(),
            number: d.number.clone(),
            model: d.model.clone(),
            index: i,
            real: self.real,
            selector,
            command,
            generation: self.power_generation,
            scroll: self.scroll,
            label: self.power_label(i),
        };
        self.check_power(&req)?;
        if req.darkens() || (req.selector.is_some() && command != PowerCommand::Status) {
            self.power_question = Some(req);
            self.dialog = Some(Dialog::Power);
            self.scroll = 0;
            self.notify("", false);
            Ok(())
        } else {
            self.send(engine::Job::Power(req))
        }
    }

    pub fn check_power(&self, req: &Request) -> Check<()> {
        if self.jobs != 0
            || self.monitor_mode.is_some()
            || self.layout_dirty
            || self.refreshing
            || self.dialog.is_some()
            || self.nav_dirty
            || self.power_generation != req.generation
            || self.identifying
            || popup::editing()
        {
            return Err("busyError");
        }
        let i = req.locate(&self.panels, self.real)?;
        let external = req.selector.is_some();
        if let Some(selector) = &req.selector {
            if commands::power_target(selector, &self.targets())? != i {
                return Err("cliMonitor");
            }
        } else if self.selected != i || self.page != Page::Home {
            return Err("monitorMissing");
        }
        if self.power_label(i) != req.label {
            return Err("monitorMissing");
        }
        if req.command == PowerCommand::Status {
            return Ok(());
        }
        if !self.can_write()
            || self.read_only_start
            || self.locked_save
            || (external && !self.can_automate())
        {
            return Err("realNotice");
        }
        let d = self
            .cfg
            .devices
            .get(req.id())
            .filter(|d| d.power)
            .ok_or("powerDisabled")?;
        if external && req.darkens() && !d.external_sleep {
            return Err("powerExternalDisabled");
        }
        Ok(())
    }

    pub fn finish_power(&mut self, accepted: bool) -> Check<()> {
        if self.dialog != Some(Dialog::Power) {
            return Err("invalidChange");
        }
        self.dialog = None;
        let req = self.power_question.take().ok_or("invalidChange")?;
        self.scroll = req.scroll;
        if accepted {
            self.send(engine::Job::Power(req))
        } else {
            Ok(())
        }
    }
}
