//! Upgrade each location independently, before the first load or a confirmed switch.
//! The old portable marker stays usable by older binaries, even after switching back.
use super::*;
use std::collections::BTreeMap;
use std::os::windows::fs::MetadataExt;
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;

const DONE: &str = ".migrated-v1";
const PORTABLE_OLD: &str = "DDCFlow-Rust.data";
const WINDOWS: &str = "windows.json";
const IMPORT: &str = "backups/legacy/settings.json";
const FAILED: &str = "migrationFailed";
type Files = BTreeMap<PathBuf, Vec<u8>>;

fn present(path: &Path) -> Check<bool> {
    path.try_exists().map_err(|_| FAILED)
}

fn regular(path: &Path, directory: bool) -> Check<bool> {
    match fs::symlink_metadata(path) {
        Ok(m)
            if m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0
                && if directory { m.is_dir() } else { m.is_file() } =>
        {
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        _ => Err(FAILED),
    }
}

fn collect(root: &Path, files: &mut Files) -> Check<()> {
    if !regular(root, true)? {
        return Ok(());
    }
    for name in [
        WINDOWS,
        SIMULATOR,
        ".windows",
        ".portable",
        "updates.json",
        "window.json",
    ] {
        let path = root.join(name);
        if regular(&path, false)? {
            files.insert(name.into(), limited(&path, 8).map_err(|_| FAILED)?);
        }
    }
    let dir = root.join("language");
    if regular(&dir, true)? {
        for entry in fs::read_dir(dir).map_err(|_| FAILED)?.take(64) {
            let path = entry.map_err(|_| FAILED)?.path();
            if let Some(name) = path.file_name().and_then(|n| n.to_str())
                && name
                    .strip_suffix(".json")
                    .is_some_and(workspace::language_code)
                && regular(&path, false)?
            {
                files.insert(
                    Path::new("language").join(name),
                    limited(&path, 1).map_err(|_| FAILED)?,
                );
            }
        }
    }
    Ok(())
}

fn without_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(&[239, 187, 191]).unwrap_or(bytes)
}

fn validate(bytes: &[u8]) -> Check<()> {
    // Config has serde defaults. Do not silently accept an empty or unrelated object.
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| FAILED)?;
    if value["version"] != 1
        || !value["profiles"].is_array()
        || !value["devices"].is_object()
        || monitor_core::migration::compatible(&value)
    {
        return Err(FAILED);
    }
    let mut cfg: Config = serde_json::from_value(value).map_err(|_| FAILED)?;
    if cfg.lang.is_empty() {
        // Validation only. The original bytes are copied and resolved on first load.
        cfg.lang = "en".into();
    }
    cfg.check().map_err(|_| FAILED)
}

fn verify(path: &Path, data: &[u8]) -> Check<()> {
    if limited(path, 8).map_err(|_| "backupFailed")? != data {
        return Err("backupFailed");
    }
    Ok(())
}

fn preserve(root: &Path, old: &Files, current: &Files, import: Option<&[u8]>) -> Check<()> {
    let dir = root.join("backups");
    regular(&dir, true)?;
    let snapshot = dir.join(format!("before-migration-{}", unique()));
    for (group, files) in [("source", old), ("destination", current)] {
        for (name, data) in files {
            let path = snapshot.join(group).join(name);
            write(&path, data, false).map_err(|_| "backupFailed")?;
            verify(&path, data)?;
        }
    }
    // Windows resolves the old application's settings.json and Settings.json
    // to the same file. Keep the unconverted input for --import-settings.
    if let Some(data) = import {
        regular(&dir.join("legacy"), true)?;
        let path = root.join(IMPORT);
        if !regular(&path, false)? {
            write(&path, data, false).map_err(|_| "backupFailed")?;
        }
        verify(&path, data)?;
    }
    Ok(())
}

pub(super) fn commit(root: &Path, current: &Files, mut pending: Files) -> Check<()> {
    // No overwrite except the previously verified foreign-format settings file.
    // Publish the completion marker last. A failed transfer can be retried.
    let mut written = Vec::new();
    let result = (|| {
        let marker = pending.remove(Path::new(".portable"));
        for (name, bytes) in pending
            .into_iter()
            .chain(marker.map(|data| (PathBuf::from(".portable"), data)))
            .chain([(PathBuf::from(DONE), vec![b'1'])])
        {
            let path = root.join(&name);
            let previous = current.get(&name);
            if let Some(data) = previous {
                verify(&path, data)?;
            }
            write(&path, &bytes, previous.is_some()).map_err(|_| FAILED)?;
            written.push((path.clone(), previous));
            verify(&path, &bytes)?;
        }
        Ok(())
    })();
    if result.is_err() {
        let mut failed = false;
        for (path, previous) in written.into_iter().rev() {
            let rollback = if let Some(bytes) = previous {
                write(&path, bytes, true)
            } else {
                fs::remove_file(path)
            };
            failed |= rollback.is_err();
        }
        if failed {
            return Err("backupFailed");
        }
    }
    result
}

impl Store {
    fn old_dir(&self) -> PathBuf {
        self.dir().with_file_name(if self.portable {
            PORTABLE_OLD
        } else {
            "DDCFlow-Rust"
        })
    }

    pub fn prepare(&mut self) -> Check<()> {
        if self.sandbox {
            return Ok(());
        }
        let old = self.local.with_file_name(PORTABLE_OLD);
        self.portable = regular(&self.local.join(".portable"), false)?
            || (!regular(&self.local.join(DONE), false)?
                && regular(&old.join(".portable"), false)?);
        self.migrate()
    }

    // Previewing the switch never writes to the other location.
    pub fn has_config(&self, real: bool) -> Check<bool> {
        if present(&self.file(real))? {
            return Ok(true);
        }
        if present(&self.dir().join(DONE))? {
            return Ok(false);
        }
        Ok((real && present(&self.dir().join(WINDOWS))?)
            || present(&self.old_dir().join(if real { WINDOWS } else { SIMULATOR }))?)
    }

    pub(super) fn import_source(&self) -> Check<Vec<u8>> {
        let archived = self.roaming.join(IMPORT);
        if regular(&archived, false)? {
            limited(&archived, 8)
        } else {
            limited(&self.roaming.join("settings.json"), 8)
        }
    }

    pub(super) fn migrate(&self) -> Check<()> {
        let root = self.dir();
        if self.sandbox || regular(&root.join(DONE), false)? {
            return Ok(());
        }
        let mut old = Files::new();
        collect(&self.old_dir(), &mut old)?;
        let settings = Path::new(SETTINGS);
        let windows = Path::new(WINDOWS);
        let mut current = Files::new();
        let file = root.join(settings);
        let mut import = None;
        if regular(&file, false)? {
            let data = limited(&file, 8).map_err(|_| FAILED)?;
            let bytes = without_bom(&data);
            let value = serde_json::from_slice(bytes).map_err(|_| FAILED)?;
            if monitor_core::migration::compatible(&value) {
                // A field name alone is not proof this is a valid older file.
                let mut cfg = Config::restored(bytes).map_err(|_| FAILED)?;
                if workspace::missing_language(&value) {
                    cfg.lang = lang::user_language().into();
                }
                import = Some(cfg);
            }
            current.insert(settings.into(), data);
        }
        if old.is_empty() && import.is_none() && !present(&root.join(windows))? {
            return Ok(());
        }
        collect(root, &mut current)?;
        let existing = current.get(settings);
        let mut pending = Files::new();
        // Prefer an existing native destination, then the active old file
        // (which may have changed since a manual copy), then a lone copy.
        let native = existing.filter(|_| import.is_none());
        if let Some(data) = native {
            validate(data)?;
        } else if let Some(bytes) = old.get(windows).or_else(|| current.get(windows)) {
            validate(bytes)?;
            pending.insert(settings.into(), bytes.clone());
        } else if let Some(restored) = &import {
            pending.insert(
                settings.into(),
                serde_json::to_vec_pretty(restored).map_err(|_| FAILED)?,
            );
        }
        for (name, bytes) in &old {
            if current.contains_key(name) || name == windows {
                continue;
            }
            if name == Path::new(".windows") && native.is_some() {
                continue;
            }
            if name == Path::new(SIMULATOR) {
                validate(bytes)?;
            }
            pending.insert(name.clone(), bytes.clone());
        }
        let original = existing.filter(|_| import.is_some()).map(Vec::as_slice);
        preserve(root, &old, &current, original)?;
        commit(root, &current, pending)
    }
}
