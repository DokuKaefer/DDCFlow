//! Native API tester. Its window has no tray, hotkeys, local server or hardware session.
use super::*;
use serde_json::{Value, json};
use view::{Shape, Style::*};

#[derive(Default)]
pub struct Tester {
    pub demo: bool,
    monitors: Vec<pipe::Monitor>,
    connected: bool,
}

impl App {
    pub fn begin_tester(&mut self, demo: bool) {
        self.tester = Some(Tester {
            demo,
            ..Default::default()
        });
        self.edit(Dialog::Api);
        if !demo {
            self.cfg.profiles.clear();
        }
        if let Err(k) = self.test_request(0) {
            self.notify(k, true);
        }
    }
    pub fn test_request(&mut self, i: usize) -> Check<()> {
        let demo = self.tester.as_ref().ok_or("apiOffline")?.demo;
        let id = self.field(3).to_owned();
        if i == 3 {
            if id.is_empty() || !self.cfg.profiles.iter().any(|p| p.id == id) {
                return Err("apiGone");
            }
            if !self.confirm(
                self.t("apply"),
                &self
                    .t("apiConfirm")
                    .replace("{name}", &self.profile_label(&id)),
            ) {
                return Ok(());
            }
        }
        if demo {
            let value = match i {
                1 => {
                    let items: Vec<_> = self
                        .cfg
                        .profiles
                        .iter()
                        .map(|p| json!({"id":p.id,"name":self.profile_name(p)}))
                        .collect();
                    json!({"ok":true,"profiles":items})
                }
                3 => {
                    self.activate(&id)?;
                    json!({"ok":true,"accepted":true})
                }
                _ => {
                    let items: Vec<_> = self
                        .panels
                        .iter()
                        .enumerate()
                        .map(|(n, m)| pipe::Monitor {
                            name: self.name(n),
                            number: m.number.clone(),
                            input: m.input,
                            brightness: m.brightness,
                            contrast: m.contrast,
                            volume: m.volume,
                            blocked: m.blocked,
                        })
                        .collect();
                    json!({"ok":true,"monitors":items})
                }
            };
            self.test_response(Ok(
                serde_json::to_string_pretty(&value).map_err(|_| "apiBadReply")?
            ))?;
        } else {
            self.api.test(i, id)?;
            self.put(0, self.t("apiWaiting").to_owned());
        }
        Ok(())
    }
    pub fn test_response(&mut self, r: Check<String>) -> Check<()> {
        let state = self.tester.as_mut().ok_or("apiOffline")?;
        state.connected = false;
        let text = match r {
            Err(k) => {
                state.monitors.clear();
                self.cfg.profiles.clear();
                self.put(3, "");
                self.put(0, self.t(k).to_owned());
                return Ok(());
            }
            Ok(raw) => raw,
        };
        let v: Value = serde_json::from_str(&text).map_err(|_| "apiBadReply")?;
        if let Some(list) = v.get("monitors") {
            let m: Vec<pipe::Monitor> =
                serde_json::from_value(list.clone()).map_err(|_| "apiBadReply")?;
            if m.len() > 128 {
                return Err("apiBadReply");
            }
            state.monitors = m;
        }
        if let Some(list) = v["profiles"].as_array()
            && !state.demo
        {
            if list.len() > 128 {
                return Err("apiBadReply");
            }
            self.cfg.profiles = list
                .iter()
                .map(|p| workspace::Profile {
                    id: p["id"].as_str().unwrap_or_default().into(),
                    name: p["name"].as_str().unwrap_or_default().into(),
                    ..Default::default()
                })
                .collect();
        }
        state.connected = true;
        if !self.cfg.profiles.iter().any(|p| p.id == self.field(3)) {
            self.put(3, "");
        }
        self.put(0, text);
        if v["accepted"].as_bool() == Some(true) {
            self.notify("apiAccepted", false);
        } else if v["profiles"].as_array().is_some_and(Vec::is_empty) {
            self.notify("apiNoProfiles", false);
        }
        Ok(())
    }
}
impl Scene {
    pub fn test_page(&mut self, a: &App, client: &Tester) {
        let t = |k: &str| a.t(k);
        let c = self.colors;
        let (x, w) = (22, self.w - 44);
        let r = x + w;
        self.glyph((x, 15, 37, 42), "monitor", c.key);
        self.words((x + 50, 15, w - 326, 42), t("apiTool"), 25, 660, c.ink);
        if client.demo {
            self.hint((r - 243, 18, 60, 35), t("demo"));
        }
        self.button(
            (r - 170, 18, 170, 36),
            a.languages.label(&a.cfg.lang),
            "",
            Drop,
            Act::Choice("language"),
        );
        self.panel((x, 73, w, 146));
        self.glyph((x + 18, 86, 24, 28), "activity", c.key);
        self.words(
            (x + 51, 86, w - 340, 28),
            t(if client.connected {
                "apiActive"
            } else {
                "apiUntried"
            }),
            14,
            600,
            c.key,
        );
        self.hint((r - 265, 86, 246, 28), t("pipeAddress"));
        self.copy_last();
        self.hint((x + 20, 117, w - 40, 31), t("apiReadHint"));
        for (i, key) in ["apiCheck", "apiProfiles", "apiMonitors"]
            .iter()
            .enumerate()
        {
            let col = ((w - 41) / 3).min(215);
            self.button(
                (x + 20 + i as i32 * col, 160, col - 9, 38),
                t(key),
                ["refresh-cw", "layers", "monitor"][i],
                if i == 0 { Primary } else { Plain },
                Act::TryApi(i),
            );
        }
        let mut y = 236;
        self.panel((x, y, w, 106 + 35 * client.monitors.len() as i32));
        self.sub(
            (x + 20, y + 13, w - 40, 30),
            format!("{} · {}", t("overview"), client.monitors.len()),
        );
        y += 48;
        let col = (w - 40) / 5;
        for (i, k) in ["display", "trayInput", "brightness", "contrast", "volume"]
            .iter()
            .enumerate()
        {
            self.hint((x + 20 + col * i as i32, y, col - 6, 32), t(k));
        }
        y += 35;
        for m in &client.monitors {
            self.line(x + 20, y, w - 40);
            self.text(
                (x + 20, y, col - 7, 35),
                format!("{} · {}", m.number, m.name),
            );
            self.text(
                (x + 20 + col, y, col - 7, 35),
                m.input
                    .and_then(|v| u8::try_from(v).ok())
                    .map_or_else(|| "—".into(), |n| a.standard(n)),
            );
            for (n, v) in [m.brightness, m.contrast, m.volume].into_iter().enumerate() {
                self.text(
                    (x + 20 + col * (n as i32 + 2), y, col - 6, 35),
                    v.map_or_else(|| "—".into(), |p| format!("{p} %")),
                );
            }
            y += 35;
        }
        y += 40;
        self.panel((x, y, w, 142));
        self.sub(
            (x + 20, y + 14, w - 40, 28),
            format!("{} · {}", t("profiles"), a.cfg.profiles.len()),
        );
        self.button(
            (x + 20, y + 52, w - 233, 38),
            if a.field(3).is_empty() {
                t("apiChoose").into()
            } else {
                a.profile_label(a.field(3))
            },
            "",
            Drop,
            Act::Choice("planProfile"),
        )
        .enabled = !a.cfg.profiles.is_empty();
        self.button(
            (r - 202, y + 52, 181, 38),
            t("apply"),
            "arrow-right",
            Plain,
            Act::TryApi(3),
        )
        .enabled = !a.field(3).is_empty();
        self.hint((x + 20, y + 93, w - 40, 35), t("apiSelectHint"));
        y += 159;
        let rows = a.field(0).lines().count().clamp(1, 1024) as i32;
        self.panel((x, y, w, rows * 21 + 105));
        self.sub((x + 20, y + 17, w - 190, 32), t("apiResponse"));
        self.button(
            (r - 169, y + 17, 145, 32),
            t("copy"),
            "copy",
            Plain,
            Act::CopyApi,
        )
        .enabled = !a.field(0).is_empty();
        y += 61;
        self.shapes.push(Shape::Panel(
            (x + 20, y, w - 40, rows * 21 + 20),
            c.bg,
            c.edge,
            8,
        ));
        y += 10;
        self.shapes.push(Shape::CopyArea(
            (x + 20, y, w - 40, rows * 21),
            a.field(0).to_string(),
        ));
        for line in a.field(0).lines().take(1024) {
            self.text((x + 31, y, w - 62, 21), line);
            y += 21;
        }
        self.bottom = y + 38;
    }
}
