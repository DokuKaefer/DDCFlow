//! Single owner for both physical and simulated sessions. No diagnostics go to disk.
use crate::{batch::BATCH, ddc};
use monitor_core::{
    commands::{Update, restriction},
    *,
};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
};
pub type Values = BTreeMap<u8, Option<(u32, u32)>>;
pub enum Job {
    CheckLayout,
    Scan(bool),
    Startup(Vec<String>),
    Apply(Vec<Update>),
    Power(crate::power::Request),
    Adjust(Vec<String>, usize, i16, Option<[u8; 2]>),
    Sync {
        source: String,
        targets: Vec<String>,
        group: String,
        restart: bool,
    },
    Inspect(String, Option<u8>),
    Test(String, Scenario),
}
impl Job {
    pub fn startup(cfg: &workspace::Config) -> Self {
        Self::Startup(
            cfg.devices
                .iter()
                .filter(|(_, device)| !device.ports.is_empty())
                .map(|(id, _)| id.clone())
                .collect(),
        )
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReadStage {
    Basics,
    Features,
    Values(usize),
}
#[derive(Default, Clone)]
pub struct Diagnostics {
    pub id: String,
    pub codes: Vec<u8>,
    pub values: Values,
    pub errors: BTreeMap<u8, u32>,
    pub batch: bool,
    pub stopped: bool,
}
pub struct Delta {
    pub id: String,
    pub field: usize,
    pub before: Option<u8>,
    pub after: u8,
}

pub enum Reply {
    Changes(Vec<Delta>),
    Panels(Vec<ddc::Display>),
    LayoutChanged,
    FindingPorts,
    ScanFailed,
    Adjusted(bool),
    Synced(String, workspace::Check<Option<bool>>),
    Feedback(String, Option<ddc::DdcFailure>),
    Report(Diagnostics),
    Progress(Diagnostics, ReadStage),
    Notice(&'static str),
}
pub const BASICS: [u8; 4] = [0x10, 0x12, 0x60, 0x62];
impl Diagnostics {
    // The preview and the worker must agree on exactly which reported
    // features are safe to include, even if a monitor repeats codes.
    pub fn additional_codes(&self) -> Vec<u8> {
        let mut extra = vec![];
        for n in [0xc0, 0xae, 0xc9, 0xdf]
            .into_iter()
            .chain(self.codes.iter().copied())
        {
            if !BASICS.contains(&n)
                && self.codes.contains(&n)
                && BATCH.contains(&n)
                && restriction(n).is_none()
                && !extra.contains(&n)
            {
                extra.push(n);
            }
        }
        extra
    }
}
fn inspect_values(
    info: &mut Diagnostics,
    code: Option<u8>,
    features: impl FnOnce() -> Vec<u8>,
    mut read: impl FnMut(u8) -> Result<(u32, u32), u32>,
    mut progress: impl FnMut(&Diagnostics, ReadStage) -> bool,
) -> workspace::Check<()> {
    if let Some(n) = code {
        if let Some(reason) = restriction(n) {
            return Err(reason);
        }
        info.record(n, read(n));
        return Ok(());
    }
    info.batch = true;
    // Publish the basics before the potentially slow capabilities request.
    // The total is only known once the monitor has returned its feature list.
    for n in BASICS {
        if !progress(info, ReadStage::Basics) {
            return Err("batchStopped");
        }
        info.record(n, read(n));
    }
    if !progress(info, ReadStage::Features) {
        return Err("batchStopped");
    }
    info.codes = features();
    let extra = info.additional_codes();
    let total = BASICS.len() + extra.len();
    for n in extra {
        if !progress(info, ReadStage::Values(total)) {
            return Err("batchStopped");
        }
        info.record(n, read(n));
    }
    Ok(())
}
pub fn levels(m: &ddc::Display) -> [Option<u8>; 3] {
    [m.brightness, m.contrast, m.volume]
}
// Check the entire batch before asking or sending. A display number or
// a matching model name must never substitute for the saved key.
pub fn validate_targets(panels: &[ddc::Display], ops: &[Update]) -> workspace::Check<()> {
    if ops.is_empty() {
        return Err("monitorMissing");
    }
    for (i, op) in ops.iter().enumerate() {
        let mut matches = panels.iter().filter(|d| d.id == op.id);
        let d = matches.next().ok_or("monitorMissing")?;
        if d.blocked || op.id.is_empty() || matches.next().is_some() {
            return Err("monitorMissing");
        }
        if op.input == Some(0)
            || op.levels.iter().flatten().any(|v| *v > 100)
            || (op.input.is_none() && op.levels.iter().all(Option::is_none))
            || ops[..i].iter().any(|prev| prev.id == op.id)
        {
            return Err("invalidChange");
        }
        if op
            .levels
            .iter()
            .zip(levels(d))
            .any(|(want, have)| want.is_some() && have.is_none())
        {
            return Err("cliControl");
        }
    }
    Ok(())
}
pub fn demo() -> Vec<ddc::Display> {
    let models = ["Nova 27Q", "Vela 24", "Atlas 25", "Luma 24"];
    let mut panels = Vec::new();
    for (i, (x, y)) in [(0, 0), (0, -1440), (-2560, 0), (2560, 0)]
        .into_iter()
        .enumerate()
    {
        panels.push(ddc::Display {
            id: format!("demo-{}", i + 1),
            power: Some(1),
            number: (i + 1).to_string(),
            model: models[i].into(),
            x,
            y,
            width: 2560,
            height: 1440,
            input: Some(if i == 3 { 17 } else { 15 }),
            ports: vec![15, 17, 18],
            brightness: Some([56, 65, 58, 50][i]),
            contrast: Some([60, 55, 50, 62][i]),
            volume: Some([50, 20, 45, 38][i]),
            ..Default::default()
        });
    }
    panels
}
use monitor_core::migration::private_key;
struct Session {
    real: bool,
    panels: Vec<ddc::Display>,
    keys: BTreeMap<String, String>,
    layout: String,
    failures: BTreeMap<String, Scenario>,
    feedback: Vec<(String, Option<ddc::DdcFailure>)>,
    changes: Vec<Delta>,
    last_sync: Option<(String, Vec<String>, u8, usize)>,
}
impl Session {
    fn new() -> Self {
        Self {
            real: false,
            panels: demo(),
            keys: BTreeMap::new(),
            layout: String::new(),
            failures: BTreeMap::new(),
            feedback: vec![],
            changes: vec![],
            last_sync: None,
        }
    }
    fn scan(
        &mut self,
        real: bool,
        known: &[String],
        finding_ports: impl FnOnce(),
    ) -> Result<(), &'static str> {
        if !real {
            if self.real {
                *self = Self::new();
            }
            return Ok(());
        }
        let before = ddc::layout_key();
        let mut list = ddc::scan_cached(known, finding_ports).map_err(|_| "scanFailed")?;
        if before != ddc::layout_key() || list.is_empty() {
            return Err("scanFailed");
        }
        let mut keys = BTreeMap::new();
        for m in &mut list {
            let id = private_key(&m.id);
            if keys
                .insert(id.clone(), std::mem::replace(&mut m.id, id))
                .is_some()
            {
                return Err("duplicateMonitor");
            }
        }
        if self.layout != before || self.keys != keys {
            self.last_sync = None;
        }
        self.keys = keys;
        self.layout = before;
        self.panels = list;
        self.real = true;
        Ok(())
    }
    fn key(&self, id: &str) -> Result<String, &'static str> {
        if !self.panels.iter().any(|d| d.id == id && !d.blocked)
            || self.failures.get(id) == Some(&Scenario::Offline)
        {
            return Err("monitorMissing");
        }
        if !self.real {
            return Ok(id.to_string());
        }
        self.keys.get(id).cloned().ok_or("monitorMissing")
    }
    fn power(&mut self, request: &crate::power::Request) -> workspace::Check<&'static str> {
        let id = request.id();
        let key = self.key(id)?;
        let index = request.locate(&self.panels, self.real)?;
        let result = if self.real {
            ddc::power(&key, &self.panels, &self.layout, request.command())
        } else {
            let state = std::cell::Cell::new(self.panels[index].power);
            let partial = self.failures.get(id) == Some(&Scenario::Partial);
            ddc::power_transaction(
                request.command(),
                || state.get(),
                |_| !partial,
                || true,
                |target| {
                    // The fourth sample loses its DDC link when switched off.
                    state.set(if index == 3 && target == commands::Power::Off {
                        None
                    } else {
                        Some(target as u32)
                    });
                    true
                },
            )
        };
        let panel = &mut self.panels[index];
        if self.real || result.is_ok() {
            panel.power = result.ok().and_then(ddc::PowerResult::reading);
        }
        if !self.real && result == Ok(ddc::PowerResult::SentUnreachable) {
            self.failures.insert(id.to_string(), Scenario::Offline);
            panel.blocked = true;
        }
        result.map(ddc::PowerResult::message)
    }
    fn change(&mut self, ops: Vec<Update>) -> Result<(), &'static str> {
        validate_targets(&self.panels, &ops)?;
        let mut batch = vec![];
        for item in &ops {
            let id = self.key(&item.id)?;
            let [brightness, contrast, volume] = item.levels;
            if batch.iter().any(|c: &ddc::Change| c.id == id) {
                return Err("invalidChange");
            }
            batch.push(ddc::Change {
                id,
                input: item.input,
                brightness,
                contrast,
                volume,
            });
        }
        if self.real {
            if self.layout != ddc::layout_key() {
                return Err("monitorMissing");
            }
            let out = ddc::apply(batch).map_err(|_| "writeFailed")?;
            return self.accept_results(&ops, out);
        }
        for op in &ops {
            self.accept(op, None)
        }
        Ok(())
    }
    fn accept_results(&mut self, ops: &[Update], out: Vec<ddc::Outcome>) -> workspace::Check<()> {
        let mut failed = out.len() != ops.len();
        let mut applied = false;
        for result in out {
            if let Some(item) = ops
                .iter()
                .find(|c| self.keys.get(&c.id) == Some(&result.id))
            {
                failed |= result.error.is_some();
                applied |=
                    result.error.is_none() || result.levels.iter().flatten().any(|(a, b)| a != b);
                let accepted = Update {
                    id: item.id.clone(),
                    input: if result.error.is_none() {
                        item.input
                    } else {
                        None
                    },
                    levels: result.levels.map(|v| v.map(|(_, after)| after)),
                };
                let previous = result.levels.map(|v| v.map(|(before, _)| before));
                self.accept(&accepted, Some(previous));
                self.feedback.push((item.id.clone(), result.error));
            } else {
                failed = true;
            }
        }
        if !failed {
            Ok(())
        } else if applied {
            Err("profilePartial")
        } else {
            Err("writeFailed")
        }
    }
    fn accept(&mut self, item: &Update, previous: Option<[Option<u8>; 3]>) {
        if let Some(m) = self.panels.iter_mut().find(|d| d.id == item.id) {
            if let Some(input) = item.input {
                m.input = Some(u32::from(input));
                m.input_requested = self.real;
            }
            // Only successful writes reach accept. A scan or a diagnostic
            // read can update the panel cache without creating a change.
            let old = previous.unwrap_or_else(|| levels(m));
            for (field, (before, after)) in old.into_iter().zip(item.levels).enumerate() {
                if let Some(after) = after
                    && before != Some(after)
                {
                    self.changes.push(Delta {
                        id: m.id.clone(),
                        field,
                        before,
                        after,
                    });
                }
            }
            m.brightness = item.levels[0].or(m.brightness);
            m.contrast = item.levels[1].or(m.contrast);
            m.volume = item.levels[2].or(m.volume);
        }
    }
    fn adjust(
        &mut self,
        ids: Vec<String>,
        index: usize,
        delta: i16,
        toggle: Option<[u8; 2]>,
    ) -> Result<(), &'static str> {
        let mapped = ids
            .iter()
            .map(|id| self.key(id))
            .collect::<Result<Vec<_>, _>>()?;
        if self.real {
            let field = match index {
                0 => ddc::Control::Brightness,
                1 => ddc::Control::Contrast,
                _ => ddc::Control::Volume,
            };
            let values = ddc::adjust(ddc::Adjustment {
                ids: mapped,
                field,
                delta,
                toggle,
                layout: self.layout.clone(),
            })
            .map_err(|_| "writeFailed")?;
            let mut failed = false;
            for v in values {
                if let Some(m) = self
                    .panels
                    .iter_mut()
                    .find(|m| self.keys.get(&m.id) == Some(&v.id))
                {
                    let slot = [&mut m.brightness, &mut m.contrast, &mut m.volume];
                    match v.value {
                        Ok((before, n)) => {
                            if before != n {
                                self.changes.push(Delta {
                                    id: m.id.clone(),
                                    field: index,
                                    before: Some(before),
                                    after: n,
                                });
                            }
                            *slot[index] = Some(n);
                            self.feedback.push((m.id.clone(), None));
                        }
                        Err(e) => {
                            failed = true;
                            self.feedback.push((m.id.clone(), Some(e)));
                        }
                    }
                }
            }
            if failed { Err("writeFailed") } else { Ok(()) }
        } else {
            let mut ops = vec![];
            for id in ids {
                let m = self
                    .panels
                    .iter()
                    .find(|m| m.id == id)
                    .ok_or("missingTarget")?;
                let n = levels(m)[index].ok_or("unavailable")?;
                let mut item = Update {
                    id,
                    ..Default::default()
                };
                item.levels[index] = Some(if let Some([a, b]) = toggle {
                    if n.abs_diff(a) < n.abs_diff(b) { b } else { a }
                } else {
                    (n as i16 + delta).clamp(0, 100) as u8
                });
                ops.push(item);
            }
            self.change(ops)
        }
    }
    fn synchronize(
        &mut self,
        source: String,
        targets: Vec<String>,
    ) -> workspace::Check<Option<bool>> {
        self.key(&source)?;
        if self.real {
            if self.layout != ddc::layout_key() {
                return Err("monitorMissing");
            }
            let sample = ddc::scan_brightness().map_err(|_| "readError")?;
            if self.layout != ddc::layout_key() {
                return Err("monitorMissing");
            }
            for m in &mut self.panels {
                if m.id == source || targets.contains(&m.id) {
                    m.brightness = sample
                        .iter()
                        .find(|p| !p.blocked && self.keys.get(&m.id) == Some(&p.id))
                        .and_then(|p| p.brightness);
                }
            }
        }
        let value = self
            .panels
            .iter()
            .find(|m| m.id == source)
            .and_then(|m| m.brightness)
            .ok_or("readError")?;
        let expected = targets.iter().filter(|id| **id != source).count();
        let count = self
            .panels
            .iter()
            .filter(|m| {
                m.id != source && !m.blocked && m.brightness.is_some() && targets.contains(&m.id)
            })
            .count();
        if count == 0 {
            self.last_sync = None;
            return Err("monitorMissing");
        }
        let state = (source.clone(), targets.clone(), value, count);
        // A manual adjustment on a follower lasts until the source changes again.
        if self.last_sync.as_ref() == Some(&state) {
            return Ok(None);
        }
        let changes: Vec<_> = self
            .panels
            .iter()
            .filter(|m| {
                m.id != source
                    && !m.blocked
                    && targets.contains(&m.id)
                    && m.brightness.is_some_and(|b| b != value)
            })
            .map(|m| Update {
                id: m.id.clone(),
                levels: [Some(value), None, None],
                ..Default::default()
            })
            .collect();
        let changed = !changes.is_empty();
        if changed {
            self.change(changes)?;
        }
        self.last_sync = Some(state);
        Ok(changed.then_some(count < expected))
    }
    fn refresh_values(&mut self, report: &Diagnostics) {
        if let Some(d) = self.panels.iter_mut().find(|p| p.id == report.id) {
            if let Some(value) = report.values.get(&0xd6) {
                d.power = value.map(|(v, _)| v);
            }
            if let Some(Some((v @ 1..=255, _))) = report.values.get(&0x60) {
                d.input = Some(*v);
                d.input_requested = false;
            }
            for (code, slot) in [
                (0x10, &mut d.brightness),
                (0x12, &mut d.contrast),
                (0x62, &mut d.volume),
            ] {
                if let Some(Some((v, max @ 1..=65535))) = report.values.get(&code)
                    && v <= max
                {
                    *slot = Some(((v * 100 + max / 2) / max) as u8);
                }
            }
        }
    }
    fn inspect(
        &self,
        id: String,
        code: Option<u8>,
        mut progress: impl FnMut(&Diagnostics, ReadStage) -> bool,
    ) -> Result<Diagnostics, &'static str> {
        let key = self.key(&id)?;
        if let Some(reason) = code.and_then(restriction) {
            return Err(reason);
        }
        let mut info = Diagnostics {
            id: id.clone(),
            ..Default::default()
        };
        if self.real {
            if self.layout != ddc::layout_key() {
                return Err("monitorMissing");
            }
            let reader = ddc::Reader::open(&key).map_err(|_| "readError")?;
            inspect_values(
                &mut info,
                code,
                || reader.features(),
                |n| reader.read(n),
                &mut progress,
            )?;
            if self.layout != ddc::layout_key() {
                return Err("monitorMissing");
            }
        } else {
            let d = self
                .panels
                .iter()
                .find(|d| d.id == id)
                .ok_or("missingTarget")?;
            let samples: &[(u8, Option<u32>, u32)] = &[
                (16, d.brightness.map(u32::from), 100),
                (18, d.contrast.map(u32::from), 100),
                (96, d.input, 255),
                (98, d.volume.map(u32::from), 100),
                (172, Some(23464), 1),
                (174, Some(5990), 0),
                (192, Some(1234), 0),
                (201, Some(260), 0),
                (223, Some(514), 0),
                (214, d.power, 5),
                (182, Some(3), 7),
                (204, Some(2), 12),
                (2, Some(1), 2),
                (11, Some(50), 100),
                (12, Some(50), 100),
                (20, Some(5), 12),
                (22, Some(70), 100),
                (24, Some(75), 100),
                (26, Some(60), 100),
            ];
            inspect_values(
                &mut info,
                code,
                || {
                    let mut codes: Vec<_> =
                        samples.iter().map(|&(n, ..)| n).chain([4, 5, 8]).collect();
                    codes.sort_unstable();
                    codes
                },
                |n| {
                    samples
                        .iter()
                        .find(|entry| entry.0 == n)
                        .and_then(|&(_, v, m)| v.map(|value| (value, m)))
                        .ok_or(31)
                },
                &mut progress,
            )?;
        }
        Ok(info)
    }
    fn test(&mut self, id: String, scenario: Scenario) -> Result<&'static str, &'static str> {
        if self.real {
            return Err("invalidChange");
        }
        let m = self
            .panels
            .iter_mut()
            .find(|m| m.id == id)
            .ok_or("notFound")?;
        let mut d = monitor_core::demo().remove(m.number.parse::<usize>().unwrap() - 1);
        let mut simulator = Simulator::new(vec![d.clone()]);
        simulator.simulate(d.id, scenario);
        poll(&mut simulator, &mut d, thread::sleep);
        self.feedback.push((
            id.clone(),
            (d.status == Scenario::Offline).then_some(ddc::DdcFailure::Read {
                code: 16,
                attempts: 3,
                reason: ddc::ReadFailure::System { windows: 31 },
            }),
        ));
        self.failures.insert(id, d.status);
        m.blocked = d.status == Scenario::Offline;
        m.power = (!m.blocked).then_some(1);
        m.ports = if d.status == Scenario::Partial {
            vec![m.input.unwrap_or(15) as u8]
        } else {
            vec![15, 17, 18]
        };
        Ok(match d.status {
            Scenario::Normal => "ready",
            Scenario::Temporary => "retry",
            Scenario::Offline => "failedRead",
            Scenario::Partial => "incomplete",
        })
    }
}

pub struct Worker {
    pub stop: Arc<AtomicBool>,
    pub send: mpsc::Sender<Job>,
    pub receive: mpsc::Receiver<Reply>,
}
impl Worker {
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        let (send, jobs) = mpsc::channel();
        let (results, receive) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let cancelled = stop.clone();
        thread::spawn(move || {
            let mut session = Session::new();
            for job in jobs {
                let adjusting = matches!(job, Job::Adjust(..));
                let scanning = matches!(job, Job::Scan(_) | Job::Startup(_));
                let finding_ports = || {
                    let _ = results.send(Reply::FindingPorts);
                    wake();
                };
                let status = match job {
                    Job::CheckLayout => {
                        // Comparing Windows paths doesn't open physical monitors.
                        if session.real && session.layout != ddc::layout_key() {
                            if results.send(Reply::LayoutChanged).is_err() {
                                break;
                            }
                            wake();
                        }
                        continue;
                    }
                    Job::Scan(real) => session.scan(real, &[], finding_ports).map(|_| ""),
                    Job::Startup(ids) => session.scan(true, &ids, finding_ports).map(|_| ""),
                    Job::Power(request) => session.power(&request),
                    Job::Apply(ops) => session.change(ops).map(|_| "sent"),
                    Job::Adjust(ids, i, d, t) => session.adjust(ids, i, d, t).map(|_| ""),
                    Job::Sync {
                        source,
                        targets,
                        group,
                        restart,
                    } => {
                        if restart {
                            session.last_sync = None;
                        }
                        let result = session.synchronize(source, targets);
                        if result.is_err() {
                            session.last_sync = None;
                        }
                        let _ = results.send(Reply::Synced(group, result));
                        result.map(|_| "")
                    }
                    Job::Inspect(_, None) if cancelled.load(Ordering::Acquire) => {
                        Err("batchStopped")
                    }
                    Job::Inspect(id, n) => session
                        .inspect(id, n, |data, stage| {
                            if results.send(Reply::Progress(data.clone(), stage)).is_err() {
                                return false;
                            }
                            wake();
                            !cancelled.load(Ordering::Acquire)
                        })
                        .map(|report| {
                            if session.real {
                                session.refresh_values(&report)
                            }
                            let _ = results.send(Reply::Report(report));
                            ""
                        }),
                    Job::Test(id, s) => session.test(id, s),
                };
                let reply = if scanning && status.is_err() {
                    Reply::ScanFailed
                } else {
                    Reply::Panels(session.panels.clone())
                };
                if results.send(reply).is_err() {
                    break;
                }
                for (id, result) in session.feedback.drain(..) {
                    let _ = results.send(Reply::Feedback(id, result));
                }
                if !session.changes.is_empty() {
                    let _ = results.send(Reply::Changes(std::mem::take(&mut session.changes)));
                }
                if adjusting {
                    let _ = results.send(Reply::Adjusted(status.is_ok()));
                }
                let _ = results.send(Reply::Notice(status.unwrap_or_else(|e| e)));
                wake();
            }
        });
        Self {
            stop,
            send,
            receive,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_batch_changes_only_confirmed_fields_and_reports_failure() {
        let mut s = Session::new();
        let ops = vec![
            Update {
                id: "demo-1".into(),
                input: Some(17),
                levels: [Some(0), Some(25), None],
            },
            Update {
                id: "demo-2".into(),
                input: None,
                levels: [None, None, Some(100)],
            },
        ];
        for op in &ops {
            s.keys.insert(op.id.clone(), op.id.clone());
        }
        let outcomes = vec![
            ddc::Outcome {
                id: ops[0].id.clone(),
                levels: [Some((56, 0)), None, None],
                error: Some(ddc::DdcFailure::Write {
                    code: 0x12,
                    windows: 31,
                }),
            },
            ddc::Outcome {
                id: ops[1].id.clone(),
                levels: [None, None, Some((20, 100))],
                error: None,
            },
        ];
        assert_eq!(s.accept_results(&ops, outcomes), Err("profilePartial"));
        assert_eq!(s.changes.len(), 2);
        assert_eq!(s.panels[0].input, Some(15));
        assert_eq!(levels(&s.panels[0]), [Some(0), Some(60), Some(50)]);
        assert_eq!(s.panels[1].volume, Some(100));
        assert!(s.feedback[0].1.is_some() && s.feedback[1].1.is_none());
    }
    #[test]
    fn input_needs_a_successful_readback_before_becoming_active() {
        let mut s = Session::new();
        // Exercise the state update alone, without a hardware job.
        s.real = true;
        let id = s.panels[0].id.clone();
        s.accept(
            &Update {
                id: id.clone(),
                input: Some(17),
                ..Default::default()
            },
            None,
        );
        assert!(s.panels[0].input_requested);
        s.accept(
            &Update {
                id: id.clone(),
                levels: [Some(75), None, None],
                ..Default::default()
            },
            None,
        );
        let mut info = Diagnostics {
            id,
            ..Default::default()
        };
        info.record(96, Err(31));
        s.refresh_values(&info);
        assert!(s.panels[0].input_requested);
        info.record(96, Ok((15, 255)));
        s.refresh_values(&info);
        assert!(!s.panels[0].input_requested);
        assert_eq!(s.panels[0].input, Some(15));
    }
    #[test]
    fn inspect_updates_supported_readings_only() {
        let mut s = Session::new();
        let initial = s.panels[0].clone();
        let d = Diagnostics {
            id: initial.id,
            values: [
                (16, Some((5, 20))),
                (18, Some((30, 0))),
                (98, None),
                (96, Some((17, 255))),
            ]
            .into(),
            ..Default::default()
        };
        s.refresh_values(&d);
        assert_eq!(s.panels[0].brightness, Some(25));
        assert_eq!(s.panels[0].contrast, initial.contrast);
        assert_eq!(s.panels[0].volume, initial.volume);
        assert_eq!(s.panels[0].input, Some(17));
    }
    #[test]
    fn no_partial_change_if_missing() {
        let mut s = Session::new();
        let plan = vec![
            Update {
                id: "demo-1".into(),
                input: Some(17),
                ..Default::default()
            },
            Update {
                id: "gone".into(),
                input: Some(15),
                ..Default::default()
            },
        ];
        assert!(s.change(plan).is_err());
        assert_eq!(s.panels[0].input, Some(15));
    }
    #[test]
    fn sync_only_brightness_on_selected_followers() {
        let mut s = Session::new();
        let other = s.panels[1].contrast;
        s.synchronize("demo-1".into(), vec!["demo-1".into(), "demo-2".into()])
            .unwrap();
        assert_eq!(s.panels[1].brightness, Some(56));
        assert_eq!(s.panels[1].contrast, other);
        assert_eq!(s.panels[2].brightness, Some(58));
        s.panels[1].brightness = Some(34);
        let pair = || vec!["demo-1".into(), "demo-2".into()];
        assert_eq!(s.synchronize("demo-1".into(), pair()), Ok(None));
        assert_eq!(s.panels[1].brightness, Some(34));
        s.panels[0].brightness = Some(82);
        s.synchronize("demo-1".into(), pair()).unwrap();
        assert_eq!(s.panels[1].brightness, Some(82));
        assert_eq!(s.synchronize("gone".into(), vec![]), Err("monitorMissing"));
    }
    #[test]
    fn manual_vcp_and_batch() {
        let s = Session::new();
        let id = "demo-1".to_string();
        assert!(s.inspect(id.clone(), Some(4), |_, _| true).is_err());
        let data = s.inspect(id, None, |_, _| true).unwrap();
        assert_eq!(data.values[&192], Some((1234, 0)));
        assert!(!data.values.contains_key(&4));
    }
}

#[test]
fn batch_limits_requests_and_checks_cancellation_before_every_read() {
    let run = |stop_after: usize| {
        let mut info = Diagnostics::default();
        let mut requests = vec![];
        let result = inspect_values(
            &mut info,
            None,
            || {
                vec![
                    0x10, 0x02, 0xc0, 0x52, 0xc0, 0x04, 0x73, 0xde, 0xff, 0x03, 0xae,
                ]
            },
            |code| {
                requests.push(code);
                if code == 0x12 { Err(31) } else { Ok((1, 100)) }
            },
            |snapshot, stage| {
                assert_eq!(
                    stage,
                    match snapshot.values.len() {
                        0..=3 => ReadStage::Basics,
                        4 if snapshot.codes.is_empty() => ReadStage::Features,
                        _ => ReadStage::Values(7),
                    }
                );
                snapshot.values.len() < stop_after
            },
        );
        (requests, info, result)
    };
    let expected = [0x10, 0x12, 0x60, 0x62, 0xc0, 0xae, 0x02];
    for index in 0..=expected.len() {
        let (actual, info, status) = run(index);
        assert_eq!(actual, &expected[..index]);
        assert_eq!(info.values.len(), index);
        assert_eq!(
            status,
            if index < expected.len() {
                Err("batchStopped")
            } else {
                Ok(())
            }
        );
        if index >= 2 {
            assert_eq!(info.errors[&0x12], 31);
        }
    }
    let mut info = Diagnostics::default();
    assert_eq!(
        inspect_values(
            &mut info,
            Some(0x04),
            || panic!(),
            |_| panic!(),
            |_, _| panic!()
        ),
        Err("vcpWriteOnly")
    );
}

#[test]
fn basics_reach_the_ui_before_discovery_and_are_never_read_twice() {
    let mut info = Diagnostics::default();
    let operations = std::cell::RefCell::new(Vec::new());
    inspect_values(
        &mut info,
        None,
        || {
            operations.borrow_mut().push("features".into());
            vec![0x10, 0x12, 0x60, 0x62, 0xc0, 0xc0, 4]
        },
        |code| {
            operations.borrow_mut().push(format!("{code:02X}"));
            Ok((1, 100))
        },
        |info, stage| {
            if stage == ReadStage::Features {
                assert_eq!(info.values.len(), 4);
                assert!(info.codes.is_empty());
                operations.borrow_mut().push("shown".into());
            }
            true
        },
    )
    .unwrap();
    assert_eq!(
        operations.into_inner(),
        ["10", "12", "60", "62", "shown", "features", "C0"]
    );
    assert_eq!(info.values.len(), 5);
    assert!(info.batch);
}

#[test]
fn single_value_skips_discovery_and_batch_progress() {
    let mut info = Diagnostics::default();
    inspect_values(
        &mut info,
        Some(0x60),
        || panic!(),
        |n| {
            assert_eq!(n, 0x60);
            Ok((15, 255))
        },
        |_, _| panic!(),
    )
    .unwrap();
    assert_eq!(info.values.len(), 1);
    assert!(!info.batch);
}

#[test]
fn cancellation_during_discovery_skips_all_additional_transactions() {
    let mut info = Diagnostics::default();
    let stop = std::cell::Cell::new(false);
    let status = inspect_values(
        &mut info,
        None,
        || {
            stop.set(true);
            vec![0xc0, 0xc9]
        },
        |n| {
            assert!(BASICS.contains(&n));
            Ok((1, 100))
        },
        |_, _| !stop.get(),
    );
    assert_eq!(status, Err("batchStopped"));
    assert_eq!(info.values.len(), 4);
}
