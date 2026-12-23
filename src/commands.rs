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
    p.inputs
        .iter()
        .filter_map(|(id, v)| {
            v.map(|input| Update {
                id: id.clone(),
                input: Some(input),
                ..Update::default()
            })
        })
        .collect()
}
pub fn entries(bytes: &[u8]) -> Check<Vec<(String, Vec<String>)>> {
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
    let mut version = false;
    let mut depth = 0;
    loop {
        let ev = r.read_event().map_err(|_| "importInvalid")?;
        match &ev {
            Event::DocType(_) => return Err("importInvalid"),
            Event::Start(node) | Event::Empty(node) => {
                if depth == 0 && (version || node.name().as_ref() != b"settings") {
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
                        version = !v.is_empty() && v.split('.').all(|f| f.parse::<u16>().is_ok())
                    }
                    if depth == 1
                        && node.name().as_ref() == b"set"
                        && let Some(n) = name
                            .strip_prefix("m_editbuffer")
                            .and_then(|v| v.parse::<usize>().ok())
                        && n < 30
                        && (v.len() > 1024 || fields.insert(n, v).is_some())
                    {
                        return Err("importInvalid");
                    }
                }
                if matches!(ev, Event::Start(_)) {
                    depth += 1
                }
            }
            Event::End(_) => depth -= 1,
            Event::Eof => break,
            _ => {}
        }
    }
    if depth != 0 || !version {
        return Err("importInvalid");
    }
    let mut items = vec![];
    for i in 0..15 {
        let Some(command) = fields.get(&i) else {
            continue;
        };
        let mut words = vec![];
        let mut word = String::new();
        let mut quoted = false;
        for c in command.chars().chain([' ']) {
            match c {
                '"' => quoted = !quoted,
                '#' if !quoted => break,
                ';' | ',' if !quoted => {
                    words.clear();
                    break;
                }
                x if x.is_whitespace() && !quoted => {
                    if !word.is_empty() {
                        words.push(std::mem::take(&mut word));
                    }
                }
                _ => word.push(c),
            }
        }
        let skip = if words.len() == 2 { 0 } else { 1 };
        if quoted
            || words.is_empty()
            || !words.len().is_multiple_of(2 + skip)
            || words
                .chunks(2 + skip)
                .any(|p| !p[skip].eq_ignore_ascii_case("s") || port(&p[skip + 1]).is_none())
        {
            continue;
        }
        items.push((fields.get(&(i + 15)).cloned().unwrap_or_default(), words));
    }
    if items.is_empty() {
        Err("importEmpty")
    } else {
        Ok(items)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].0, "Test");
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
