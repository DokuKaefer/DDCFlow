//! Explicit local operations. Only aggregate counts go to redirected output.
use super::*;
use engine::{Job, Reply, Worker};
use std::io::Write;
use std::time::{Duration, Instant};

pub fn command(flag: &str) -> i32 {
    let store = store::Store::new(false);
    let result = match flag {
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
    };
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
    let panels = match next()? {
        Reply::Panels(list)
            if !list.is_empty() && list.iter().all(|d| d.id.starts_with("panel-")) =>
        {
            list
        }
        _ => return Err("scanFailed"),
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
    let mut replies = 0;
    let mut attempted = 0;
    let mut responding = 0;
    for panel in panels.iter().filter(|p| !p.blocked) {
        worker
            .send
            .send(Job::Inspect(panel.id.clone(), None, true))
            .map_err(|_| "readError")?;
        loop {
            match next()? {
                Reply::Report(data) if data.id == panel.id => {
                    let count = data.values.values().flatten().count();
                    replies += count;
                    attempted += data.values.len();
                    responding += usize::from(count > 0);
                }
                Reply::Notice(_) => break,
                _ => {}
            }
        }
    }
    let count = panels.len();
    let total_ms = start.elapsed().as_millis();
    let summary = format!(
        "monitors={count} matched={matched} profiles={profiles} responding={responding} readings={replies} attempted={attempted} scan_ms={scan_ms} total_ms={total_ms}"
    );
    if responding == 0 {
        let _ = writeln!(std::io::stdout(), "{summary}");
        return Err("readError");
    }
    Ok(summary)
}
