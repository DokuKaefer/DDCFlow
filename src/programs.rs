// Copyright DokuKaefer
// SPDX-License-Identifier: GPL-3.0-only
use std::collections::BTreeMap;
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::ToolHelp::*, RemoteDesktop::ProcessIdToSessionId,
        Threading::GetCurrentProcessId,
    },
    UI::WindowsAndMessaging::*,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum State {
    #[default]
    Background,
    Window,
    Maximized,
}

unsafe extern "system" fn collect(hwnd: HWND, data: isize) -> i32 {
    // EnumWindows calls synchronously, with exclusive access to this set.
    unsafe {
        if IsWindowVisible(hwnd) != 0 {
            let state = if IsZoomed(hwnd) != 0 && IsIconic(hwnd) == 0 {
                State::Maximized
            } else if GetWindow(hwnd, GW_OWNER).is_null()
                && GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW == 0
            {
                State::Window
            } else {
                return 1;
            };
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            let current = (*(data as *mut BTreeMap<u32, State>))
                .entry(pid)
                .or_default();
            *current = (*current).max(state);
        }
    }
    1
}

pub fn snapshot() -> Result<BTreeMap<String, State>, String> {
    let mut apps = BTreeMap::<String, State>::new();
    let mut windows = BTreeMap::<u32, State>::new();
    // Return only file names in this Windows session, never command lines or titles.
    unsafe {
        let mut session = 0;
        if ProcessIdToSessionId(GetCurrentProcessId(), &mut session) == 0
            || EnumWindows(Some(collect), &mut windows as *mut _ as isize) == 0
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
                let end = p
                    .szExeFile
                    .iter()
                    .position(|&v| v == 0)
                    .unwrap_or(p.szExeFile.len());
                let name = String::from_utf16_lossy(&p.szExeFile[..end]).to_lowercase();
                if name.ends_with(".exe") {
                    let state = apps.entry(name).or_default();
                    *state =
                        (*state).max(windows.get(&p.th32ProcessID).copied().unwrap_or_default());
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
