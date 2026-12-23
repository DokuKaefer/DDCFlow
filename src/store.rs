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
pub struct Store {
    local: PathBuf,
    roaming: PathBuf,
    pub portable: bool,
    pub sandbox: bool,
}
impl Store {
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
            local,
            roaming,
            portable,
            sandbox,
        }
    }
    pub fn dir(&self) -> &Path {
        if self.portable {
            &self.local
        } else {
            &self.roaming
        }
    }
    fn file(&self, real: bool) -> PathBuf {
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
        }
        cfg.last_version = env!("CARGO_PKG_VERSION").into();
        self.adopt(&cfg)?;
        Ok(cfg)
    }
    fn adopt(&self, cfg: &Config) -> Check<()> {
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
        let p = self.file(real);
        if self.sandbox || !p.exists() {
            return Ok(if real {
                Config::default()
            } else {
                Config::demo()
            });
        }
        let cfg: Config = serde_json::from_slice(&limited(&p, 8)?).map_err(|_| "storageFailed")?;
        cfg.check()?;
        Ok(cfg)
    }
    pub fn save(&self, cfg: &Config, real: bool) -> Check<()> {
        cfg.check()?;
        if self.sandbox {
            return Ok(());
        }
        write(
            &self.file(real),
            &serde_json::to_vec_pretty(cfg).map_err(|_| "storageFailed")?,
            true,
        )
        .map_err(|_| "storageWriteError")
    }
    pub fn backup(&self, cfg: &Config) -> Check<()> {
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
    pub fn switch(&mut self, cfg: &Config, real: bool) -> Check<()> {
        if self.sandbox {
            return Err("unavailable");
        }
        let other = self.load(!real)?;
        self.portable = !self.portable;
        let result = (|| {
            for mode in [real, !real] {
                if self.file(mode).is_file() {
                    self.backup(&self.load(mode)?)?;
                }
            }
            self.save(cfg, real)?;
            self.save(&other, !real)?;
            self.choose(real)?;
            let marker = self.local.join(".portable");
            if self.portable {
                write(&marker, b"1", false)
            } else {
                fs::remove_file(marker)
            }
            .map_err(|_| "storageFailed")
        })();
        if result.is_err() {
            self.portable = !self.portable;
        }
        result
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
fn autorun() -> io::Result<winreg::RegKey> {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey_with_flags(
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        winreg::enums::KEY_READ | winreg::enums::KEY_SET_VALUE,
    )
}
const RUN: &str = "DDCFlow-RustPreview";
pub fn registered() -> bool {
    autorun()
        .and_then(|k| k.get_value::<String, _>(RUN))
        .is_ok()
}
pub fn set_run(on: bool) -> Check<()> {
    let reg = autorun().map_err(|_| "settingsError")?;
    if on {
        reg.set_value(
            RUN,
            &format!(
                "\"{}\" --login",
                std::env::current_exe()
                    .map_err(|_| "settingsError")?
                    .display()
            ),
        )
    } else {
        reg.delete_value(RUN)
    }
    .map_err(|_| "settingsError")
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
