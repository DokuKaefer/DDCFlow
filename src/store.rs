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
    pub fn open(&self) -> Check<()> {
        if self.sandbox {
            return Err("unavailable");
        }
        fs::create_dir_all(self.dir()).map_err(|_| "storageFailed")?;
        std::process::Command::new("explorer.exe")
            .arg(self.dir())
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
