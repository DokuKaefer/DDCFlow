//! Parse command arguments and ClickMonitorDDC entries as data, never shell commands.
use super::workspace::*;
use quick_xml::{Reader, events::Event};
use std::collections::BTreeMap;

pub fn code(value: &str) -> Option<u8> {
    let v = value.trim();
    if let Some(hex) = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")) {
        u8::from_str_radix(hex, 16).ok()
    } else if v.len() <= 2 && v.chars().any(|c| c.is_ascii_alphabetic()) {
        u8::from_str_radix(v, 16).ok()
    } else {
        v.parse().ok()
    }
}
pub fn port(v: &str) -> Option<u8> {
    match v.to_uppercase().replace([' ', '-'], "").as_str() {
        "DP" | "DP1" | "DISPLAYPORT" | "DISPLAYPORT1" => Some(15),
        "DP2" | "DISPLAYPORT2" => Some(16),
        "HDMI" | "HDMI1" => Some(17),
        "HDMI2" => Some(18),
        "DVI" | "DVI1" => Some(3),
        "DVI2" => Some(4),
        "VGA" | "VGA1" => Some(1),
        "VGA2" => Some(2),
        _ => code(v).filter(|n| *n != 0),
    }
}
pub fn restriction(n: u8) -> Option<&'static str> {
    match n {
        1 | 4 | 5 | 6 | 8 | 10 | 0x76 | 0x8b | 0xa2 | 0xb0 | 0xb5 | 0xcf => Some("vcpWriteOnly"),
        0 | 0x73..=0x75 | 0x78 | 0xa4 | 0xb4 | 0xc3 | 0xd2 => Some("vcpTable"),
        0x13 | 0xc7 => Some("vcpReserved"),
        _ => None,
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Update {
    pub id: String,
    pub input: Option<u8>,
    pub levels: [Option<u8>; 3],
}
pub struct Target {
    pub names: Vec<String>,
    pub key: String,
    pub ports: Vec<(u8, String)>,
    pub levels: [Option<u8>; 3],
}
fn norm(s: &str) -> String {
    s.to_lowercase().split_whitespace().collect()
}
/// The only writable D6 values. Suspend and write-only power-off are excluded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Power {
    On = 1,
    Standby = 2,
    Off = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerCommand {
    Status,
    Set(Power),
}

pub fn power_target(selector: &str, targets: &[Target]) -> Check<usize> {
    let name = norm(selector);
    if name.is_empty() || name == "all" || name == "*" {
        return Err("cliMonitor");
    }
    let mut hits = targets
        .iter()
        .enumerate()
        .filter(|(_, t)| t.names.iter().any(|n| norm(n) == name));
    let (index, _) = hits.next().ok_or("cliMonitor")?;
    if hits.next().is_some() {
        return Err("cliMonitor");
    }
    Ok(index)
}

// This grammar cannot be combined with a level, a profile or another target.
pub fn power_args(args: &[String]) -> Option<(&str, PowerCommand)> {
    let [target, op, state] = args else {
        return None;
    };
    if !op.eq_ignore_ascii_case("power") {
        return None;
    }
    let command = match state.to_ascii_lowercase().as_str() {
        "on" => PowerCommand::Set(Power::On),
        "standby" => PowerCommand::Set(Power::Standby),
        "off" => PowerCommand::Set(Power::Off),
        "status" => PowerCommand::Status,
        _ => return None,
    };
    Some((target, command))
}

pub fn plan(args: &[String], targets: &[Target], selected: usize) -> Check<Vec<Update>> {
    let mut index = selected;
    let mut result = BTreeMap::new();
    let mut iter = args.iter();
    while let Some(word) = iter.next() {
        if word.starts_with('#') {
            break;
        }
        let mut op = word.to_lowercase();
        if !matches!(op.as_str(), "s" | "b" | "c" | "o") {
            let matched: Vec<_> = targets
                .iter()
                .enumerate()
                .filter(|(_, t)| {
                    t.names
                        .iter()
                        .any(|name| !name.is_empty() && norm(name) == norm(word))
                })
                .collect();
            if matched.len() != 1 {
                return Err("cliMonitor");
            }
            index = matched[0].0;
            op = iter.next().ok_or("cliSyntax")?.to_lowercase();
        }
        let target = targets.get(index).ok_or("cliMonitor")?;
        let item = result.entry(index).or_insert_with(|| Update {
            id: target.key.clone(),
            ..Update::default()
        });
        let mut value = iter.next().ok_or("cliSyntax")?.clone();
        if op == "s" {
            if item.input.is_some() {
                return Err("cliDuplicate");
            }
            let standard = port(&value);
            let matches: Vec<_> = target
                .ports
                .iter()
                .filter(|(n, name)| Some(*n) == standard || norm(name) == norm(&value))
                .collect();
            if matches.len() != 1 || standard.is_some_and(|s| s != matches[0].0) {
                return Err("cliInput");
            }
            item.input = Some(matches[0].0);
        } else {
            let i = match op.as_str() {
                "b" => 0,
                "c" => 1,
                "o" => 2,
                _ => return Err("cliSyntax"),
            };
            if value == "+" || value == "-" {
                value.push_str(iter.next().ok_or("cliValue")?)
            }
            let current = item.levels[i].or(target.levels[i]).ok_or("cliControl")?;
            let n = value.parse::<i16>().map_err(|_| "cliValue")?;
            if !(-100..=100).contains(&n) {
                return Err("cliValue");
            }
            item.levels[i] = Some(if value.starts_with(['+', '-']) {
                (current as i16 + n).clamp(0, 100) as u8
            } else {
                n as u8
            });
        }
    }
    if result.is_empty() {
        return Err("cliSyntax");
    }
    Ok(result.into_values().collect())
}
pub fn profile_plan(p: &Profile) -> Vec<Update> {
    p.targets()
        .filter_map(|id| {
            let input = p.inputs.get(id).copied().flatten();
            let levels = p.levels.get(id).copied().unwrap_or_default();
            (input.is_some() || levels.iter().any(Option::is_some)).then(|| Update {
                id: id.clone(),
                input,
                levels,
            })
        })
        .collect()
}
pub struct XmlMenu {
    pub version: String,
    pub rows: Vec<XmlEntry>,
}
pub struct XmlEntry {
    pub slot: usize,
    pub name: String,
    pub command: String,
    pub changes: Option<Vec<(String, u8)>>,
}
// Only accept complete input assignments. Other menu entries stay visible
// in the review but can never become profile commands.
fn xml_switches(command: &str) -> Option<Vec<(String, u8)>> {
    let mut line = command.trim();
    let mut tokens = Vec::new();
    while !line.is_empty() && !line.starts_with('#') {
        let word;
        if let Some(inner) = line.strip_prefix('"') {
            let (quoted, tail) = inner.split_once('"')?;
            if quoted.is_empty()
                || !(tail.is_empty()
                    || tail.starts_with(char::is_whitespace)
                    || tail.starts_with('#'))
            {
                return None;
            }
            word = quoted;
            line = tail.trim_start();
        } else {
            let end = line
                .find(|c: char| c.is_whitespace() || c == '#')
                .unwrap_or(line.len());
            word = &line[..end];
            if word.contains(['"', ';', ',']) {
                return None;
            }
            line = line[end..].trim_start();
        }
        tokens.push(word);
    }
    if tokens.len() == 2 {
        tokens.insert(0, "");
    }
    if tokens.is_empty() || !tokens.len().is_multiple_of(3) {
        return None;
    }
    tokens
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| {
            if !p[1].eq_ignore_ascii_case("s")
                || !matches!(
                    p[2].to_ascii_uppercase().as_str(),
                    "VGA"
                        | "VGA1"
                        | "VGA2"
                        | "DVI"
                        | "DVI1"
                        | "DVI2"
                        | "DP"
                        | "DP1"
                        | "DP2"
                        | "DISPLAYPORT"
                        | "DISPLAYPORT1"
                        | "DISPLAYPORT2"
                        | "HDMI"
                        | "HDMI1"
                        | "HDMI2"
                )
            {
                return None;
            }
            Some((p[0].to_owned(), port(p[2])?))
        })
        .collect()
}
pub fn entries(bytes: &[u8]) -> Check<XmlMenu> {
    if bytes.len() > 1024 * 1024 {
        return Err("importTooLarge");
    }
    let s = if bytes.starts_with(&[255, 254]) || bytes.starts_with(&[254, 255]) {
        if !bytes.len().is_multiple_of(2) {
            return Err("importInvalid");
        }
        let buf = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| {
                if bytes[0] == 255 {
                    u16::from_le_bytes([p[0], p[1]])
                } else {
                    u16::from_be_bytes([p[0], p[1]])
                }
            })
            .collect::<Vec<_>>();
        String::from_utf16(&buf).map_err(|_| "importInvalid")?
    } else {
        String::from_utf8(bytes.to_vec()).map_err(|_| "importInvalid")?
    };
    let mut r = Reader::from_str(&s);
    let mut fields = BTreeMap::new();
    let mut version = String::new();
    let mut depth = 0;
    loop {
        let ev = r.read_event().map_err(|_| "importInvalid")?;
        match &ev {
            Event::DocType(_) => return Err("importInvalid"),
            Event::Start(node) | Event::Empty(node) => {
                if depth == 0 && (!version.is_empty() || node.name().as_ref() != b"settings") {
                    return Err("importInvalid");
                }
                for a in node.attributes() {
                    let a = a.map_err(|_| "importInvalid")?;
                    let name = std::str::from_utf8(a.key.as_ref()).map_err(|_| "importInvalid")?;
                    let v = a
                        .unescape_value()
                        .map_err(|_| "importInvalid")?
                        .trim()
                        .to_owned();
                    if depth == 0 && name == "ClickMonitorDDC" {
                        if v.len() > 64
                            || v.split('.').count() > 4
                            || !v
                                .split('.')
                                .all(|f| !f.is_empty() && f.bytes().all(|c| c.is_ascii_digit()))
                        {
                            return Err("importInvalid");
                        }
                        version.clone_from(&v);
                    }
                    if depth == 1
                        && node.name().as_ref() == b"set"
                        && let Some(n) = name
                            .strip_prefix("m_editbuffer")
                            .and_then(|v| v.parse::<usize>().ok())
                        && n < 30
                        && name == format!("m_editbuffer{n}")
                        && (v.len() > 1024 || fields.insert(n, v).is_some())
                    {
                        return Err("importInvalid");
                    }
                }
                if depth == 0 && version.is_empty() {
                    return Err("importInvalid");
                }
                if matches!(ev, Event::Start(_)) {
                    depth += 1
                }
            }
            Event::End(_) => depth -= 1,
            Event::Text(text)
                if depth == 0 && !text.as_ref().iter().all(u8::is_ascii_whitespace) =>
            {
                return Err("importInvalid");
            }
            Event::CData(_) if depth == 0 => return Err("importInvalid"),
            Event::Eof => break,
            _ => {}
        }
    }
    if depth != 0 || version.is_empty() {
        return Err("importInvalid");
    }
    let mut rows = Vec::new();
    for i in 0..15 {
        if let Some(command) = fields.remove(&i).filter(|c| !c.is_empty()) {
            rows.push(XmlEntry {
                slot: i + 1,
                name: fields.remove(&(i + 15)).unwrap_or_default(),
                changes: xml_switches(&command),
                command,
            });
        }
    }
    if rows.is_empty() {
        return Err("importEmpty");
    }
    Ok(XmlMenu { version, rows })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_inputs_and_sparse_values_round_trip_without_implicit_writes() {
        let mut cfg = Config::demo();
        let data = serde_json::to_vec(&cfg).unwrap();
        let old = Config::restored(&data).unwrap();
        assert_eq!(old.profiles, cfg.profiles);
        assert!(old.profiles.iter().all(|p| p.levels.is_empty()));
        assert!(
            profile_plan(&old.profiles[2])
                .iter()
                .all(|op| op.levels == [None; 3])
        );
        let p = &mut cfg.profiles[2];
        p.levels.insert("demo-4".into(), [Some(0), None, Some(100)]);
        p.levels.insert("demo-1".into(), [None, Some(0), None]);
        p.levels.insert("extra".into(), [None; 3]);
        let ops = profile_plan(p);
        assert_eq!(ops.len(), 2);
        assert_eq!(ops[0].input, None);
        assert_eq!(ops[0].levels, [None, Some(0), None]);
        assert_eq!(
            (ops[1].input, ops[1].levels),
            (Some(17), [Some(0), None, Some(100)])
        );
        cfg.profiles[2].inputs.clear();
        let data = serde_json::to_vec(&cfg).unwrap();
        assert_eq!(Config::restored(&data).unwrap().profiles, cfg.profiles);
        cfg.profiles[2]
            .levels
            .insert("extra".into(), [None, Some(101), None]);
        assert!(Config::restored(&serde_json::to_vec(&cfg).unwrap()).is_err());
        cfg.profiles[2].levels.clear();
        assert!(cfg.check().is_err());
    }
    #[test]
    fn complete_command_or_error() {
        let target = Target {
            names: vec!["Demo".into()],
            key: "unit".into(),
            ports: vec![(15, "DP".into())],
            levels: [Some(40), None, None],
        };
        let run = |s: &str| {
            plan(
                &s.split_whitespace().map(str::to_string).collect::<Vec<_>>(),
                std::slice::from_ref(&target),
                0,
            )
        };
        assert_eq!(run("Demo b + 5 b -2 s DP").unwrap()[0].levels[0], Some(43));
        assert!(run("s HDMI").is_err());
        assert!(run("s DP s DP").is_err());
        assert!(run("b 200").is_err());
    }
    #[test]
    fn xml_input_only() {
        let e=entries(br#"<settings ClickMonitorDDC="7.2"><set m_editbuffer0="Demo s HDMI" m_editbuffer15="Test" m_editbuffer1="b 10"/></settings>"#).unwrap();
        assert_eq!(e.version, "7.2");
        assert_eq!(e.rows.len(), 2);
        assert_eq!(e.rows[0].name, "Test");
        assert_eq!(e.rows[0].changes, Some(vec![("Demo".into(), 17)]));
        assert!(e.rows[1].changes.is_none());
        assert_eq!(
            xml_switches(r#""Screen A" s HDMI2 B s DP#note"#),
            Some(vec![("Screen A".into(), 18), ("B".into(), 15)])
        );
        for invalid in [
            "s DP b 10",
            "s HDMI;",
            "s 17",
            r#""A"s DP"#,
            "# none",
            "A s DP B c 10",
            "A s DP, B s DP",
        ] {
            assert!(xml_switches(invalid).is_none());
        }
        assert!(entries(b"<!DOCTYPE a><settings/>").is_err());
    }
    #[test]
    fn unsafe_codes_blocked() {
        assert!(restriction(4).is_some());
        assert!(restriction(0x74).is_some());
        assert!(restriction(0xc7).is_some());
        assert!(restriction(16).is_none());
    }
}
