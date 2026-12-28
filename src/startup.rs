//! Explicit local operations. Only aggregate counts go to redirected output.
use super::*;
use engine::{Job, Reply, Worker};
use std::io::Write;
use std::time::{Duration, Instant};

pub fn command(flag: &str) -> i32 {
    let mut store = store::Store::new(false);
    let result = store.prepare().and_then(|_| match flag {
        "--import-settings" => store.import_settings().map(|cfg| {
            format!(
                "profiles={} groups={} devices={}",
                cfg.profiles.len(),
                cfg.groups.len(),
                cfg.devices.len()
            )
        }),
        "--check-ddc" => store.load(true).and_then(check_ddc),
        _ => Err("cliSyntax"),
    });
    match result {
        Ok(report) => {
            let _ = writeln!(std::io::stdout(), "{report}");
            0
        }
        Err(k) => {
            let _ = writeln!(std::io::stderr(), "{k}");
            1
        }
    }
}
fn check_ddc(cfg: Config) -> Check<String> {
    let worker = Worker::start(|| {});
    let start = Instant::now();
    let next = || {
        worker
            .receive
            .recv_timeout(Duration::from_secs(90))
            .map_err(|_| "readError")
    };
    worker
        .send
        .send(Job::startup(&cfg))
        .map_err(|_| "scanFailed")?;
    let panels = loop {
        match next()? {
            Reply::FindingPorts => continue,
            Reply::Panels(list)
                if !list.is_empty() && list.iter().all(|d| d.id.starts_with("panel-")) =>
            {
                break list;
            }
            _ => return Err("scanFailed"),
        }
    };
    if !matches!(next()?, Reply::Notice("")) {
        return Err("scanFailed");
    }
    let scan_ms = start.elapsed().as_millis();
    let matched = panels
        .iter()
        .filter(|d| cfg.devices.contains_key(&d.id))
        .count();
    let profiles = cfg
        .profiles
        .iter()
        .filter(|p| {
            p.inputs
                .iter()
                .all(|(id, n)| n.is_none() || panels.iter().any(|d| &d.id == id && !d.blocked))
        })
        .count();
    let mut totals = CheckTotals::default();
    for panel in panels.iter().filter(|p| !p.blocked) {
        worker
            .send
            .send(Job::Inspect(panel.id.clone(), None))
            .map_err(|_| "readError")?;
        let mut report = None;
        loop {
            match next()? {
                Reply::Report(data) if data.id == panel.id => report = Some(data),
                Reply::Notice(status) => {
                    totals.include(report.as_ref(), status);
                    break;
                }
                _ => {}
            }
        }
    }
    let CheckTotals {
        responding,
        attempted,
        replies,
        basics,
        failed,
    } = totals;
    let eligible = panels.iter().filter(|m| !m.blocked).count();
    let count = panels.len();
    let total_ms = start.elapsed().as_millis();
    let summary = format!(
        "monitors={count} matched={matched} profiles={profiles} eligible={eligible} responding={responding} failed={failed} basics={basics} readings={replies} attempted={attempted} scan_ms={scan_ms} total_ms={total_ms}"
    );
    if responding == 0 || failed > 0 {
        let _ = writeln!(std::io::stdout(), "{summary}");
        return Err("readError");
    }
    Ok(summary)
}

#[derive(Default)]
struct CheckTotals {
    responding: usize,
    attempted: usize,
    replies: usize,
    basics: usize,
    failed: usize,
}
impl CheckTotals {
    fn include(&mut self, data: Option<&engine::Diagnostics>, status: &str) {
        let Some(report) = data.filter(|_| status.is_empty()) else {
            self.failed += 1;
            return;
        };
        let count = report.values.values().flatten().count();
        self.attempted += report.values.len();
        self.replies += count;
        self.basics += report.basics();
        if count > 0 {
            self.responding += 1;
        } else {
            self.failed += 1;
        }
    }
}

#[test]
fn check_distinguishes_partial_reads_and_missing_reports() {
    let mut stats = CheckTotals::default();
    let mut report = engine::Diagnostics::default();
    report.record(0x10, Err(31));
    stats.include(Some(&report), "");
    report.record(0x12, Ok((40, 100)));
    stats.include(Some(&report), "");
    stats.include(None, "monitorMissing");
    stats.include(Some(&report), "batchStopped");
    assert_eq!((stats.attempted, stats.replies, stats.basics), (3, 1, 1));
    assert_eq!((stats.responding, stats.failed), (1, 3));
}
