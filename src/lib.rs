//! Pure monitor logic. Only the worker owns a backend.
#![forbid(unsafe_code)]
use std::{sync::mpsc, thread, time::Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id(pub u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    DisplayPort,
    Hdmi,
    Port(u8),
}
use Source::*;
impl Source {
    pub fn from_code(n: u8) -> Self {
        match n {
            15 => DisplayPort,
            17 => Hdmi,
            _ => Self::Port(n),
        }
    }
    pub fn code(self) -> u8 {
        match self {
            DisplayPort => 15,
            Hdmi => 17,
            Self::Port(n) => n,
        }
    }
}
pub mod commands;
pub mod migration;
pub mod updates;
pub mod workspace;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    Normal,
    Temporary,
    Offline,
    Partial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Preserve screen proportions and translate the whole virtual desktop into the viewport.
pub fn fit(screens: &[Bounds], width: i32, height: i32) -> Vec<Bounds> {
    if screens.is_empty()
        || width <= 0
        || height <= 0
        || screens.iter().any(|r| r.width <= 0 || r.height <= 0)
    {
        return vec![];
    }
    let left = screens.iter().map(|r| r.x).min().unwrap() as f64;
    let top = screens.iter().map(|r| r.y).min().unwrap() as f64;
    let right = screens
        .iter()
        .map(|r| r.x as f64 + r.width as f64)
        .fold(f64::NEG_INFINITY, f64::max);
    let bottom = screens
        .iter()
        .map(|r| r.y as f64 + r.height as f64)
        .fold(f64::NEG_INFINITY, f64::max);
    let scale = (width as f64 / (right - left)).min(height as f64 / (bottom - top));
    let dx = (width as f64 - (right - left) * scale) / 2.;
    let dy = (height as f64 - (bottom - top) * scale) / 2.;
    screens
        .iter()
        .map(|r| Bounds {
            x: (dx + (r.x as f64 - left) * scale).round() as i32,
            y: (dy + (r.y as f64 - top) * scale).round() as i32,
            width: (r.width as f64 * scale).round() as i32,
            height: (r.height as f64 * scale).round() as i32,
        })
        .collect()
}

#[derive(Clone, Debug)]
pub struct Device {
    pub id: Id,
    pub bounds: Bounds,
    pub model_key: &'static str,
    pub source: Source,
    pub inputs: Vec<Source>,
    pub levels: [u8; 3],
    pub status: Scenario,
    pub attempts: u8,
}

pub fn demo() -> Vec<Device> {
    [
        (1, "model1", (0, 0, 2560, 1440), DisplayPort, [72, 58, 35]),
        (
            2,
            "model2",
            (320, -1080, 1920, 1080),
            DisplayPort,
            [60, 55, 20],
        ),
        (3, "model3", (-2240, 90, 2240, 1260), Hdmi, [66, 52, 40]),
        (
            4,
            "model4",
            (2560, 180, 1920, 1080),
            DisplayPort,
            [58, 60, 30],
        ),
    ]
    .into_iter()
    .map(
        |(n, model_key, (x, y, width, height), source, levels)| Device {
            id: Id(n),
            model_key,
            bounds: Bounds {
                x,
                y,
                width,
                height,
            },
            source,
            inputs: vec![DisplayPort, Hdmi],
            levels,
            status: Scenario::Normal,
            attempts: 1,
        },
    )
    .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Unreachable,
    Unknown,
    Invalid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    Input(Source),
    Level(usize, u8),
}

/// A future hardware backend must resolve identities independently of display order.
/// Configure synthetic faults outside the hardware interface.
pub trait Backend: Send + 'static {
    fn read(&mut self, id: Id) -> Result<Device, Fault>;
    fn write(&mut self, id: Id, setting: Setting) -> Result<(), Fault>;
}

pub struct Simulator {
    monitors: Vec<Device>,
    temporary: Option<Id>,
}

impl Simulator {
    pub fn new(monitors: Vec<Device>) -> Self {
        Self {
            monitors,
            temporary: None,
        }
    }
    pub fn simulate(&mut self, id: Id, scenario: Scenario) {
        self.temporary = (scenario == Scenario::Temporary).then_some(id);
        if let Some(device) = self.monitors.iter_mut().find(|d| d.id == id) {
            device.status = if scenario == Scenario::Temporary {
                Scenario::Normal
            } else {
                scenario
            };
        }
    }
}

impl Backend for Simulator {
    fn read(&mut self, id: Id) -> Result<Device, Fault> {
        if self.temporary == Some(id) {
            self.temporary = None;
            return Err(Fault::Unreachable);
        }
        let mut d = self
            .monitors
            .iter()
            .find(|d| d.id == id)
            .ok_or(Fault::Unknown)?
            .clone();
        match d.status {
            Scenario::Offline => return Err(Fault::Unreachable),
            Scenario::Partial => d.inputs = vec![d.source],
            _ => {}
        }
        Ok(d)
    }
    fn write(&mut self, id: Id, setting: Setting) -> Result<(), Fault> {
        let d = self
            .monitors
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(Fault::Unknown)?;
        if d.status == Scenario::Offline {
            return Err(Fault::Unreachable);
        }
        match setting {
            Setting::Input(input) if d.inputs.contains(&input) => d.source = input,
            Setting::Level(i, v) if i < 3 && v <= 100 => d.levels[i] = v,
            _ => return Err(Fault::Invalid),
        }
        Ok(())
    }
}

pub fn poll<B: Backend>(backend: &mut B, cached: &mut Device, mut pause: impl FnMut(Duration)) {
    for attempt in 1..=3 {
        cached.attempts = attempt;
        match backend.read(cached.id) {
            Ok(mut fresh) if fresh.id == cached.id => {
                fresh.attempts = attempt;
                if fresh.status == Scenario::Partial {
                    for &input in &cached.inputs {
                        if !fresh.inputs.contains(&input) {
                            fresh.inputs.push(input);
                        }
                    }
                } else if attempt > 1 {
                    fresh.status = Scenario::Temporary
                }
                *cached = fresh;
                return;
            }
            Err(Fault::Unreachable) if attempt < 3 => {
                pause(Duration::from_millis(60 * attempt as u64))
            }
            _ => {
                cached.status = Scenario::Offline;
                return;
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum Request {
    Read(Id, Option<Scenario>),
    Change(Vec<(Id, Setting)>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Adjusted,
    Read(Id),
    Changed(usize),
    Failed(Id, Fault),
}

pub struct Snapshot {
    pub devices: Vec<Device>,
    pub outcome: Outcome,
}

fn apply<B: Backend>(
    backend: &mut B,
    devices: &mut [Device],
    changes: &[(Id, Setting)],
) -> Outcome {
    // Resolve the complete plan before the first write. Never retry a write.
    for (index, &(id, setting)) in changes.iter().enumerate() {
        let Some(d) = devices.iter().find(|d| d.id == id) else {
            return Outcome::Failed(id, Fault::Unknown);
        };
        if d.status == Scenario::Offline {
            return Outcome::Failed(id, Fault::Unreachable);
        }
        let valid = match setting {
            Setting::Input(input) => d.inputs.contains(&input),
            Setting::Level(i, v) => i < 3 && v <= 100,
        };
        if !valid
            || changes[..index].iter().any(|item| item.0 == id)
            || devices.iter().filter(|d| d.id == id).count() != 1
        {
            return Outcome::Failed(id, Fault::Invalid);
        }
    }
    for &(id, setting) in changes {
        if let Err(fault) = backend.write(id, setting) {
            return Outcome::Failed(id, fault);
        }
        let d = devices.iter_mut().find(|d| d.id == id).unwrap();
        match setting {
            Setting::Input(s) => d.source = s,
            Setting::Level(i, v) => d.levels[i] = v,
        }
    }
    if matches!(changes, [(_, Setting::Level(..))]) {
        Outcome::Adjusted
    } else {
        Outcome::Changed(changes.len())
    }
}

/// A single queue serializes reads, retry delays and complete profile changes.
pub fn worker<B: Backend>(
    mut backend: B,
    mut devices: Vec<Device>,
    simulate: impl Fn(&mut B, Id, Scenario) + Send + 'static,
    notify: impl Fn() + Send + 'static,
) -> (mpsc::Sender<Request>, mpsc::Receiver<Snapshot>) {
    let (send, requests) = mpsc::channel();
    let (responses, receive) = mpsc::channel();
    thread::spawn(move || {
        for request in requests {
            let outcome = match request {
                Request::Read(id, mode) => {
                    if let Some(s) = mode {
                        simulate(&mut backend, id, s);
                    }
                    if let Some(d) = devices.iter_mut().find(|d| d.id == id) {
                        poll(&mut backend, d, thread::sleep);
                        Outcome::Read(id)
                    } else {
                        Outcome::Failed(id, Fault::Unknown)
                    }
                }
                Request::Change(changes) => apply(&mut backend, &mut devices, &changes),
            };
            if responses
                .send(Snapshot {
                    devices: devices.clone(),
                    outcome,
                })
                .is_err()
            {
                break;
            }
            notify();
        }
    });
    (send, receive)
}

pub struct Overview {
    pub devices: Vec<Device>,
    pub selected: Id,
    pub pending: Source,
    pub single: bool,
    pub skip_four: bool,
}

impl Default for Overview {
    fn default() -> Self {
        let devices = demo();
        Self {
            selected: devices[0].id,
            pending: devices[0].source,
            devices,
            single: false,
            skip_four: false,
        }
    }
}
impl Overview {
    pub fn current(&self) -> &Device {
        self.devices.iter().find(|d| d.id == self.selected).unwrap()
    }
    pub fn visible(&self) -> impl Iterator<Item = &Device> {
        self.devices
            .iter()
            .filter(|d| !self.single || self.selected == d.id)
    }
    pub fn select(&mut self, id: Id) {
        let found = self.visible().find(|d| d.id == id).cloned();
        if let Some(d) = found {
            self.selected = id;
            self.pending = d.source;
        }
    }
    pub fn profile(&self, input: Source) -> Request {
        Request::Change(
            self.visible()
                .filter(|d| !(self.skip_four && d.id == Id(4)))
                .map(|d| (d.id, Setting::Input(input)))
                .collect(),
        )
    }
    pub fn switch(&self) -> Option<Request> {
        let d = self.current();
        (d.status != Scenario::Offline
            && d.source != self.pending
            && d.inputs.contains(&self.pending))
        .then(|| Request::Change(vec![(d.id, Setting::Input(self.pending))]))
    }
}

#[cfg(test)]
mod tests;
