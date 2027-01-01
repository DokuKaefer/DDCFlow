//! At most one write in flight and one newer, complete snapshot. A path
//! change is a barrier. A failed last snapshot remains available for retry.
use super::*;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

pub const COMPLETE: u32 = WM_APP + 18;

struct Snapshot {
    path: PathBuf,
    config: Config,
}
pub fn save(path: &Path, cfg: &Config) -> Check<()> {
    let bytes = serde_json::to_vec_pretty(cfg).map_err(|_| "storageFailed")?;
    store::write(path, &bytes, true).map_err(|_| "storageWriteError")
}

#[derive(Default)]
pub struct Writes {
    running: Option<mpsc::Receiver<Check<()>>>,
    latest: Option<Arc<Snapshot>>,
    newer: bool,
    guarded: bool,
    wake: usize,
    finished: Option<Check<()>>,
}

impl Writes {
    pub fn guarded(&self) -> bool {
        self.guarded
    }
    pub fn failed(&self) -> bool {
        self.running.is_none() && self.latest.is_some()
    }

    pub fn submit(&mut self, hwnd: HWND, path: PathBuf, cfg: &Config, guarded: bool) -> Check<()> {
        if self.latest.as_ref().is_some_and(|s| s.path != path) {
            self.flush()?;
        }
        let item = Arc::new(Snapshot {
            path,
            config: cfg.clone(),
        });
        self.wake = hwnd as usize;
        if self.running.is_none() {
            self.launch(item.clone())?;
        } else {
            self.newer = true;
        }
        self.latest = Some(item);
        self.guarded |= guarded;
        self.finished = None;
        Ok(())
    }

    fn launch(&mut self, item: Arc<Snapshot>) -> Check<()> {
        let (send, recv) = mpsc::channel();
        let wake = self.wake;
        std::thread::Builder::new()
            .spawn(move || {
                let result = save(&item.path, &item.config);
                let _ = send.send(result);
                if wake != 0 {
                    // No data or pointers travel in the message. A late wake
                    // can only poll the current owner's private receiver.
                    unsafe {
                        PostMessageW(wake as HWND, COMPLETE, 0, 0);
                    }
                }
            })
            .map_err(|_| "storageWriteError")?;
        self.running = Some(recv);
        Ok(())
    }

    fn advance(&mut self, wait: bool) {
        while let Some(rx) = &self.running {
            let mut result = if wait {
                rx.recv().unwrap_or(Err("storageWriteError"))
            } else {
                match rx.try_recv() {
                    Ok(r) => r,
                    Err(mpsc::TryRecvError::Empty) => return,
                    Err(mpsc::TryRecvError::Disconnected) => Err("storageWriteError"),
                }
            };
            self.running = None;
            if std::mem::take(&mut self.newer) {
                result = self.launch(self.latest.as_ref().unwrap().clone());
                if result.is_ok() {
                    continue;
                }
            }
            if result.is_ok() {
                self.latest = None;
                self.guarded = false;
            }
            self.finished = Some(result);
        }
    }

    pub fn poll(&mut self) -> Option<Check<()>> {
        self.advance(false);
        self.finished.take()
    }

    pub fn flush(&mut self) -> Check<()> {
        if self.failed() {
            self.launch(self.latest.as_ref().unwrap().clone())?;
        }
        self.advance(true);
        if self.failed() {
            Err("storageWriteError")
        } else {
            Ok(())
        }
    }
}
impl Drop for Writes {
    fn drop(&mut self) {
        self.advance(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{Duration, Instant},
    };
    fn isolated() -> (tempfile::TempDir, App) {
        let tmp = store::test_root();
        let mut a = App::new(null_mut(), true);
        a.cfg.theme = "dark".into();
        a.cfg.api = false;
        a.cfg.shortcuts = false;
        a.store = store::Store::isolated(tmp.path());
        a.page = Page::Settings;
        (tmp, a)
    }

    fn complete(a: &mut App) {
        let now = Instant::now();
        while !a.saves_ready() {
            assert!(now.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn slow_write_never_blocks_a_switch_or_acknowledges_an_old_snapshot() {
        let (_tmp, mut a) = isolated();
        // Keep the first response pending without timing the file system.
        let (send, recv) = mpsc::channel();
        a.store.writes.borrow_mut().running = Some(recv);
        for _ in 0..51 {
            a.action(Act::Toggle("hide")).unwrap();
        }
        assert_eq!(a.notice, a.t("savingSettings"));
        assert!(!a.saves_ready());
        assert!(!a.store.file(false).exists());
        send.send(Ok(())).unwrap();
        complete(&mut a);
        assert_eq!(a.notice, a.t("saved"));
        assert!(!a.error && !a.saves_ready());
        assert_eq!(a.store.load(false).unwrap(), a.cfg);
        assert_eq!(a.jobs, 0);
    }

    #[test]
    fn pending_settings_are_ordered_before_backup_switch_and_critical_save() {
        let (_tmp, mut a) = isolated();
        a.action(Act::Toggle("hide")).unwrap();
        a.action(Act::Toggle("showChangelogOnUpdate")).unwrap();
        a.action(Act::Export).unwrap();
        let backup = fs::read_dir(a.store.dir().join("backups"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            fs::read(backup).unwrap(),
            serde_json::to_vec_pretty(&a.cfg).unwrap()
        );
        a.action(Act::Set("theme", 1)).unwrap();
        let mut next = a.cfg.clone();
        next.lang = "fr".into();
        a.persist(next).unwrap();
        assert_eq!(a.store.load(false).unwrap(), a.cfg);
        let windows = a.store.load(true).unwrap();
        a.action(Act::Toggle("osdShow")).unwrap();
        let previous = a.cfg.clone();
        a.store.switch(&previous, false, false).unwrap();
        a.action(Act::Set("theme", 2)).unwrap();
        a.store.flush().unwrap();
        assert_eq!(a.store.load(false).unwrap(), a.cfg);
        assert_eq!(a.store.destination().load(false).unwrap(), previous);
        assert_eq!(a.store.load(true).unwrap(), windows);
        assert_eq!(a.jobs, 0);
    }

    #[test]
    fn failed_permission_is_blocked_until_latest_snapshot_is_durable() {
        let (_tmp, mut a) = isolated();
        let file = a.store.file(false);
        a.store.save(&a.cfg, false).unwrap();
        let original = fs::read(&file).unwrap();
        use std::os::windows::fs::OpenOptionsExt;
        // A simulated sharing violation must leave the previous file intact.
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&file)
            .unwrap();
        a.action(Act::PowerPermission(0, false, 0)).unwrap();
        a.action(Act::Toggle("hide")).unwrap();
        assert!(!a.can_write() && !a.can_automate());
        complete(&mut a);
        assert!(a.error && a.store.writes.borrow().failed());
        assert!(a.store.flush().is_err());
        assert!(a.action(Act::Export).is_err());
        assert!(a.store.switch(&a.cfg, false, false).is_err());
        assert!(a.action(Act::Mode).is_err());
        assert_eq!(a.jobs, 0);
        assert_eq!(fs::read(&file).unwrap(), original);
        assert_eq!(fs::read_dir(a.store.dir()).unwrap().count(), 1);
        assert!(!a.store.portable);
        drop(lock);
        a.store.flush().unwrap();
        assert_eq!(a.store.load(false).unwrap(), a.cfg);
        assert!(a.can_write() && !a.unlocked && !a.manual);
        a.notify("invalidChange", true);
        assert!(a.saves_ready() && a.error);
        assert_eq!(a.notice, a.t("invalidChange"));
    }

    #[test]
    fn locked_or_invalid_preferences_never_reach_the_writer() {
        let (_tmp, mut a) = isolated();
        let before = a.cfg.clone();
        a.locked_save = true;
        assert!(a.action(Act::Toggle("hide")).is_err());
        a.locked_save = false;
        let mut invalid = before.clone();
        invalid.steps = 0;
        assert!(a.preference(invalid, false).is_err());
        assert_eq!(a.cfg, before);
        assert!(a.store.writes.borrow().running.is_none());
        assert!(!a.store.file(false).exists());
    }
}
