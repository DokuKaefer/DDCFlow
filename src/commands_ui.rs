use super::*;
use windows_sys::Win32::System::{DataExchange::*, Memory::*};
const PREVIEW: usize = 0x46525101;
pub fn forward(hwnd: HWND, args: &[String]) {
    let Ok(mut data) = serde_json::to_vec(&args) else {
        return;
    };
    if data.len() > 8192 {
        return;
    }
    let packet = COPYDATASTRUCT {
        dwData: PREVIEW,
        cbData: data.len() as u32,
        lpData: data.as_mut_ptr().cast(),
    };
    unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_COPYDATA,
            0,
            (&packet as *const COPYDATASTRUCT) as isize,
            SMTO_ABORTIFHUNG,
            3000,
            null_mut(),
        );
    }
}
pub fn incoming(lp: isize) -> isize {
    if lp == 0 {
        return 0;
    }
    let packet = unsafe { &*(lp as *const COPYDATASTRUCT) };
    if packet.dwData != PREVIEW || packet.cbData > 8192 || packet.lpData.is_null() {
        return 0;
    }
    let data =
        unsafe { std::slice::from_raw_parts(packet.lpData.cast::<u8>(), packet.cbData as usize) };
    let Ok(args) = serde_json::from_slice::<Vec<String>>(data) else {
        return 0;
    };
    if args.len() > 128 {
        return 0;
    }
    event(|a| {
        if args.is_empty() {
            a.action(Act::Open)?;
        } else if a.dialog.is_some() || a.nav_dirty {
            return Err("trayLocked");
        } else {
            // Forwarded profiles keep their mandatory decision in the target
            // preview. Power requests continue to use their own device dialog.
            let profile = matches!(args.as_slice(),[flag,_] if matches!(flag.as_str(),"--profile"|"--profile-id"));
            if args == ["--diagnose"] || commands::power_args(&args).is_some() {
                a.action(Act::Open)?;
            } else if !profile
                && a.real
                && (!a.can_automate() || !a.confirm(a.t("appOpen"), a.t("warn")))
            {
                return Err("declined");
            }
            a.run_cli(&args, true)?;
        }
        Ok(true)
    });
    1
}
pub fn copy(hwnd: HWND, s: &str) -> Check<()> {
    let data = wide(s);
    unsafe {
        let block = GlobalAlloc(GMEM_MOVEABLE, data.len() * 2);
        if block.is_null() {
            return Err("apiCopyError");
        }
        let p = GlobalLock(block).cast::<u16>();
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(data.as_ptr(), p, data.len());
            GlobalUnlock(block);
            if OpenClipboard(hwnd) != 0 {
                let ok = EmptyClipboard() != 0 && !SetClipboardData(13, block).is_null();
                CloseClipboard();
                if ok {
                    return Ok(());
                }
            }
        }
        GlobalFree(block);
    }
    Err("apiCopyError")
}
