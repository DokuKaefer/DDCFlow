use super::*;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub fn write(path: &Path, bytes: &[u8], replace: bool) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::NotFound)?;
    fs::create_dir_all(dir)?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(bytes)?;
    temp.as_file().sync_all()?;
    if replace {
        temp.persist(path)?;
    } else {
        temp.persist_noclobber(path)?;
    }
    Ok(())
}
#[cfg(test)]
pub fn test_root() -> tempfile::TempDir {
    fs::create_dir_all(".tools/tmp").unwrap();
    tempfile::tempdir_in(".tools/tmp").unwrap()
}
pub struct Store {
    pub writes: RefCell<writes::Writes>,
    local: PathBuf,
    roaming: PathBuf,
    pub portable: bool,
    pub sandbox: bool,
}
impl Store {
    #[cfg(test)]
    pub fn isolated(root: &Path) -> Self {
        Self {
            writes: RefCell::default(),
            local: root.join("local"),
            roaming: root.join("roaming"),
            portable: false,
            sandbox: false,
        }
    }
    pub fn new(sandbox: bool) -> Self {
        let local = std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .join("DDCFlow-Rust.data");
        let roaming = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| local.clone())
            .join("DDCFlow-Rust");
        let portable = !sandbox && local.join(".portable").is_file();
        Self {
            writes: RefCell::default(),
            local,
            roaming,
            portable,
            sandbox,
        }
    }
    pub fn flush(&self) -> Check<()> {
        self.writes.borrow_mut().flush()
    }
    pub fn guarded(&self) -> bool {
        self.writes.borrow().guarded()
    }
    pub fn dir(&self) -> &Path {
        if self.portable {
            &self.local
        } else {
            &self.roaming
        }
    }
    pub fn file(&self, real: bool) -> PathBuf {
        self.dir().join(if real {
            "windows.json"
        } else {
            "simulator.json"
        })
    }
    pub fn windows(&self) -> bool {
        !self.sandbox && self.dir().join(".windows").is_file()
    }
    pub fn choose(&self, real: bool) -> Check<()> {
        self.flush()?;
        if self.sandbox || real == self.windows() {
            return Ok(());
        }
        let marker = self.dir().join(".windows");
        if real {
            write(&marker, b"1", false)
        } else {
            fs::remove_file(marker)
        }
        .map_err(|_| "storageWriteError")
    }
    pub fn import_settings(&self) -> Check<Config> {
        if self.sandbox {
            return Err("unavailable");
        }
        let root = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .ok_or("importReadError")?;
        let source = root.join("DDCFlow").join("settings.json");
        let bytes = limited(&source, 8)?;
        let value = serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes))
            .map_err(|_| "backupInvalid")?;
        let mut cfg = monitor_core::migration::convert(value)?;
        if let Ok(earlier) = self.load(true) {
            cfg.history = earlier.history;
            cfg.events = earlier.events;
            cfg.changes = earlier.changes;
        }
        cfg.last_version = env!("CARGO_PKG_VERSION").into();
        self.adopt(&cfg)?;
        Ok(cfg)
    }
    fn adopt(&self, cfg: &Config) -> Check<()> {
        self.flush()?;
        cfg.check()?;
        let root = self
            .dir()
            .join("backups")
            .join(format!("before-import-{}", unique()));
        let mut previous = None;
        for file in ["simulator.json", "windows.json", ".windows", ".portable"] {
            let path = self.dir().join(file);
            if path.try_exists().map_err(|_| "backupFailed")? {
                let bytes = limited(&path, 8)?;
                let dest = root.join(file);
                write(&dest, &bytes, false).map_err(|_| "backupFailed")?;
                if limited(&dest, 8)? != bytes {
                    return Err("backupFailed");
                }
                if file == "windows.json" {
                    previous = Some(bytes)
                }
            }
        }
        self.save(cfg, true)?;
        if self.load(true).as_ref() != Ok(cfg) || self.choose(true).is_err() {
            let dest = self.file(true);
            if let Some(old) = previous {
                write(&dest, &old, true)
            } else {
                fs::remove_file(dest)
            }
            .map_err(|_| "storageWriteError")?;
            return Err("storageWriteError");
        }
        Ok(())
    }
    pub fn load(&self, real: bool) -> Check<Config> {
        self.flush()?;
        let p = self.file(real);
        if self.sandbox || !p.exists() {
            return Ok(if real {
                Config::default()
            } else {
                Config::demo()
            });
        }
        let mut cfg: Config =
            serde_json::from_slice(&limited(&p, 8)?).map_err(|_| "storageFailed")?;
        cfg.check()?;
        cfg.interrupt_runs();
        Ok(cfg)
    }
    pub fn save(&self, cfg: &Config, real: bool) -> Check<()> {
        cfg.check()?;
        if self.sandbox {
            return Ok(());
        }
        self.flush()?;
        writes::save(&self.file(real), cfg)
    }
    pub fn backup(&self, cfg: &Config) -> Check<()> {
        self.flush()?;
        if self.sandbox {
            return Err("unavailable");
        }
        let path = self
            .dir()
            .join("backups")
            .join(format!("DDCFlow-{}.json", unique()));
        write(
            &path,
            &serde_json::to_vec_pretty(cfg).map_err(|_| "backupFailed")?,
            false,
        )
        .map_err(|_| "backupFailed")
    }
    pub fn destination(&self) -> Self {
        Self {
            writes: RefCell::default(),
            local: self.local.clone(),
            roaming: self.roaming.clone(),
            portable: !self.portable,
            sandbox: self.sandbox,
        }
    }
    pub fn switch(&mut self, cfg: &Config, real: bool, existing: bool) -> Check<Config> {
        self.flush()?;
        if self.sandbox {
            return Err("unavailable");
        }
        let target = self.destination();
        let marker = self.local.join(".portable");
        if marker.try_exists().map_err(|_| "storageFailed")? != self.portable {
            return Err("storageChanged");
        }
        let selected = if existing {
            if !target.file(real).is_file() {
                return Err("storageChanged");
            }
            target.load(real)?
        } else {
            cfg.clone()
        };
        let mut previous = Vec::new();
        let backup = target
            .dir()
            .join("backups")
            .join(format!("before-switch-{}", unique()));
        let mut files = vec![];
        if !existing {
            files.extend([target.file(real), target.file(!real)]);
        }
        files.push(target.dir().join(".windows"));
        for path in files {
            let bytes = if path.try_exists().map_err(|_| "backupFailed")? {
                let data = limited(&path, 8)?;
                if !existing {
                    let copy = backup.join(path.file_name().ok_or("backupFailed")?);
                    write(&copy, &data, false).map_err(|_| "backupFailed")?;
                    if limited(&copy, 8)? != data {
                        return Err("backupFailed");
                    }
                }
                Some(data)
            } else {
                None
            };
            previous.push((path, bytes));
        }
        let mut touched = 0;
        let result = (|| {
            if !existing {
                let other = self.load(!real)?;
                target.save(cfg, real)?;
                touched += 1;
                target.save(&other, !real)?;
                touched += 1;
                if target.load(real)? != *cfg || target.load(!real)? != other {
                    return Err("storageFailed");
                }
            }
            target.choose(real)?;
            touched += 1;
            if target.portable {
                write(&marker, b"1", false)
            } else {
                fs::remove_file(&marker)
            }
            .map_err(|_| "storageFailed")
        })();
        if let Err(k) = result {
            let mut failed = false;
            for (file, bytes) in previous.into_iter().take(touched) {
                let restored = match bytes {
                    Some(original) => write(&file, &original, true),
                    None if file.exists() => fs::remove_file(&file),
                    None => Ok(()),
                };
                failed |= restored.is_err();
            }
            return Err(if failed { "storageRollback" } else { k });
        }
        self.portable = target.portable;
        Ok(selected)
    }
    pub fn open(&self, folder: &str) -> Check<()> {
        if self.sandbox {
            return Err("unavailable");
        }
        let dir = self.dir().join(folder);
        fs::create_dir_all(&dir).map_err(|_| "storageFailed")?;
        std::process::Command::new("explorer.exe")
            .arg(dir)
            .spawn()
            .map_err(|_| "storageFailed")?;
        Ok(())
    }
}
pub fn limited(path: &Path, mb: u64) -> Check<Vec<u8>> {
    use io::Read;
    let mut b = Vec::new();
    let max = mb * 1024 * 1024;
    fs::File::open(path)
        .map_err(|_| "importReadError")?
        .take(max + 1)
        .read_to_end(&mut b)
        .map_err(|_| "importReadError")?;
    if b.len() as u64 > max {
        return Err("importTooLarge");
    }
    Ok(b)
}
pub fn pick(hwnd: HWND, xml: bool) -> Option<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let mut buf = vec![0u16; 32768];
    let filter = wide(if xml {
        "XML\0*.xml\0"
    } else {
        "JSON\0*.json\0"
    });
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: buf.as_mut_ptr(),
        nMaxFile: buf.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_DONTADDTORECENT | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
        return None;
    }
    Some(PathBuf::from(OsString::from_wide(
        &buf[..buf.iter().position(|v| *v == 0)?],
    )))
}
fn autorun(write: bool) -> io::Result<winreg::RegKey> {
    let extra = if write {
        winreg::enums::KEY_SET_VALUE
    } else {
        0
    };
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey_with_flags(
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        winreg::enums::KEY_READ | extra,
    )
}
const RUN: &str = "DDCFlow-RustPreview";
fn login_command() -> io::Result<String> {
    let exe = std::env::current_exe()?;
    let path = exe.to_str().ok_or(io::ErrorKind::InvalidData)?;
    Ok(format!("\"{path}\" --login"))
}
fn owns_run(value: &str, command: &str) -> bool {
    value.eq_ignore_ascii_case(command)
}
pub fn registered() -> bool {
    login_command().is_ok_and(|cmd| {
        autorun(false)
            .and_then(|k| k.get_value::<String, _>(RUN))
            .is_ok_and(|v| owns_run(&v, &cmd))
    })
}
pub fn set_run(on: bool) -> Check<()> {
    let reg = autorun(true).map_err(|_| "settingsError")?;
    let command = login_command().map_err(|_| "settingsError")?;
    let present = match reg.get_value::<String, _>(RUN) {
        Ok(v) if owns_run(&v, &command) => true,
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        _ => return Err("loginConflict"),
    };
    if on == present {
        return Ok(());
    }
    if on {
        reg.set_value(RUN, &command)
    } else {
        reg.delete_value(RUN)
    }
    .map_err(|_| "settingsError")
}

#[test]
fn existing_destination_or_verified_backup_preserve_independent_data() {
    let tmp = tempfile::tempdir().unwrap();
    let mut store = Store {
        writes: RefCell::default(),
        local: tmp.path().join("local"),
        roaming: tmp.path().join("roaming"),
        portable: false,
        sandbox: false,
    };
    let mut source = Config::demo();
    source.theme = "light".into();
    let mut other = source.clone();
    other.theme = "dark".into();
    store.save(&source, false).unwrap();
    store.destination().save(&other, false).unwrap();
    let initial = fs::read(store.file(false)).unwrap();
    let saved = store.switch(&source, false, true).unwrap();
    assert_eq!(saved, other);
    assert!(store.portable);
    assert_eq!(store.load(false).unwrap(), other);
    assert_eq!(fs::read(store.destination().file(false)).unwrap(), initial);
    assert_eq!(store.switch(&other, false, false).unwrap(), other);
    assert!(!store.portable);
    assert_eq!(store.load(false).unwrap(), other);
    let backup = fs::read_dir(store.dir().join("backups"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(fs::read(backup.join("simulator.json")).unwrap(), initial);
}
#[test]
fn login_belongs_only_to_the_configured_executable() {
    let expected = r#""Example Folder\DDCFlow-Rust.exe" --login"#;
    assert!(owns_run(&expected.to_ascii_lowercase(), expected));
    assert!(!owns_run(&expected.replace("Example", "Other"), expected));
    assert!(!owns_run(&expected.replace(" --login", ""), expected));
    assert!(!owns_run(&format!("{expected} --tray"), expected));
}
pub fn system_dark() -> bool {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
        .unwrap_or(0)
        == 0
}

#[test]
fn import_preserves_both_files_before_switching_mode() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store {
        writes: RefCell::default(),
        local: tmp.path().join("local"),
        roaming: tmp.path().join("roaming"),
        portable: false,
        sandbox: false,
    };
    store.save(&Config::demo(), false).unwrap();
    store.save(&Config::default(), true).unwrap();
    let previous = [false, true].map(|mode| fs::read(store.file(mode)).unwrap());
    let mut invalid = Config::default();
    invalid.version += 1;
    assert!(store.adopt(&invalid).is_err());
    assert!(!store.windows());
    let next = Config {
        lang: "fr".into(),
        ..Config::default()
    };
    store.adopt(&next).unwrap();
    let backup = fs::read_dir(store.dir().join("backups"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(
        fs::read(backup.join("simulator.json")).unwrap(),
        previous[0]
    );
    assert_eq!(fs::read(backup.join("windows.json")).unwrap(), previous[1]);
    assert_eq!(fs::read(store.file(false)).unwrap(), previous[0]);
    assert_eq!(store.load(true).unwrap(), next);
    assert!(store.windows());
    store.choose(false).unwrap();
    assert!(!store.windows());
}
