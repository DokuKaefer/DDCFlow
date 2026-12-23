// Copyright DokuKaefer
// SPDX-License-Identifier: GPL-3.0-only
use std::collections::{BTreeMap, HashSet};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::ToolHelp::*, RemoteDesktop::ProcessIdToSessionId,
        Threading::GetCurrentProcessId,
    },
    UI::WindowsAndMessaging::*,
};

unsafe extern "system" fn collect(hwnd: HWND, data: isize) -> i32 {
    // EnumWindows calls synchronously, with exclusive access to this set.
    unsafe {
        if IsWindowVisible(hwnd) != 0 && IsZoomed(hwnd) != 0 && IsIconic(hwnd) == 0 {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            (*(data as *mut HashSet<u32>)).insert(pid);
        }
    }
    1
}

pub fn snapshot() -> Result<BTreeMap<String, bool>, String> {
    let mut apps = BTreeMap::new();
    let mut large = HashSet::<u32>::new();
    // Return only file names in this Windows session, never command lines or titles.
    unsafe {
        let mut session = 0;
        if ProcessIdToSessionId(GetCurrentProcessId(), &mut session) == 0
            || EnumWindows(Some(collect), &mut large as *mut _ as isize) == 0
        {
            return Err("appReadError".into());
        }
        let handle = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if handle == INVALID_HANDLE_VALUE {
            return Err("appReadError".into());
        }
        let mut p = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(handle, &mut p);
        while more != 0 {
            let mut s = 0;
            if ProcessIdToSessionId(p.th32ProcessID, &mut s) != 0
                && s == session
                && p.th32ProcessID != GetCurrentProcessId()
            {
                let name = String::from_utf16_lossy(&p.szExeFile)
                    .trim_end_matches('\0')
                    .to_lowercase();
                if name.ends_with(".exe") {
                    *apps.entry(name).or_insert(false) |= large.contains(&p.th32ProcessID);
                }
            }
            more = Process32NextW(handle, &mut p);
        }
        CloseHandle(handle);
    }
    if apps.is_empty() {
        return Err("appReadError".into());
    }
    Ok(apps)
}
