// Copyright DokuKaefer
// SPDX-License-Identifier: GPL-3.0-only
//! Windows monitor enumeration. A physical handle never survives the operation
//! that opened it. Re-resolve the EDID identity before every write.
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    mem::size_of,
    ptr::{null, null_mut},
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Devices::Display::*,
    Foundation::{GetLastError, HANDLE, RECT},
    Graphics::Gdi::*,
};
use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

#[derive(Default, Serialize, Debug, Clone)]
pub struct Display {
    // A readback is session-local and can become stale. Never infer it from a write.
    #[serde(skip)]
    pub power: Option<u32>,
    pub id: String,
    pub model: String,
    pub unit_code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edid_info: Option<EdidInfo>,
    pub number: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub input: Option<u32>,
    // A successful SetVCPFeature does not confirm the signal on the other input.
    #[serde(skip)]
    pub input_requested: bool,
    pub ports: Vec<u8>,
    pub brightness: Option<u8>,
    pub contrast: Option<u8>,
    pub volume: Option<u8>,
    pub blocked: bool,
}
impl Display {
    #[cfg(test)]
    pub fn redact(&mut self) {
        self.id.clear();
        self.edid_info = None;
        self.unit_code.clear()
    }
}

// A following wheel batch can arrive while a panel is still applying the last value.
// Keep only recent deadlines, never monitor handles. Different panels run in parallel.
const SETTLE: Duration = Duration::from_millis(80);
#[derive(Default)]
struct RecentWrites(HashMap<String, Instant>);
impl RecentWrites {
    fn record(&mut self, id: &str, now: Instant) {
        self.0.retain(|_, deadline| *deadline > now);
        self.0.insert(id.to_owned(), now + SETTLE);
    }
    fn pause(&self, id: &str, now: Instant) -> Duration {
        self.0
            .get(id)
            .map(|d| d.saturating_duration_since(now))
            .unwrap_or_default()
    }
}
static RECENT: LazyLock<Mutex<RecentWrites>> = LazyLock::new(Default::default);

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum ReadFailure {
    System { windows: u32 },
    Invalid { current: u32, max: u32 },
}
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum DdcFailure {
    Read {
        code: u8,
        attempts: usize,
        #[serde(flatten)]
        reason: ReadFailure,
    },
    Write {
        code: u8,
        windows: u32,
    },
}

fn read_control(
    code: u8,
    mut read: impl FnMut() -> Result<(u32, u32), u32>,
    mut pause: impl FnMut(Duration),
) -> Result<(u32, u32), DdcFailure> {
    let delays = [60, 120];
    let mut retries = delays.into_iter();
    loop {
        let reason = match read() {
            Ok((v, m)) if (1..=65535).contains(&m) && v <= m => return Ok((v, m)),
            Ok((current, max)) => ReadFailure::Invalid { current, max },
            Err(windows) => ReadFailure::System { windows },
        };
        let Some(delay) = retries.next() else {
            return Err(DdcFailure::Read {
                code,
                attempts: 1 + delays.len(),
                reason,
            });
        };
        pause(Duration::from_millis(delay));
    }
}

struct Physical {
    raw: usize,
    info: Display,
}
impl Physical {
    fn handle(&self) -> HANDLE {
        self.raw as HANDLE
    }
    fn read(&self, code: u8) -> Result<(u32, u32), u32> {
        let (mut value, mut max) = (0, 0);
        // SAFETY: this object's valid handle has exactly one owner and both
        // outputs live until the call returns. The feature type is optional.
        let ok = unsafe {
            GetVCPFeatureAndVCPFeatureReply(self.handle(), code, null_mut(), &mut value, &mut max)
        };
        if ok == 0 {
            // SAFETY: capture this thread's error immediately after the failed call.
            Err(unsafe { GetLastError() })
        } else {
            Ok((value, max))
        }
    }
    fn control(&self, code: u8) -> Result<(u32, u32), DdcFailure> {
        // Release the lock before waiting so another monitor can read or finish a write.
        let delay = RECENT.lock().unwrap().pause(&self.info.id, Instant::now());
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
        read_control(code, || self.read(code), std::thread::sleep)
    }
    fn percent(&self, code: u8) -> Option<u8> {
        let (v, max) = self.control(code).ok()?;
        Some(((v * 100 + max / 2) / max) as u8)
    }
    fn capabilities_text(&self) -> String {
        let mut len = 0;
        // SAFETY: length includes the null terminator. Refuse unreasonable
        // lengths and pass the full initialized buffer to the Windows API.
        if unsafe { GetCapabilitiesStringLength(self.handle(), &mut len) } == 0
            || !(1..=65536).contains(&len)
        {
            return String::new();
        }
        let mut data = vec![0u8; len as usize];
        if unsafe { CapabilitiesRequestAndCapabilitiesReply(self.handle(), data.as_mut_ptr(), len) }
            == 0
        {
            return String::new();
        }
        String::from_utf8_lossy(&data).into_owned()
    }
    fn query(&mut self, mode: Mode) {
        if self.info.blocked {
            return;
        }
        match mode {
            Mode::Brightness => self.info.brightness = self.percent(0x10),
            Mode::Quick => {
                self.info.input = self.read(0x60).ok().map(|p| p.0);
                self.info.brightness = self.percent(0x10);
                self.info.contrast = self.percent(0x12);
                self.info.volume = self.percent(0x62);
            }
            Mode::Ports => self.info.ports = inputs(&self.capabilities_text()),
        }
    }
    fn write(&self, code: u8, value: u32) -> Result<(), DdcFailure> {
        // SAFETY: only typed controls and validated power requests reach this call.
        if unsafe { SetVCPFeature(self.handle(), code, value) } == 0 {
            // SAFETY: this is the error for the failed write on this thread.
            return Err(DdcFailure::Write {
                code,
                windows: unsafe { GetLastError() },
            });
        }
        if code != 0x60 {
            RECENT.lock().unwrap().record(&self.info.id, Instant::now());
        }
        Ok(())
    }
}
impl Drop for Physical {
    fn drop(&mut self) {
        // SAFETY: never duplicate or close this physical handle elsewhere.
        unsafe {
            DestroyPhysicalMonitor(self.handle());
        }
    }
}

// Keep top-level feature numbers separate from nested enumerated values.
fn vcp_list(caps: &str) -> Vec<u8> {
    let lower = caps.to_ascii_lowercase();
    let Some((_, tail)) = lower.split_once("vcp(") else {
        return vec![];
    };
    let mut list = std::collections::BTreeSet::new();
    let mut depth = 0;
    let mut digits = String::new();
    for ch in tail.chars().chain([')']) {
        if ch.is_ascii_hexdigit() {
            digits.push(ch);
            continue;
        }
        if depth == 0
            && digits.len() <= 2
            && let Ok(code) = u8::from_str_radix(&digits, 16)
        {
            list.insert(code);
        }
        digits.clear();
        match ch {
            '(' => depth += 1,
            ')' if depth == 0 => break,
            ')' => depth -= 1,
            _ => (),
        }
    }
    list.into_iter().collect()
}

use monitor_core::commands::{Power, PowerCommand};
use monitor_core::workspace::Check;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerResult {
    Read(u32),
    Confirmed(Power),
    Sent,
    SentUnreachable,
}

impl PowerResult {
    pub fn reading(self) -> Option<u32> {
        match self {
            Self::Read(v) => Some(v),
            Self::Confirmed(p) => Some(p as u32),
            Self::Sent | Self::SentUnreachable => None,
        }
    }
    pub fn message(self) -> &'static str {
        match self {
            Self::Read(1) => "powerReadOn",
            Self::Read(2) => "powerReadStandby",
            Self::Read(3) => "powerReadSuspend",
            Self::Read(4) => "powerReadOff",
            Self::Read(_) => "powerUnknown",
            Self::Confirmed(Power::On) => "powerConfirmedOn",
            Self::Confirmed(Power::Standby) => "powerConfirmedStandby",
            Self::Confirmed(Power::Off) => "powerConfirmedOff",
            Self::Sent => "powerSent",
            Self::SentUnreachable => "powerSentUnreachable",
        }
    }
}

// Both transports share the same one-shot transaction. A successful driver
// call is only an acknowledgement of sending, never of the resulting state.
pub fn power_transaction(
    command: PowerCommand,
    read: impl Fn() -> Option<u32>,
    supported: impl FnOnce(Power) -> bool,
    valid: impl Fn() -> bool,
    write: impl FnOnce(Power) -> bool,
) -> Check<PowerResult> {
    if !valid() {
        return Err("monitorMissing");
    }
    let current = read().ok_or("powerUnreachable")?;
    if !(1..=4).contains(&current) {
        return Err("powerUnknown");
    }
    if !valid() {
        return Err("monitorMissing");
    }
    let PowerCommand::Set(target) = command else {
        return Ok(PowerResult::Read(current));
    };
    if current == target as u32 {
        return Ok(PowerResult::Confirmed(target));
    }
    if !supported(target) {
        return Err("powerUnsupported");
    }
    if !valid() {
        return Err("monitorMissing");
    }
    if !write(target) {
        return Err("powerFailed");
    }
    if !valid() {
        return Ok(PowerResult::SentUnreachable);
    }
    Ok(match read() {
        Some(v) if v == target as u32 && valid() => PowerResult::Confirmed(target),
        Some(_) => PowerResult::Sent,
        None => PowerResult::SentUnreachable,
    })
}

fn matches_scan<'a>(
    expected: &[Display],
    actual: impl ExactSizeIterator<Item = &'a Display>,
) -> bool {
    expected.len() == actual.len()
        && actual.zip(expected).all(|(d, e)| {
            monitor_core::migration::private_key(&d.id) == e.id
                && d.number == e.number
                && d.model == e.model
                && (d.x, d.y, d.width, d.height, d.blocked)
                    == (e.x, e.y, e.width, e.height, e.blocked)
        })
}

pub fn power(
    id: &str,
    expected: &[Display],
    layout: &str,
    command: PowerCommand,
) -> Check<PowerResult> {
    let valid = || layout != "[]" && layout == layout_key();
    if !valid() {
        return Err("monitorMissing");
    }
    let list = enumerate().map_err(|_| "powerUnreachable")?;
    // A replacement on the same connector may leave the Windows layout unchanged.
    // Recheck the entire set used to resolve names and model aliases.
    if !matches_scan(expected, list.iter().map(|p| &p.info)) {
        return Err("monitorMissing");
    }
    let mut matches = list.iter().filter(|p| p.info.id == id);
    let p = matches.next().ok_or("monitorMissing")?;
    if matches.next().is_some() || p.info.blocked {
        return Err("monitorMissing");
    }
    power_transaction(
        command,
        || p.read(0xd6).ok().map(|(v, _)| v),
        |target| feature_values(&p.capabilities_text(), "d6").contains(&(target as u8)),
        valid,
        |target| p.write(0xd6, target as u32).is_ok(),
    )
}

pub struct Reader(Physical);
impl Reader {
    pub fn open(id: &str) -> Result<Self, String> {
        enumerate()?
            .into_iter()
            .find(|p| p.info.id == id && !p.info.blocked)
            .map(Self)
            .ok_or_else(|| "disconnected".into())
    }
    pub fn features(&self) -> Vec<u8> {
        vcp_list(&self.0.capabilities_text())
    }
    pub fn read(&self, code: u8) -> Result<(u32, u32), u32> {
        self.0.read(code)
    }
}

#[test]
fn separates_vcp_features_from_enumerated_values() {
    assert_eq!(
        vcp_list("(vcp(10 12 60(01 03 0F 11) 62 D6(01 04) 10) mccs_ver(2.2))"),
        vec![16, 18, 96, 98, 214]
    );
    assert!(vcp_list("model(60)").is_empty());
    assert_eq!(vcp_list("VCP(DF 99 1000 60(11 12"), vec![96, 153, 223]);
}

fn inputs(caps: &str) -> Vec<u8> {
    feature_values(caps, "60")
}
fn feature_values(caps: &str, feature: &str) -> Vec<u8> {
    let lower = caps.to_ascii_lowercase();
    let Some((_, tail)) = lower.split_once("vcp(") else {
        return vec![];
    };
    let mut list = vec![];
    let mut depth = 0;
    let mut digits = String::new();
    let mut source = false;
    for ch in tail.chars() {
        if ch.is_ascii_hexdigit() {
            digits.push(ch);
            continue;
        }
        if depth == 0 && !digits.is_empty() {
            source = digits == feature
        }
        if depth == 1
            && source
            && let Ok(v @ 1..=255) = u8::from_str_radix(&digits, 16)
            && !list.contains(&v)
        {
            list.push(v)
        }
        digits.clear();
        match ch {
            '(' => depth += 1,
            ')' if depth == 0 || (depth == 1 && source) => break,
            ')' => depth -= 1,
            _ => (),
        }
    }
    list
}
fn wide(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|v| *v == 0).unwrap_or(s.len())])
}
fn edid_header(bytes: &[u8]) -> bool {
    bytes.len() >= 128
        && bytes[0] == 0
        && bytes[7] == 0
        && bytes[1..7].iter().all(|v| *v == u8::MAX)
}

// Optional details from the cached Windows EDID. A broken checksum must
// never change a saved monitor's identity or require another DDC request.
#[derive(Debug, Serialize, Clone)]
pub struct EdidInfo {
    pub manufacturer: Option<String>,
    pub year: Option<u16>,
    pub week: Option<u8>,
    pub model_year: bool,
    pub size_cm: Option<(u8, u8)>,
}

fn edid_info(bytes: &[u8]) -> Option<EdidInfo> {
    if !edid_header(bytes)
        || bytes[18] != 1
        || bytes[..128].iter().copied().fold(0u8, u8::wrapping_add) != 0
    {
        return None;
    }
    let vendor = u16::from_be_bytes([bytes[8], bytes[9]]);
    let letters = [10, 5, 0].map(|shift| ((vendor >> shift) & 31) as u8);
    let manufacturer = (vendor < 0x8000 && letters.iter().all(|n| (1..=26).contains(n)))
        .then(|| letters.map(|n| (b'@' + n) as char).into_iter().collect());
    // EDID 1.4 distinguishes a model year from the manufacturing date.
    let model_year = bytes[19] >= 4 && bytes[16] == 255;
    let year = ((bytes[16] <= 54 || model_year) && (bytes[19] < 4 || bytes[17] >= 16))
        .then(|| 1990 + u16::from(bytes[17]));
    let week = (year.is_some() && (1..=54).contains(&bytes[16])).then_some(bytes[16]);
    // A single non-zero dimension encodes an aspect ratio in EDID 1.4.
    let size_cm = (bytes[21] != 0 && bytes[22] != 0).then_some((bytes[21], bytes[22]));
    Some(EdidInfo {
        manufacturer,
        year,
        week,
        model_year,
        size_cm,
    })
}

fn edid(bytes: &[u8]) -> (String, String) {
    if !edid_header(bytes) {
        return Default::default();
    }
    let field = |tag: u8| {
        bytes[54..126]
            .as_chunks::<18>()
            .0
            .iter()
            .find(|b| b[..4] == [0, 0, 0, tag])
            .map(|b| {
                String::from_utf8_lossy(&b[5..18])
                    .trim_matches(|c: char| c.is_whitespace() || c == '\0')
                    .to_string()
            })
            .unwrap_or_default()
    };
    let mut unit_code = field(0xff);
    let num = u32::from_le_bytes(bytes[12..16].try_into().unwrap());
    if unit_code.is_empty() && num != 0 && num != u32::MAX {
        unit_code = num.to_string()
    }
    (field(0xfc), unit_code)
}

fn identity(path: &str, number: String, rect: RECT) -> Display {
    let mut d = Display {
        number,
        x: rect.left,
        y: rect.top,
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
        ..Default::default()
    };
    let parts = path.split('#').collect::<Vec<_>>();
    if parts.len() < 3 {
        d.blocked = true;
        return d;
    }
    let key = format!(
        r"SYSTEM\CurrentControlSet\Enum\DISPLAY\{}\{}\Device Parameters",
        parts[1], parts[2]
    );
    let bytes = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(key)
        .and_then(|k| k.get_raw_value("EDID"));
    if let Ok(b) = bytes {
        (d.model, d.unit_code) = edid(&b.bytes);
        d.edid_info = edid_info(&b.bytes);
    }
    if d.model.is_empty() {
        d.model = parts[1].to_owned()
    }
    d.id = if d.unit_code.is_empty() {
        format!("path:{}:{}", parts[1], parts[2])
    } else {
        format!("edid:{}:{}", parts[1], d.unit_code)
    };
    d
}
unsafe extern "system" fn collect(h: HMONITOR, _: HDC, _: *mut RECT, ctx: isize) -> i32 {
    // SAFETY: EnumDisplayMonitors invokes this synchronously with a pointer
    // to enumerate's Vec. Win32 buffers declare the exact allocated size.
    let out = unsafe { &mut *(ctx as *mut Vec<Physical>) };
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if unsafe { GetMonitorInfoW(h, &mut info.monitorInfo) } == 0 {
        return 1;
    }
    let mut device = DISPLAY_DEVICEW {
        cb: size_of::<DISPLAY_DEVICEW>() as u32,
        ..Default::default()
    };
    let mut paths = Vec::new();
    for index in 0..32 {
        if unsafe { EnumDisplayDevicesW(info.szDevice.as_ptr(), index, &mut device, 1) } == 0 {
            break;
        }
        if device.StateFlags & 1 != 0 {
            paths.push(wide(&device.DeviceID))
        }
    }
    let mut count = 0;
    if unsafe { GetNumberOfPhysicalMonitorsFromHMONITOR(h, &mut count) } == 0
        || !(1..=32).contains(&count)
    {
        return 1;
    }
    let mut physical = vec![PHYSICAL_MONITOR::default(); count as usize];
    if unsafe { GetPhysicalMonitorsFromHMONITOR(h, count, physical.as_mut_ptr()) } == 0 {
        return 1;
    }
    let number = wide(&info.szDevice)
        .trim_start_matches(r"\\.\DISPLAY")
        .to_owned();
    for (i, p) in physical.into_iter().enumerate() {
        let path = paths.get(i).map_or("", String::as_str);
        let mut d = identity(path, number.clone(), info.monitorInfo.rcMonitor);
        // Never infer mapping between a cloned logical display and multiple panels.
        d.blocked |= count != 1 || paths.len() != 1;
        if d.blocked {
            d.id = format!("blocked:{number}:{i}")
        }
        if d.model.is_empty() {
            let name = p.szPhysicalMonitorDescription;
            d.model = wide(&name)
        }
        out.push(Physical {
            raw: p.hPhysicalMonitor as usize,
            info: d,
        });
    }
    1
}
// The GDI suffix and path priority need not match Settings. Order the
// connectors by their target IDs. Never use these labels for DDC writes.
fn active_paths() -> Vec<(String, u32, i32, i32, u32, u32)> {
    #[cfg(test)]
    panic_if_hardware_requested();
    for _ in 0..3 {
        let (mut n, mut m) = (0, 0);
        // SAFETY: supply initialized arrays of the lengths returned by Windows.
        if unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut n, &mut m) } != 0 {
            return vec![];
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); n as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); m as usize];
        let result = unsafe {
            QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut n,
                paths.as_mut_ptr(),
                &mut m,
                modes.as_mut_ptr(),
                null_mut(),
            )
        };
        if result == 122 {
            continue;
        }
        if result != 0 {
            return vec![];
        }
        let mut data = vec![];
        for path in &paths[..n as usize] {
            let source = path.sourceInfo;
            let mut query = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
                header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                    r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                    size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                    adapterId: source.adapterId,
                    id: source.id,
                },
                ..Default::default()
            };
            // SAFETY: the header identifies this source-name buffer. Without
            // virtual mode awareness, modeInfoIdx is the active union member.
            if unsafe { DisplayConfigGetDeviceInfo(&mut query.header) } != 0 {
                return vec![];
            }
            let Some(mode) = modes.get(unsafe { source.Anonymous.modeInfoIdx } as usize) else {
                return vec![];
            };
            if mode.infoType != DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE {
                return vec![];
            }
            let s = unsafe { mode.Anonymous.sourceMode };
            let gdi = wide(&query.viewGdiDeviceName);
            data.push((
                gdi.trim_start_matches(r"\\.\DISPLAY").to_owned(),
                path.targetInfo.id,
                s.position.x,
                s.position.y,
                s.width,
                s.height,
            ));
        }
        data.sort_by_key(|v| v.1);
        return data;
    }
    vec![]
}
pub fn layout_key() -> String {
    format!("{:?}", active_paths())
}

pub fn identify() {
    #[cfg(test)]
    panic_if_hardware_requested();
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    // Non-activating, transient windows on a dedicated thread. No DDC writes.
    std::thread::spawn(|| {
        let monitors = active_paths();
        let mut windows = Vec::new();
        // SAFETY: class STATIC belongs to user32. Windows and font are
        // created, used and destroyed entirely on this thread.
        unsafe {
            let font = CreateFontW(
                -90,
                0,
                0,
                0,
                700,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                windows_sys::w!("Segoe UI"),
            );
            for (i, (_, _, x, y, w, h)) in monitors.iter().enumerate() {
                let title = format!("{}\0", i + 1).encode_utf16().collect::<Vec<_>>();
                let hwnd = CreateWindowExW(
                    WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                    windows_sys::w!("STATIC"),
                    title.as_ptr(),
                    WS_POPUP | 0x201,
                    x + (*w as i32 - 156) / 2,
                    y + (*h as i32 - 122) / 2,
                    156,
                    122,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null(),
                );
                if !hwnd.is_null() {
                    SendMessageW(hwnd, WM_SETFONT, font as usize, 0);
                    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    UpdateWindow(hwnd);
                    windows.push(hwnd);
                }
            }
            let start = std::time::Instant::now();
            while start.elapsed().as_millis() < 2200 {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                    DispatchMessageW(&msg);
                }
                std::thread::sleep(std::time::Duration::from_millis(32));
            }
            for hwnd in windows {
                DestroyWindow(hwnd);
            }
            if !font.is_null() {
                DeleteObject(font);
            }
        }
    });
}

fn enumerate() -> Result<Vec<Physical>, String> {
    #[cfg(test)]
    panic_if_hardware_requested();
    let mut panels = Vec::<Physical>::new();
    // SAFETY: the callback borrows the vector only during enumeration.
    if unsafe {
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(collect),
            &mut panels as *mut _ as isize,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error().to_string());
    }
    let order = active_paths();
    for p in &mut panels {
        if let Some((i, (_, _, x, y, w, h))) =
            order.iter().enumerate().find(|(_, v)| v.0 == p.info.number)
        {
            p.info.number = (i + 1).to_string();
            p.info.x = *x;
            p.info.y = *y;
            p.info.width = *w as i32;
            p.info.height = *h as i32;
        }
    }
    let mut known = HashSet::new();
    let mut duplicates = HashSet::new();
    for p in &panels {
        if !known.insert(p.info.id.clone()) {
            duplicates.insert(p.info.id.clone());
        }
    }
    for p in &mut panels {
        if duplicates.contains(&p.info.id) {
            p.info.blocked = true;
            p.info.id = format!("blocked:{}", p.info.number)
        }
    }
    panels.sort_by_key(|p| (p.info.y, p.info.x));
    Ok(panels)
}
#[derive(Clone, Copy)]
enum Mode {
    Brightness,
    Quick,
    Ports,
}
fn query_parallel(
    monitors: &mut [Physical],
    mode: Mode,
    select: impl Fn(&Display) -> bool,
) -> Result<(), String> {
    std::thread::scope(|scope| {
        let jobs = monitors
            .iter_mut()
            .filter(|m| !m.info.blocked && select(&m.info))
            .map(|m| scope.spawn(move || m.query(mode)))
            .collect::<Vec<_>>();
        let mut ok = true;
        for job in jobs {
            ok &= job.join().is_ok();
        }
        ok.then_some(()).ok_or_else(|| "DDC/CI".to_string())
    })
}
fn displays(monitors: Vec<Physical>) -> Vec<Display> {
    monitors
        .into_iter()
        .map(|mut p| std::mem::take(&mut p.info))
        .collect()
}
pub fn scan_brightness() -> Result<Vec<Display>, String> {
    let mut monitors = enumerate()?;
    query_parallel(&mut monitors, Mode::Brightness, |_| true)?;
    Ok(displays(monitors))
}
pub fn scan_cached(known: &[String], finding_ports: impl FnOnce()) -> Result<Vec<Display>, String> {
    let mut monitors = enumerate()?;
    query_parallel(&mut monitors, Mode::Quick, |_| true)?;
    let needed =
        |d: &Display| !d.blocked && !known.contains(&monitor_core::migration::private_key(&d.id));
    if monitors.iter().any(|m| needed(&m.info)) {
        finding_ports();
        query_parallel(&mut monitors, Mode::Ports, needed)?;
    }
    for m in &mut monitors {
        if let Some(i @ 1..=255) = m.info.input
            && !m.info.ports.contains(&(i as u8))
        {
            m.info.ports.push(i as u8);
        }
    }
    Ok(displays(monitors))
}

#[derive(Clone, Deserialize, Default)]
pub struct Change {
    pub id: String,
    pub input: Option<u8>,
    pub brightness: Option<u8>,
    pub contrast: Option<u8>,
    pub volume: Option<u8>,
}
fn validate(changes: &[Change]) -> bool {
    let mut ids = HashSet::new();
    !changes.is_empty()
        && changes.iter().all(|c| {
            !c.id.is_empty()
                && ids.insert(&c.id)
                && c.input != Some(0)
                && [c.brightness, c.contrast, c.volume]
                    .into_iter()
                    .flatten()
                    .all(|p| p <= 100)
                && (c.input.is_some()
                    || c.brightness.is_some()
                    || c.contrast.is_some()
                    || c.volume.is_some())
        })
}
#[derive(Serialize)]
pub struct Outcome {
    pub id: String,
    #[serde(skip)]
    pub levels: [Option<(u8, u8)>; 3],
    pub error: Option<DdcFailure>,
}
// Read all requested levels before the first write. Keep each successful
// result even when a later control or the final input switch fails.
fn apply_levels(
    change: &Change,
    levels: &mut [Option<(u8, u8)>; 3],
    mut read: impl FnMut(u8) -> Result<(u32, u32), DdcFailure>,
    mut write: impl FnMut(u8, u32) -> Result<(), DdcFailure>,
) -> Result<(), DdcFailure> {
    let mut plan = vec![];
    for (field, (code, percentage)) in [
        (0x10, change.brightness),
        (0x12, change.contrast),
        (0x62, change.volume),
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(p) = percentage {
            let (raw, max) = read(code)?;
            let target = (u32::from(p) * max + 50) / 100;
            plan.push((field, code, raw, target, max));
        }
    }
    for (field, code, raw, target, max) in plan {
        if raw != target {
            write(code, target)?;
        }
        let percent = |value: u32| ((value * 100 + max / 2) / max) as u8;
        levels[field] = Some((percent(raw), percent(target)));
    }
    Ok(())
}

pub fn apply(changes: Vec<Change>) -> Result<Vec<Outcome>, String> {
    if !validate(&changes) {
        return Err("invalid".into());
    }
    let mut available = enumerate()?;
    // Resolve every target before the first source change can mutate the topology.
    let mut plan = Vec::new();
    for change in changes {
        let Some(i) = available
            .iter()
            .position(|p| !p.info.blocked && p.info.id == change.id)
        else {
            return Err("disconnected".into());
        };
        plan.push((available.swap_remove(i), change));
    }
    apply_batch(plan, Physical::control, Physical::write)
}

// Keep the original handles for the whole batch. A source change can
// disconnect other displays on the same connection, so finish the level
// phase on every target before starting any input changes.
fn apply_batch<P: Send>(
    plan: Vec<(P, Change)>,
    read: impl Fn(&P, u8) -> Result<(u32, u32), DdcFailure> + Sync,
    write: impl Fn(&P, u8, u32) -> Result<(), DdcFailure> + Sync,
) -> Result<Vec<Outcome>, String> {
    let mut work: Vec<_> = plan
        .into_iter()
        .map(|(panel, c)| {
            let outcome = Outcome {
                id: c.id.clone(),
                levels: [None; 3],
                error: None,
            };
            (panel, c, outcome)
        })
        .collect();
    std::thread::scope(|scope| {
        let mut jobs = vec![];
        for (panel, c, out) in &mut work {
            if c.brightness.is_none() && c.contrast.is_none() && c.volume.is_none() {
                continue;
            }
            let (read, write) = (&read, &write);
            jobs.push(scope.spawn(move || {
                out.error = apply_levels(
                    c,
                    &mut out.levels,
                    |code| read(panel, code),
                    |code, v| write(panel, code, v),
                )
                .err();
            }));
        }
        jobs.into_iter()
            .try_for_each(|job| job.join().map_err(|_| "DDC/CI".to_string()))
    })?;
    std::thread::scope(|scope| {
        let mut jobs = vec![];
        for (panel, c, out) in &mut work {
            if let Some(input) = c.input
                && out.error.is_none()
            {
                let write = &write;
                jobs.push(scope.spawn(move || {
                    out.error = write(panel, 0x60, u32::from(input)).err();
                }));
            }
        }
        jobs.into_iter()
            .try_for_each(|job| job.join().map_err(|_| "DDC/CI".to_string()))
    })?;
    Ok(work.into_iter().map(|(_, _, out)| out).collect())
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Control {
    Brightness,
    Contrast,
    Volume,
}

#[derive(Deserialize)]
pub struct Adjustment {
    pub ids: Vec<String>,
    pub field: Control,
    pub delta: i16,
    pub toggle: Option<[u8; 2]>,
    pub layout: String,
}

#[derive(Serialize)]
pub struct Adjusted {
    pub id: String,
    pub value: Result<(u8, u8), DdcFailure>,
}

fn next_percent(current: u8, delta: i16, toggle: Option<[u8; 2]>) -> u8 {
    if let Some([a, b]) = toggle {
        if current.abs_diff(a) < current.abs_diff(b) {
            b
        } else {
            a
        }
    } else {
        (i32::from(current) + i32::from(delta)).clamp(0, 100) as u8
    }
}

// Both closures run at most once. Only the read helper retries, so a relative
// step or a middle-click toggle cannot be applied twice.
fn adjust_control(
    delta: i16,
    toggle: Option<[u8; 2]>,
    read: impl FnOnce() -> Result<(u32, u32), DdcFailure>,
    write: impl FnOnce(u32) -> Result<(), DdcFailure>,
) -> Result<(u8, u8), DdcFailure> {
    let (raw, max) = read()?;
    let current = ((raw * 100 + max / 2) / max) as u8;
    let next = next_percent(current, delta, toggle);
    let target = (u32::from(next) * max + 50) / 100;
    if target != raw {
        write(target)?;
    }
    Ok((current, ((target * 100 + max / 2) / max) as u8))
}

pub fn adjust(request: Adjustment) -> Result<Vec<Adjusted>, String> {
    let Adjustment {
        ids,
        field,
        delta,
        toggle,
        layout,
    } = request;
    let code = match field {
        Control::Brightness => 0x10,
        Control::Contrast => 0x12,
        Control::Volume => 0x62,
    };
    if ids.is_empty()
        || toggle.is_some_and(|[a, b]| a > 100 || b > 100 || a == b || delta != 0)
        || (toggle.is_none() && (delta == 0 || !(-100..=100).contains(&delta)))
    {
        return Err("invalid".into());
    }
    let panels = enumerate()?
        .into_iter()
        .filter(|p| !p.info.blocked && ids.contains(&p.info.id))
        .collect::<Vec<_>>();
    if panels.len() != ids.len() || layout_key() != layout {
        return Err("disconnected".into());
    }
    let tasks = panels
        .into_iter()
        .map(|panel| {
            std::thread::spawn(move || {
                let value = adjust_control(
                    delta,
                    toggle,
                    || panel.control(code),
                    |value| panel.write(code, value),
                );
                Adjusted {
                    id: panel.info.id.clone(),
                    value,
                }
            })
        })
        .collect::<Vec<_>>();
    tasks
        .into_iter()
        .map(|t| t.join().map_err(|_| "DDC/CI".to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_profile_finishes_levels_before_one_input_attempt() {
        let c = Change {
            brightness: Some(0),
            contrast: None,
            volume: Some(100),
            input: Some(17),
            ..Default::default()
        };
        let other = Change {
            contrast: Some(0),
            ..Default::default()
        };
        let writes = std::sync::Mutex::new(vec![]);
        let result = apply_batch(
            vec![(0, c), (1, other)],
            |_, _| Ok((5, 10)),
            |panel, code, v| {
                writes.lock().unwrap().push((*panel, code, v));
                if code == 0x60 {
                    Err(DdcFailure::Write { code, windows: 31 })
                } else {
                    Ok(())
                }
            },
        )
        .unwrap();
        assert!(result[0].error.is_some() && result[1].error.is_none());
        let mut writes = writes.into_inner().unwrap();
        assert_eq!(writes.pop(), Some((0, 0x60, 17)));
        writes.sort();
        assert_eq!(writes, [(0, 0x10, 0), (0, 0x62, 10), (1, 0x12, 0)]);
        assert_eq!(result[0].levels, [Some((50, 0)), None, Some((50, 100))]);
    }

    #[test]
    fn successful_levels_are_kept_when_a_later_control_fails() {
        let c = Change {
            brightness: Some(50),
            contrast: Some(50),
            volume: Some(80),
            input: Some(17),
            ..Default::default()
        };
        let mut applied = [None; 3];
        let mut writes = vec![];
        let result = apply_levels(
            &c,
            &mut applied,
            |code| {
                Ok(match code {
                    0x10 => (1, 3),
                    0x12 => (50, 100),
                    0x62 => (5, 10),
                    _ => panic!("unexpected read"),
                })
            },
            |code, v| {
                writes.push((code, v));
                if code == 0x62 {
                    Err(DdcFailure::Write { code, windows: 31 })
                } else {
                    Ok(())
                }
            },
        );
        assert!(result.is_err());
        assert_eq!(applied, [Some((33, 67)), Some((50, 50)), None]);
        assert_eq!(writes, [(0x10, 2), (0x62, 8)]);

        let mut applied = [None; 3];
        let result = apply_levels(
            &c,
            &mut applied,
            |code| {
                read_control(
                    code,
                    || if code == 0x12 { Err(31) } else { Ok((1, 3)) },
                    |_| {},
                )
            },
            |_, _| panic!("failed initial read must prevent all writes"),
        );
        assert!(result.is_err());
        assert_eq!(applied, [None; 3]);
    }

    #[test]
    fn busy_monitor_recovers_on_third_read_with_one_relative_write() {
        let mut replies = [Err(31), Ok((130, 100)), Ok((80, 200))].into_iter();
        let mut waits = Vec::new();
        let mut writes = Vec::new();
        let value = adjust_control(
            5,
            None,
            || {
                read_control(
                    0x10,
                    || replies.next().unwrap(),
                    |delay| waits.push(delay.as_millis()),
                )
            },
            |v| {
                writes.push(v);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(waits, [60, 120]);
        assert_eq!(writes, [90]);
        assert_eq!(value, (40, 45));
    }

    #[test]
    fn exhausted_reads_report_only_the_last_failure_and_never_write() {
        let mut attempts = 0;
        let error = adjust_control(
            5,
            None,
            || {
                read_control(
                    0x10,
                    || {
                        attempts += 1;
                        Err(30 + attempts)
                    },
                    |_| {},
                )
            },
            |_| panic!("failed read must not write"),
        )
        .unwrap_err();
        assert_eq!(attempts, 3);
        assert_eq!(
            serde_json::to_value(error).unwrap(),
            serde_json::json!({"kind":"read","code":16,"attempts":3,"windows":33})
        );
        let invalid = read_control(0x62, || Ok((0, 0)), |_| {}).unwrap_err();
        assert_eq!(
            serde_json::to_value(invalid).unwrap(),
            serde_json::json!({"kind":"read","code":98,"attempts":3,"current":0,"max":0})
        );
    }

    #[test]
    fn successful_read_does_not_wait_and_write_errors_are_not_retried() {
        let mut writes = 0;
        let error = adjust_control(
            0,
            Some([25, 75]),
            || read_control(0x12, || Ok((25, 100)), |_| panic!("unexpected retry")),
            |v| {
                writes += 1;
                assert_eq!(v, 75);
                Err(DdcFailure::Write {
                    code: 0x12,
                    windows: 31,
                })
            },
        )
        .unwrap_err();
        assert_eq!(writes, 1);
        assert_eq!(
            serde_json::to_value(error).unwrap(),
            serde_json::json!({"kind":"write","code":18,"windows":31})
        );
    }

    #[test]
    fn only_a_recently_written_monitor_needs_time_to_settle() {
        let mut recent = RecentWrites::default();
        let now = Instant::now();
        recent.record("center", now);
        let later = now + Duration::from_millis(15);
        assert_eq!(recent.pause("center", later), Duration::from_millis(65));
        assert_eq!(recent.pause("left", later), Duration::ZERO);
        let later = now + Duration::from_millis(85);
        assert_eq!(recent.pause("center", later), Duration::ZERO);
        recent.record("left", later);
        assert_eq!(recent.0.len(), 1);
    }

    #[test]
    fn relative_wheels_clamp_and_middle_click_toggles_the_nearer_value() {
        assert_eq!(next_percent(42, 10, None), 52);
        assert_eq!(next_percent(95, 15, None), 100);
        assert_eq!(next_percent(3, -15, None), 0);
        let toggle = Some([30, 80]);
        assert_eq!(next_percent(85, 0, toggle), 30);
        assert_eq!(next_percent(30, 0, toggle), 80);
        assert_eq!(next_percent(80, 0, toggle), 30);
    }
    #[test]
    fn caps() {
        assert_eq!(
            inputs("(vcp(10 14(60 02) 60(03 0F 11 11) 62)foo(60))"),
            [3, 15, 17]
        );
        assert!(inputs("vcp(10 60 62(01))").is_empty())
    }
    #[test]
    fn optional_edid_fields_do_not_affect_identity_or_diagnostic_exports() {
        let mut data = [0u8; 128];
        data[1..7].fill(255);
        data[8..10].copy_from_slice(&0x0443u16.to_be_bytes()); // ABC
        data[16..20].copy_from_slice(&[12, 32, 1, 4]);
        data[21..23].copy_from_slice(&[60, 34]);
        let checksum = |b: &mut [u8]| {
            b[127] = b[..127].iter().copied().fold(0u8, u8::wrapping_sub);
        };
        checksum(&mut data);
        let info = edid_info(&data).unwrap();
        assert_eq!(info.manufacturer.as_deref(), Some("ABC"));
        assert_eq!(
            (info.year, info.week, info.model_year),
            (Some(2022), Some(12), false)
        );
        assert_eq!(info.size_cm, Some((60, 34)));
        let mut display = Display {
            edid_info: Some(info),
            ..Default::default()
        };
        display.redact();
        assert!(
            serde_json::to_value(display)
                .unwrap()
                .get("edid_info")
                .is_none()
        );
        data[16] = 255;
        data[21] = 0;
        data[8] = 0;
        checksum(&mut data);
        let info = edid_info(&data).unwrap();
        assert_eq!(
            (info.year, info.week, info.model_year),
            (Some(2022), None, true)
        );
        assert!(info.size_cm.is_none() && info.manufacturer.is_none());
        data[16] = 55;
        checksum(&mut data);
        assert!(edid_info(&data).unwrap().year.is_none());
        data[127] ^= 1;
        assert!(edid_info(&data).is_none());
        assert!(edid_info(&data[..32]).is_none());
    }
    #[test]
    fn serial_as_text() {
        let mut data = [0u8; 128];
        data[1..7].fill(255);
        data[57] = 255;
        data[59..72].copy_from_slice(b"0000000001234");
        assert_eq!(edid(&data).1, "0000000001234")
    }
    #[test]
    fn bounds() {
        let mut a = Change {
            id: "test".into(),
            input: Some(17),
            ..Default::default()
        };
        assert!(validate(std::slice::from_ref(&a)));
        assert!(!validate(&[a.clone(), a.clone()]));
        a.contrast = Some(101);
        assert!(!validate(&[a]));
    }
}

#[cfg(test)]
fn panic_if_hardware_requested() {
    panic!("Physical display access is forbidden in tests");
}

#[test]
fn power_only_uses_advertised_absolute_values_and_never_retries() {
    use PowerCommand::{Set, Status};
    use PowerResult::*;
    let caps = "(vcp(60(01 04) D6(01 02 04 05) 10))";
    assert_eq!(feature_values(caps, "d6"), [1, 2, 4, 5]);
    assert!(feature_values("vcp(60(d6 01 04))", "d6").is_empty());
    assert_eq!(
        [Power::On, Power::Standby, Power::Off].map(|p| p as u32),
        [1, 2, 4]
    );
    for value in 1..=4 {
        assert_eq!(
            power_transaction(Status, || Some(value), |_| panic!(), || true, |_| panic!()),
            Ok(Read(value))
        );
    }
    for p in [Power::On, Power::Standby, Power::Off] {
        assert_eq!(
            power_transaction(
                Set(p),
                || Some(p as u32),
                |_| panic!(),
                || true,
                |_| panic!()
            ),
            Ok(Confirmed(p))
        );
    }
    let cmd = Set(Power::Off);
    assert_eq!(
        power_transaction(cmd, || None, |_| panic!(), || true, |_| panic!()),
        Err("powerUnreachable")
    );
    assert_eq!(
        power_transaction(cmd, || Some(5), |_| panic!(), || true, |_| panic!()),
        Err("powerUnknown")
    );
    assert_eq!(
        power_transaction(cmd, || Some(1), |_| false, || true, |_| panic!()),
        Err("powerUnsupported")
    );
    let present = std::cell::Cell::new(true);
    assert_eq!(
        power_transaction(
            cmd,
            || Some(1),
            |_| {
                present.set(false);
                true
            },
            || present.get(),
            |_| panic!()
        ),
        Err("monitorMissing")
    );
    for (success, reading, expected) in [
        (false, Some(1), Err("powerFailed")),
        (true, None, Ok(SentUnreachable)),
        (true, Some(1), Ok(Sent)),
        (true, Some(4), Ok(Confirmed(Power::Off))),
    ] {
        let sent = std::cell::Cell::new(false);
        let result = power_transaction(
            cmd,
            || if sent.get() { reading } else { Some(1) },
            |_| true,
            || true,
            |p| {
                assert_eq!(p, Power::Off);
                assert!(!sent.replace(true));
                success
            },
        );
        assert_eq!(result, expected);
        assert!(sent.get());
    }
}

#[test]
fn same_layout_does_not_authorize_a_replacement_or_new_ambiguity() {
    let mut actual = crate::engine::demo();
    let mut expected = actual.clone();
    for d in &mut expected {
        d.id = monitor_core::migration::private_key(&d.id);
    }
    assert!(matches_scan(&expected, actual.iter()));
    assert!(!matches_scan(&expected, actual[1..].iter()));
    actual[1].model = actual[0].model.clone();
    assert!(!matches_scan(&expected, actual.iter()));
    actual[1].model = expected[1].model.clone();
    actual[0].id = "replacement".into();
    assert!(!matches_scan(&expected, actual.iter()));
}
