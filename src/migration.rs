//! Import DDCFlow settings without retaining monitor identifiers.
use super::workspace::*;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::BTreeMap;

pub fn private_key(value: &str) -> String {
    // Opaque local key. Check for collisions before using a mapping.
    let hash = value.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    });
    format!("panel-{hash:016x}")
}
pub fn compatible(v: &Value) -> bool {
    v["wheel"].is_object()
        || v.get("showChangelogOnUpdate").is_some()
        || v.get("scheduler").is_some()
}
const INVALID: &str = "backupInvalid";
fn read<T: DeserializeOwned>(v: &Value) -> Check<T> {
    serde_json::from_value(v.clone()).map_err(|_| INVALID)
}
fn opt<T: DeserializeOwned>(v: &Value, default: T) -> Check<T> {
    if v.is_null() { Ok(default) } else { read(v) }
}
fn rows(v: &Value) -> Check<&[Value]> {
    if v.is_null() {
        return Ok(&[]);
    }
    v.as_array().map(Vec::as_slice).ok_or(INVALID)
}
fn field(v: &Value) -> Check<usize> {
    ["brightness", "contrast", "volume"]
        .iter()
        .position(|k| v == k)
        .ok_or(INVALID)
}
#[derive(Default)]
struct Keys(BTreeMap<String, String>);
impl Keys {
    fn panel(&mut self, raw: &str) -> Check<String> {
        if !clean(raw, 2048) {
            return Err(INVALID);
        }
        let id = private_key(raw);
        if self
            .0
            .insert(id.clone(), raw.into())
            .is_some_and(|s| s != raw)
        {
            return Err("duplicateMonitor");
        }
        Ok(id)
    }
    fn target(&mut self, v: &Value) -> Check<String> {
        let id = v.as_str().ok_or(INVALID)?;
        match id {
            "pointer" | "primary" => Ok(id.into()),
            "all" => Ok(String::new()),
            _ if id.starts_with("device:") => self.panel(&id[7..]),
            _ => id
                .strip_prefix("group:")
                .filter(|g| clean(g, 96))
                .map(String::from)
                .ok_or(INVALID),
        }
    }
}
fn wheel(c: &mut Config, k: &mut Keys, w: &Value) -> Check<()> {
    if w.is_null() {
        return Ok(());
    }
    if !w.is_object() {
        return Err(INVALID);
    }
    c.wheel = opt(&w["sliders"], true)?;
    c.tray_wheel = opt(&w["tray"], false)?;
    c.global = opt(&w["global"], false)?;
    for (i, key) in ["trayBindings", "globalBindings"].into_iter().enumerate() {
        if w[key].is_null() {
            continue;
        }
        c.bindings[i].clear();
        for b in rows(&w[key])? {
            c.bindings[i].push(Binding {
                mods: read(&b["mods"])?,
                field: field(&b["field"])?,
                target: k.target(&b["target"])?,
            });
        }
    }
    let steps = &w["steps"];
    c.steps = opt(&steps["brightness"], 5)?;
    c.other_steps = [read(&steps["contrast"])?, read(&steps["volume"])?];
    let m = &w["middle"];
    if !m.is_null() {
        c.middle = opt(&m["enabled"], true)?;
        c.field = field(&m["field"])?;
        c.target = k.target(&m["target"])?;
        c.toggle = [opt(&m["low"], 30)?, opt(&m["high"], 80)?];
    }
    let o = &w["osd"];
    c.osd = opt(&o["enabled"], true)?;
    c.duration = opt(&o["duration"], 1500)?;
    c.position = opt(&o["position"], 7)?;
    c.osd_theme = match o["theme"].as_str() {
        None | Some("app") => 0,
        Some("light") => 1,
        Some("dark") => 2,
        _ => return Err(INVALID),
    };
    Ok(())
}
fn automation(c: &mut Config, k: &mut Keys, v: &Value) -> Check<()> {
    let a = &v["automation"];
    c.login = opt(&a["login"], String::new())?;
    c.shutdown = opt(&a["shutdown"], String::new())?;
    for r in rows(&a["rules"])? {
        c.rules.push(Rule {
            program: read::<String>(&r["exe"])?.to_ascii_lowercase(),
            enter: read(&r["enter"])?,
            leave: opt(&r["exit"], String::new())?,
            enabled: opt(&r["enabled"], true)?,
            maximized: opt(&r["max"], false)?,
        });
    }
    let sync = &a["sync"];
    c.sync_seconds = opt(&sync["interval"], 10)?;
    if opt(&sync["enabled"], false)? {
        c.sync = Some((
            k.panel(sync["source"].as_str().ok_or(INVALID)?)?,
            read(&sync["group"])?,
        ));
    } else if let (Some(source), Some(group)) = (sync["source"].as_str(), sync["group"].as_str())
        && !source.is_empty()
        && c.groups.iter().any(|g| g.id == group)
        && let Ok(id) = k.panel(source)
    {
        c.saved_sync = Some((id, group.to_owned()));
    }
    let s = &v["scheduler"];
    if s["location"].is_object() {
        c.location = Some((read(&s["location"]["lat"])?, read(&s["location"]["lon"])?));
    }
    if s["vacation"].is_object() {
        c.vacation = [
            read(&s["vacation"]["from"])?,
            read(&s["vacation"]["until"])?,
        ];
    }
    c.pause = opt(&s["pause"], String::new())?;
    for p in rows(&s["plans"])? {
        let mut plan = Schedule {
            name: read(&p["name"])?,
            enabled: opt(&p["enabled"], true)?,
            date: opt(&p["date"], String::new())?,
            fired: opt(&p["last"], String::new())?,
            time: opt(&p["time"], "08:00".to_string())?,
            sun: match p["when"].as_str() {
                Some("clockTime") => 0,
                Some("sunrise") => -1,
                Some("sunset") => 1,
                _ => return Err(INVALID),
            },
            ..Schedule::default()
        };
        let skip = opt(&p["skip"], String::new())?;
        if valid_date(&skip) && skip > plan.fired {
            plan.skip = true;
            plan.skip_date = skip;
        }
        for d in rows(&p["days"])? {
            let day: u8 = read(d)?;
            if day > 6 {
                return Err(INVALID);
            }
            plan.days |= 1 << day;
        }
        match p["action"].as_str() {
            Some("profile") => {
                plan.profile = read(&p["profileId"])?;
                plan.ask = opt(&p["ask"], false)?;
            }
            Some("values") => {
                plan.target = k.target(&p["target"])?;
                plan.fade = opt(&p["duration"], 0)?;
                for (i, name) in ["brightness", "contrast", "volume"].iter().enumerate() {
                    let n = &p["values"][name];
                    if !n.is_null() && n != "" {
                        plan.levels[i] = Some(read(n)?);
                    }
                }
            }
            _ => return Err(INVALID),
        }
        c.plans.push(plan);
    }
    Ok(())
}
pub fn convert(v: Value) -> Check<Config> {
    if v["version"] != 1 || !compatible(&v) || !v["profiles"].is_array() {
        return Err(INVALID);
    }
    let mut keys = Keys::default();
    let mut c = Config {
        theme: opt(&v["theme"], "system".to_string())?,
        hide: opt(&v["tray"], true)?,
        pinned: opt(&v["pinned"], false)?,
        confirm: opt(&v["confirm"], true)?,
        show_changes: opt(&v["showChangelogOnUpdate"], true)?,
        ..Config::default()
    };
    if !missing_language(&v) {
        c.lang = read(&v["lang"])?;
    }
    for (id, dev) in v["devices"].as_object().ok_or(INVALID)? {
        let mut d: Personalize = read(dev)?;
        d.labels.retain(|_, name| !name.trim().is_empty());
        for n in &d.extra {
            if !d.ports.contains(n) {
                d.ports.push(*n)
            }
        }
        c.devices.insert(keys.panel(id)?, d);
    }
    for p in rows(&v["profiles"])? {
        let mut profile = Profile {
            id: read(&p["id"])?,
            name: read(&p["name"])?,
            favorite: opt(&p["trayFavorite"], false)?,
            shortcut: opt(&p["shortcut"], String::new())?,
            ..Profile::default()
        };
        for (src, n) in p["inputs"].as_object().ok_or(INVALID)? {
            profile
                .inputs
                .insert(keys.panel(src)?, read::<Option<u8>>(n)?.filter(|n| *n != 0));
        }
        c.profiles.push(profile);
    }
    for g in rows(&v["groups"])? {
        let mut group: Group = read(g)?;
        for key in &mut group.members {
            *key = keys.panel(key)?;
        }
        c.groups.push(group);
    }
    for item in rows(&v["symbols"])? {
        let i = field(&item["field"])?;
        let d = c
            .devices
            .entry(keys.panel(item["id"].as_str().ok_or(INVALID)?)?)
            .or_default();
        d.symbols[i] = opt(&item["enabled"], true)?;
        let color = item["color"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(|s| {
                u32::from_str_radix(s.strip_prefix('#').ok_or(INVALID)?, 16).map_err(|_| INVALID)
            })
            .transpose()?;
        let pair = match (read(&item["low"])?, read(&item["high"])?) {
            (Some(lo), Some(hi)) => Some([lo, hi]),
            _ => None,
        };
        d.options[i] = Symbol {
            color,
            step: read(&item["step"])?,
            pair,
            wheel: opt(&item["wheel"], true)?,
            middle: opt(&item["middle"], true)?,
        };
    }
    wheel(&mut c, &mut keys, &v["wheel"])?;
    automation(&mut c, &mut keys, &v)?;
    c.check()?;
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn fixture() -> Value {
        let mut v = json!({"version":1,"tray":true,"pinned":true,"localApi":true,"showChangelogOnUpdate":false,
          "groups":[{"id":"g","name":"Pair","members":["panelA","panelB"]}],
          "wheel":{"steps":{"brightness":9,"contrast":7,"volume":2},"tray":true,"global":true,
          "middle":{"field":"brightness","target":"group:g","low":15,"high":70},
          "trayBindings":[{"mods":0,"target":"device:panelA","field":"volume"}],
          "osd":{"position":8,"duration":2500,"theme":"dark"}},
          "symbols":[{"id":"panelB","field":"brightness","color":"#113355","step":3,"low":12,"high":34}],
          "automation":{"sync":{"enabled":true,"group":"g","source":"panelA","interval":15},"login":"p",
          "rules":[{"enabled":true,"exe":"Sample.exe","enter":"p","exit":"","max":true}]},
          "scheduler":{"plans":[{"name":"Sun","when":"sunset","days":[1,4],"action":"values","target":"device:panelB","values":{"brightness":0},"duration":480}]}});
        v["devices"] = json!({"panelA":{"name":"A","ports":[15],"labels":{"15":"Desk","17":""},"extra":[17]},"panelB":{}});
        v["profiles"] =
            json!([{"id":"p","name":"Test","trayFavorite":true,"inputs":{"panelA":15,"panelB":0}}]);
        v["profiles"][0]["shortcut"] = json!("Ctrl+F1");
        v
    }
    #[test]
    fn import_keeps_references_but_no_raw_monitor_keys() {
        let c = convert(fixture()).unwrap();
        let a = private_key("panelA");
        let b = private_key("panelB");
        assert_eq!(c.profiles[0].inputs[&a], Some(15));
        assert_eq!(c.profiles[0].inputs[&b], None);
        assert!(
            c.profiles[0].favorite
                && c.pinned
                && c.hide
                && !c.show_changes
                && !c.api
                && !c.shortcuts
        );
        assert_eq!(c.profiles[0].shortcut, "Ctrl+F1");
        assert_eq!(c.groups[0].members, [a.clone(), b.clone()]);
        assert_eq!(c.devices[&a].ports, [15, 17]);
        assert_eq!(c.devices[&a].labels.len(), 1);
        assert_eq!(c.devices[&b].options[0].color, Some(0x113355));
        assert_eq!(c.bindings[0][0].target, a);
        assert_eq!(c.sync, Some((a, "g".into())));
        assert_eq!(c.rules[0].program, "sample.exe");
        assert_eq!(c.plans[0].target, b);
        assert_eq!(c.plans[0].days, 18);
        assert_eq!(c.plans[0].levels[0], Some(0));
        assert_eq!(c.plans[0].sun, 1);
        assert_eq!(c.step(2), 2);
        let encoded = serde_json::to_string(&c).unwrap();
        assert!(!encoded.contains("panelA") && !encoded.contains("panelB"));
        let restored = Config::restored(&serde_json::to_vec(&fixture()).unwrap()).unwrap();
        assert!(!restored.rules[0].enabled && !restored.plans[0].enabled && !restored.global);
    }
    #[test]
    fn invalid_import_never_guesses_a_target_or_wraps_codes() {
        let mut v = fixture();
        v["profiles"][0]["inputs"]["panelA"] = json!(256);
        assert!(convert(v).is_err());
        let mut v = fixture();
        v["wheel"]["middle"]["target"] = json!("bad");
        assert!(convert(v).is_err());
    }
}
