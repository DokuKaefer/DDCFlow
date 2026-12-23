// Copyright DokuKaefer
// SPDX-License-Identifier: GPL-3.0-only
use std::{fs, io, path::Path};

use windows::{
    Win32::{
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoUninitialize, IPersistFile,
        },
        UI::Shell::{IShellLinkW, ShellLink},
    },
    core::{HSTRING, Interface},
};

const FAILED: &str = "shortcutFailed";

fn filename(name: &str) -> String {
    let safe = name
        .trim()
        .chars()
        .take(48)
        .map(|c| {
            if c.is_control() || r#"<>:"/\|?*"#.contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect::<String>();
    format!("DDCFlow Rust - {}.lnk", safe.trim_end_matches([' ', '.']))
}

fn with_shell_link(
    f: impl FnOnce(&IShellLinkW, IPersistFile) -> windows::core::Result<()>,
) -> windows::core::Result<()> {
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            // SAFETY: the guard stays on the calling thread, after all COM objects are dropped.
            unsafe { CoUninitialize() };
        }
    }
    // SAFETY: each successful initialization, including S_FALSE, owns exactly one guard.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let _guard = Apartment;
    // SAFETY: the Shell Link object implements IShellLinkW. It never leaves this apartment.
    let link: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)? };
    f(&link, link.cast()?)
}

fn create(folder: &Path, exe: &Path, id: &str, name: &str) -> Result<String, &'static str> {
    if id.is_empty()
        || id.len() > 128
        || !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        || name.trim().is_empty()
    {
        return Err(FAILED);
    }
    let file = filename(name);
    let workdir = exe.parent().ok_or(FAILED)?;
    let temp = tempfile::tempdir().map_err(|_| FAILED)?;
    let staged = temp.path().join("profile.lnk");
    // SAFETY: Windows receives valid, null-terminated strings. No shell is invoked.
    with_shell_link(|link, persist| unsafe {
        let target = HSTRING::from(exe);
        link.SetPath(&target)?;
        link.SetWorkingDirectory(&HSTRING::from(workdir))?;
        link.SetIconLocation(&target, 0)?;
        link.SetArguments(&HSTRING::from(format!("--profile-id {id}")))?;
        persist.Save(&HSTRING::from(staged.as_path()), true)
    })
    .map_err(|_| FAILED)?;
    // Save atomically without replacing a user's existing link (or a collision after sanitizing).
    let bytes = fs::read(staged).map_err(|_| FAILED)?;
    crate::store::write(&folder.join(&file), &bytes, false).map_err(|e| {
        if e.kind() == io::ErrorKind::AlreadyExists {
            "shortcutExists"
        } else {
            FAILED
        }
    })?;
    Ok(file)
}

pub fn desktop(id: &str, name: &str) -> Result<(), &'static str> {
    let mut buf = [0u16; 260];
    unsafe {
        use windows_sys::Win32::UI::Shell::{CSIDL_DESKTOPDIRECTORY, SHGetFolderPathW};
        if SHGetFolderPathW(
            std::ptr::null_mut(),
            CSIDL_DESKTOPDIRECTORY as i32,
            std::ptr::null_mut(),
            0,
            buf.as_mut_ptr(),
        ) != 0
        {
            return Err(FAILED);
        }
    }
    let folder = String::from_utf16_lossy(&buf);
    create(
        Path::new(folder.trim_end_matches(char::from(0))),
        &std::env::current_exe().map_err(|_| FAILED)?,
        id,
        name,
    )?;
    Ok(())
}
