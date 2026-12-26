//! Application-wide release check, independent of the monitor queue and mode.
use super::*;
use monitor_core::updates::{Failure, Interval, Release, State, Version};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    CheckNow,
    Automatic,
    Frequency,
    Details,
    Browser(Version),
    Later(Version),
    Skip(Version),
}

type Answer = Result<Release, Failure>;
#[derive(Default)]
pub struct Updates {
    pub state: State,
    worker: Option<std::thread::JoinHandle<Answer>>,
    discard: bool,
    storage_error: bool,
    pub details: bool,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn local_time(seconds: u64) -> Option<String> {
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    let ticks = seconds
        .checked_add(11_644_473_600)?
        .checked_mul(10_000_000)?;
    let file = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let (mut utc, mut local) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    // SAFETY: all time structures are live. A null zone selects Windows local time.
    unsafe {
        if FileTimeToSystemTime(&file, &mut utc) == 0
            || SystemTimeToTzSpecificLocalTime(null(), &utc, &mut local) == 0
        {
            return None;
        }
    }
    Some(format!(
        "{:04}-{:02}-{:02}  {:02}:{:02}",
        local.wYear, local.wMonth, local.wDay, local.wHour, local.wMinute
    ))
}

impl Updates {
    pub fn load(store: &store::Store) -> Self {
        let mut updates = Self::default();
        if !store.sandbox
            && let Ok(data) = store::limited(&store.dir().join("updates.json"), 1)
        {
            updates.state = State::load(&data);
        }
        updates
    }

    pub fn relocate(&mut self, store: &store::Store) {
        // A running request still owns the single slot, but its result belongs
        // to the old storage location and must never overwrite the new one.
        let mut next = Self::load(store);
        next.worker = self.worker.take();
        next.discard = next.worker.is_some();
        *self = next;
    }

    fn save(store: &store::Store, state: &State) -> Check<()> {
        if store.sandbox {
            return Err("unavailable");
        }
        let bytes = serde_json::to_vec(state).map_err(|_| "storageWriteError")?;
        store::write(&store.dir().join("updates.json"), &bytes, true)
            .map_err(|_| "storageWriteError")
    }

    fn apply(&mut self, store: &store::Store, state: State) -> Check<()> {
        // Never start checking on a failed opt-in. Honor an opt-out immediately,
        // even if the storage location has become read-only.
        self.storage_error = Self::save(store, &state).is_err();
        if self.storage_error {
            self.state.automatic &= state.automatic;
            return Err("storageWriteError");
        }
        self.state = state;
        Ok(())
    }

    fn start(
        &mut self,
        store: &store::Store,
        manual: bool,
        at: u64,
        fetch: impl FnOnce() -> Answer + Send + 'static,
    ) -> bool {
        if store.sandbox || self.worker.is_some() || (!manual && !self.state.due(at)) {
            return false;
        }
        match std::thread::Builder::new().spawn(fetch) {
            Ok(worker) => self.worker = Some(worker),
            Err(_) => self.finish(store, at, Err(Failure::Connection)),
        }
        true
    }

    fn finish(&mut self, store: &store::Store, at: u64, answer: Answer) {
        self.state.record(at, answer);
        self.storage_error = Self::save(store, &self.state).is_err();
    }

    pub fn tick(&mut self, store: &store::Store) -> bool {
        if let Some(worker) = &self.worker {
            if !worker.is_finished() {
                return false;
            }
            let answer = self
                .worker
                .take()
                .unwrap()
                .join()
                .unwrap_or(Err(Failure::Connection));
            if !std::mem::take(&mut self.discard) {
                self.finish(store, now(), answer);
            }
            return true;
        }
        self.start(store, false, now(), http::latest)
    }
}

fn frequency(interval: Interval) -> &'static str {
    match interval {
        Interval::Daily => "updateDaily",
        Interval::Weekly => "updateWeekly",
        Interval::ThirtyDays => "updateMonthly",
    }
}

impl App {
    pub fn update_label(&self) -> Option<String> {
        self.updates.state.notice().map(|r| {
            self.t("updateAvailable")
                .replace("{version}", &r.version.to_string())
        })
    }

    pub fn finish_update_consent(&mut self, confirm: bool) -> Check<()> {
        let Some(Dialog::UpdateConsent { scroll }) = self.dialog else {
            return Err("invalidChange");
        };
        self.dialog = None;
        self.scroll = scroll;
        if !confirm {
            return Ok(());
        }
        if self.page != Page::Settings || self.store.sandbox || self.tester.is_some() {
            return Err("unavailable");
        }
        // Keep any manual check that completed while consent was pending.
        let mut state = self.updates.state.clone();
        state.automatic = true;
        self.updates.apply(&self.store, state)
    }

    pub fn update_action(&mut self, action: Action) -> Check<()> {
        use Action::*;
        if self.tester.is_some() || self.dialog.is_some() {
            return Err("unavailable");
        }
        let expected_page = match action {
            Browser(_) | Later(_) | Skip(_) => Page::News,
            _ => Page::Settings,
        };
        if self.page != expected_page || (self.store.sandbox && action != Details) {
            return Err("unavailable");
        }
        let mut state = self.updates.state.clone();
        match action {
            CheckNow => {
                self.updates.start(&self.store, true, now(), http::latest);
                return Ok(());
            }
            Automatic if !state.automatic => {
                self.dialog = Some(Dialog::UpdateConsent {
                    scroll: self.scroll,
                });
                self.scroll = 0;
                self.notify("", false);
                return Ok(());
            }
            Automatic => state.automatic = false,
            Frequency => {
                let labels = Interval::ALL.map(|i| self.t(frequency(i)).to_string());
                let Some(i) = menu(self.hwnd, &labels) else {
                    return Ok(());
                };
                state.interval = Interval::ALL[i];
            }
            Details => {
                self.action(Act::Nav(Page::News))?;
                self.updates.details = true;
                return Ok(());
            }
            Browser(v) | Later(v) | Skip(v) => {
                if state.newer().is_none_or(|r| r.version != v)
                    || !self.field(0).trim().is_empty()
                    || (!self.updates.details && state.notice().is_none())
                {
                    return Err("invalidChange");
                }
                if action == Browser(v) {
                    // SAFETY: the target is entirely reconstructed from integers
                    // and a fixed HTTPS prefix. No arguments or working directory.
                    let result = unsafe {
                        ShellExecuteW(
                            self.hwnd,
                            w!("open"),
                            wide(&v.page()).as_ptr(),
                            null(),
                            null(),
                            SW_SHOWNORMAL,
                        )
                    };
                    return if result as usize > 32 {
                        Ok(())
                    } else {
                        Err("updateBrowserError")
                    };
                }
                state.dismiss(v, action == Skip(v));
                self.updates.details = false;
                self.scroll = 0;
            }
        }
        self.updates.apply(&self.store, state)
    }

    fn update_status(&self) -> String {
        let check = &self.updates;
        let key = if check.storage_error {
            "updateStorage"
        } else if check.worker.is_some() {
            "updateChecking"
        } else if let Some(failure) = check.state.failure {
            match failure {
                Failure::Connection => "updateConnection",
                Failure::Invalid => "updateInvalid",
                Failure::Busy => "updateBusy",
            }
        } else if let Some(r) = check.state.newer() {
            return self
                .t(if check.state.skipped(r.version) {
                    "updateSkipped"
                } else {
                    "updateAvailable"
                })
                .replace("{version}", &r.version.to_string());
        } else if check.state.last.is_some() {
            "updateCurrent"
        } else {
            "updateNever"
        };
        self.t(key).to_owned()
    }
}

pub const SPACE: i32 = 346;
impl Scene {
    pub fn update_settings(&mut self, a: &App, y: i32) {
        use view::{Shape, Style::*};
        let t = |k: &str| a.t(k);
        let c = self.colors;
        let (x, w) = (self.x + 21, self.w - 42);
        let right = x + w;
        let active = !a.store.sandbox;
        let status = a.update_status();
        let state = &a.updates.state;
        let installed = format!("{} · {}", t("installed"), env!("CARGO_PKG_VERSION"));
        self.panel((self.x, y, self.w, SPACE - 18));
        self.heading(a, y, "updates");
        self.shapes.push(Shape::Text(
            (x + w / 2, y + 12, w / 2, 32),
            installed.clone(),
            13,
            600,
            c.key,
            DT_RIGHT,
        ));
        for (i, line) in paint::lines(t("updatePrivacy"), w - 8)
            .into_iter()
            .take(3)
            .enumerate()
        {
            self.hint((x, y + 65 + i as i32 * 19, w, 19), line);
        }
        let bw = 236;
        let left = w - bw - 14;
        let last = state
            .last
            .and_then(local_time)
            .unwrap_or_else(|| "—".into());
        self.hint((x, y + 128, left, 21), t("updateLast"));
        self.text((x, y + 150, left, 21), &last);
        let ink = if a.updates.storage_error || state.failure.is_some() {
            c.warn
        } else if state.newer().is_some() {
            c.key
        } else {
            c.ink
        };
        self.words((x, y + 175, left, 39), &status, 13, 600, ink);
        let check = self.button(
            (right - bw, y + 130, bw, 37),
            t("updateCheck"),
            "refresh-cw",
            Primary,
            Act::Updates(Action::CheckNow),
        );
        check.enabled = active && a.updates.worker.is_none();
        check.name = format!(
            "{} · {installed} · {} · {last} · {status} · {}",
            t("updateCheck"),
            t("updateLast"),
            t("updatePrivacy")
        );
        self.button(
            (right - bw, y + 176, bw, 37),
            t(if state.newer().is_some() {
                "updateDetails"
            } else {
                "changelog"
            }),
            "file-text",
            Plain,
            Act::Updates(Action::Details),
        );
        self.line(x, y + 226, w);
        self.text((x, y + 234, w - 70, 35), t("updateAuto"));
        let toggle = self.button(
            (right - 52, y + 234, 55, 35),
            t("updateAuto"),
            "",
            Toggle(state.automatic),
            Act::Updates(Action::Automatic),
        );
        toggle.enabled = active;
        toggle.name = format!(
            "{} · {} · {}",
            t("updateAuto"),
            t(if state.automatic { "on" } else { "off" }),
            t("updatePrivacy")
        );
        self.text((x, y + 274, left, 36), t("updateInterval"));
        let interval = t(frequency(state.interval));
        let drop = self.button(
            (right - bw, y + 274, bw, 36),
            interval,
            "",
            Drop,
            Act::Updates(Action::Frequency),
        );
        drop.enabled = active;
        drop.name = format!("{} · {interval}", t("updateInterval"));
    }

    pub fn update_news(&mut self, a: &App, top: i32) -> i32 {
        use view::Style::*;
        let Some(entry) = a.updates.state.newer() else {
            return top;
        };
        if a.updates.state.notice().is_none() && !a.updates.details {
            return top;
        }
        let t = |k: &str| a.t(k);
        let c = self.colors;
        let (x, w) = (self.x + 21, self.w - 42);
        let version = entry.version;
        let title = t("updateAvailable").replace("{version}", &version.to_string());
        let notes = if entry.notes.is_empty() {
            t("updateNoNotes")
        } else {
            &entry.notes
        };
        let lines = paint::lines(notes, w - 8);
        let height = (lines.len() as i32 * 20).max(23);
        let y = top + 62 + height;
        let buttons = y + 44;
        self.panel((self.x, top, self.w, buttons - top + 58));
        self.glyph((x, top + 11, 21, 32), "bell", c.key);
        let source = t("updatePreview");
        let source_width = paint::label_width(source, 13, 400) + 8;
        self.words(
            (x + 30, top + 11, w - 40 - source_width, 32),
            &title,
            16,
            600,
            c.key,
        );
        self.hint((x + w - source_width, top + 11, source_width, 32), source);
        self.line(x, top + 51, w);
        // A native static label is accessible without creating any interactive
        // text spans, links, mnemonics or clipboard commands for remote notes.
        self.button(
            (x, top + 62, w, height),
            lines.join("\n"),
            "",
            Static,
            Act::Name,
        )
        .name = format!("{} · {notes}", t("updatePreview"));
        for (i, line) in paint::lines(t("updateTrust"), w - 8)
            .into_iter()
            .take(2)
            .enumerate()
        {
            self.hint((x, y + 3 + i as i32 * 19, w, 19), line);
        }
        let bw = (paint::label_width(t("updateBrowser"), 13, 600) + 55).min(w / 2);
        let sw = (paint::label_width(t("updateSkip"), 13, 600) + 32).min(w * 2 / 5);
        let later = (paint::label_width(t("updateLater"), 13, 600) + 42).min(w - bw - sw - 18);
        let button = self.button(
            (x, buttons, bw, 37),
            t("updateBrowser"),
            "arrow-up-right",
            Plain,
            Act::Updates(Action::Browser(version)),
        );
        button.name = format!("{} · {title} · {}", t("updateBrowser"), t("updateTrust"));
        button.enabled = !a.store.sandbox;
        self.button(
            (x + w - sw - 9 - later, buttons, later, 37),
            t("updateLater"),
            "",
            Plain,
            Act::Updates(Action::Later(version)),
        );
        self.button(
            (x + w - sw, buttons, sw, 37),
            t("updateSkip"),
            "",
            Plain,
            Act::Updates(Action::Skip(version)),
        )
        .enabled = !a.updates.state.skipped(version);
        buttons + 74
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::mpsc,
        time::{Duration, Instant},
    };
    fn wait(check: &mut Updates, store: &store::Store) {
        let start = Instant::now();
        while check.worker.is_some() {
            assert!(start.elapsed() < Duration::from_secs(3));
            check.tick(store);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn passive_until_opt_in_and_only_one_check_at_a_time() {
        let tmp = tempfile::tempdir().unwrap();
        let store = store::Store::isolated(tmp.path());
        let mut check = Updates::load(&store);
        let never = || panic!("unexpected request");
        assert!(!check.start(&store, false, 1, never));
        assert!(!check.start(&store::Store::new(true), true, 1, never));
        let (tx, rx) = mpsc::channel();
        assert!(check.start(&store, true, 1, move || rx.recv().unwrap()));
        assert!(!check.state.automatic);
        let mut enabled = check.state.clone();
        enabled.automatic = true;
        check.apply(&store, enabled).unwrap();
        assert!(!check.start(&store, true, 2, never));
        assert!(!check.start(&store, false, 2, never));
        assert!(!check.tick(&store));
        tx.send(Err(Failure::Connection)).unwrap();
        wait(&mut check, &store);
        let mut check = Updates::load(&store);
        let last = check.state.last.unwrap();
        assert_eq!(check.state.failure, Some(Failure::Connection));
        assert!(!check.start(&store, false, last + 86399, never));
        assert!(check.start(&store, false, last + 86400, || Err(Failure::Busy)));
        check.relocate(&store.destination());
        assert!(!check.start(&store.destination(), true, last + 86400, never));
        wait(&mut check, &store.destination());
        assert!(!check.state.automatic && check.state.last.is_none());
        assert_eq!(
            Updates::load(&store).state.failure,
            Some(Failure::Connection)
        );
        assert!(!store.file(false).exists() && !store.file(true).exists());
    }

    #[test]
    fn failed_save_never_enables_background_checks() {
        let tmp = tempfile::tempdir().unwrap();
        let store = store::Store::isolated(tmp.path());
        std::fs::write(store.dir(), b"blocked").unwrap();
        let mut check = Updates::default();
        let mut enabled = check.state.clone();
        enabled.automatic = true;
        assert!(check.apply(&store, enabled).is_err());
        assert!(check.storage_error && !check.state.automatic);
        check.state.automatic = true;
        assert!(check.apply(&store, State::default()).is_err());
        assert!(!check.state.automatic);
    }

    #[test]
    fn update_consent_stays_in_settings_and_applies_only_the_first_answer() {
        let tmp = tempfile::tempdir().unwrap();
        let mut app = App::new(null_mut(), true);
        app.store = store::Store::isolated(tmp.path());
        app.action(Act::Nav(Page::Settings)).unwrap();
        let toggle = Act::Updates(Action::Automatic);
        for lang in lang::NAMES {
            app.cfg.lang = lang.into();
            app.scroll = 315;
            app.action(toggle).unwrap();
            let scene = Scene::compose(&app, 750, 540);
            let confirm = scene
                .nodes
                .iter()
                .find(|n| n.enabled && n.value == app.t("proceed"))
                .expect("consent must be actionable in the main window");
            assert!(confirm.name.contains(app.t("updatePrivacy")));
            assert!(confirm.name.contains(app.t("updateConsent")));
            assert!(!app.updates.state.automatic && app.updates.worker.is_none());
            assert!(app.action(Act::Nav(Page::Home)).is_err());
            assert!(app.action(toggle).is_err());
            assert!(app.action(Act::Save).is_err());
            app.action(Act::Cancel).unwrap();
            assert!(app.dialog.is_none() && !app.updates.state.automatic);
            assert_eq!(app.scroll, 315);
            assert!(app.action(confirm.action).is_err());
            assert!(!Updates::load(&app.store).state.automatic);

            app.action(toggle).unwrap();
            // A manual check may finish while the user is reading the question.
            app.updates
                .finish(&app.store, 123, Err(Failure::Connection));
            app.action(confirm.action).unwrap();
            assert!(app.dialog.is_none() && app.updates.state.automatic);
            assert_eq!(app.scroll, 315);
            assert_eq!(app.page, Page::Settings);
            assert!(app.action(confirm.action).is_err());
            let saved = Updates::load(&app.store).state;
            assert!(saved.automatic);
            assert_eq!(saved.last, Some(123));
            assert_eq!(saved.failure, Some(Failure::Connection));
            app.action(toggle).unwrap();
            assert!(app.dialog.is_none() && !Updates::load(&app.store).state.automatic);
            assert!(app.updates.worker.is_none());
            assert_eq!(app.jobs, 0);
        }
    }

    #[test]
    fn updates_are_accessible_and_never_change_a_monitor_or_profile() {
        use Action::*;
        let tmp = tempfile::tempdir().unwrap();
        let mut app = App::new(null_mut(), true);
        app.action(Act::Nav(Page::Settings)).unwrap();
        for action in [CheckNow, Automatic, Frequency] {
            assert!(app.action(Act::Updates(action)).is_err());
        }
        let response = br#"{
            "tag_name":"v99.1.0","draft":false,"prerelease":false,
            "body":"<b>Text</b> [page](https://example.invalid/)",
            "html_url":"https://example.invalid/"
        }"#;
        let answer = monitor_core::updates::parse_response(200, response).unwrap();
        let v = answer.version;
        assert!(app.action(Act::Updates(Browser(v))).is_err());
        app.store = store::Store::isolated(tmp.path());
        app.action(Act::Updates(Automatic)).unwrap();
        assert!(app.dialog.is_some());
        app.action(Act::Cancel).unwrap();
        assert!(!app.updates.state.automatic && !app.updates.tick(&app.store));
        let before = app.cfg.clone();
        for lang in lang::NAMES {
            app.cfg.lang = lang.into();
            app.updates.finish(&app.store, 1, Ok(answer.clone()));
            app.action(Act::Nav(Page::Settings)).unwrap();
            let s = Scene::compose(&app, 750, 540);
            let name = |act| {
                &s.nodes
                    .iter()
                    .find(|n| n.action == Act::Updates(act))
                    .unwrap()
                    .name
            };
            assert!(name(CheckNow).contains("99.1.0"));
            assert!(name(Automatic).contains("IP") && name(Automatic).contains(app.t("off")));
            assert!(name(Frequency).contains(app.t("updateDaily")));
            assert!(paint::lines(app.t("updatePrivacy"), 490).len() <= 3);
            assert!(paint::lines(app.t("updateTrust"), 490).len() <= 2);
            assert!(
                popup::scene(&app)
                    .nodes
                    .iter()
                    .any(|n| n.action == Act::Nav(Page::News) && n.name.contains("99.1.0"))
            );
            app.action(Act::Updates(Details)).unwrap();
            for w in [750, 1120] {
                let s = Scene::compose(&app, w, 540);
                assert!(
                    s.nodes
                        .iter()
                        .any(|n| n.icon == "bell" && n.name.contains("99.1.0"))
                );
                assert!(
                    s.nodes
                        .iter()
                        .any(|n| n.style == Style::Static && n.value.contains("<b>Text</b>"))
                );
                assert!(s.nodes.iter().any(|n| n.action == Act::HistoryEntry(0)));
                let mut end = 0;
                for act in [Browser(v), Later(v), Skip(v)] {
                    let n = s
                        .nodes
                        .iter()
                        .find(|n| n.action == Act::Updates(act))
                        .unwrap();
                    assert!(n.enabled && !n.name.contains("example.invalid"));
                    assert!(n.rect.0 >= end && n.rect.0 + n.rect.2 <= w);
                    assert!(paint::label_width(&n.value, 13, 600) < n.rect.2);
                    end = n.rect.0 + n.rect.2;
                }
            }
            app.action(Act::Updates(Later(v))).unwrap();
            assert!(app.update_label().is_none());
        }
        assert!(app.action(Act::Updates(Skip(v))).is_err());
        app.action(Act::Nav(Page::Settings)).unwrap();
        app.action(Act::Updates(Details)).unwrap();
        app.action(Act::Updates(Skip(v))).unwrap();
        app.updates = Updates::load(&app.store);
        app.updates.finish(&app.store, 2, Ok(answer));
        assert!(app.update_label().is_none());
        assert!(app.update_status().contains("99.1.0"));
        app.cfg.lang = before.lang.clone();
        assert_eq!(app.cfg, before);
        assert_eq!(app.jobs, 0);
        assert!(!app.updates.state.automatic);
    }
}
