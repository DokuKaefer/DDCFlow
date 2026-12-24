//! Diagnostic presentation is independent of panel identities and saved labels.
use super::*;
use engine::Diagnostics;
use std::collections::BTreeMap;

impl Diagnostics {
    pub fn record(&mut self, code: u8, result: Result<(u32, u32), u32>) {
        if let Err(e) = result {
            self.errors.insert(code, e);
        } else {
            self.errors.remove(&code);
        }
        self.values.insert(code, result.ok());
    }
    pub fn merge(&mut self, mut data: Self) {
        if self.id != data.id || data.loaded {
            *self = data;
            return;
        }
        self.errors.retain(|n, _| !data.values.contains_key(n));
        self.errors.append(&mut data.errors);
        self.values.append(&mut data.values);
    }
    pub fn basics(&self) -> usize {
        [16, 18, 96, 98]
            .into_iter()
            .filter(|n| self.values.get(n).is_some_and(Option::is_some))
            .count()
    }
    fn reportable(n: u8) -> bool {
        // Exclude audio processor IDs, application keys, controller IDs,
        // scratch-pad registers and all vendor-defined features.
        !matches!(n, 0xbd | 0xc6 | 0xc8 | 0xde | 0xe0..=0xff) && commands::restriction(n).is_none()
    }
}
impl App {
    pub fn report_text(&self) -> Option<String> {
        let d = self.current();
        if self.info.id != d.id || self.info.values.is_empty() {
            return None;
        }
        let hex = |n: &u8| format!("0x{n:02X}");
        let codes = self
            .info
            .codes
            .iter()
            .filter(|n| Diagnostics::reportable(**n))
            .map(hex)
            .collect::<Vec<_>>();
        let mut readings = BTreeMap::new();
        for (code, v) in &self.info.values {
            if Diagnostics::reportable(*code) {
                let reading = match v {
                    Some(pair) => serde_json::json!({"Ok":pair}),
                    None => serde_json::json!({"Err":self.info.errors.get(code)}),
                };
                readings.insert(hex(code), reading);
            }
        }
        // Keep only numeric readings, resolution and standard codes. Neither
        // raw display strings nor localized/user-supplied names enter this data.
        let mut rows = vec![
            "{".to_owned(),
            format!("  \"width\": {},", d.width),
            format!("  \"height\": {},", d.height),
            "  \"advertised\": [".to_owned(),
        ];
        for (i, chunk) in codes.chunks(5).enumerate() {
            let list = chunk
                .iter()
                .map(|n| format!("\"{n}\""))
                .collect::<Vec<_>>()
                .join(", ");
            rows.push(format!(
                "    {list}{}",
                if (i + 1) * 5 < codes.len() { "," } else { "" }
            ));
        }
        rows.push("  ],".into());
        rows.push("  \"readings\": {".into());
        for (i, (code, v)) in readings.iter().enumerate() {
            rows.push(format!(
                "    \"{code}\": {v}{}",
                if i + 1 < readings.len() { "," } else { "" }
            ));
        }
        rows.push("  }".into());
        rows.push("}".into());
        Some(rows.join("\r\n"))
    }
    pub fn vcp_result(&self, n: u8) -> String {
        let d = &self.info;
        if d.id != self.current().id {
            return "—".into();
        }
        match d.values.get(&n) {
            Some(None) => match d.errors.get(&n) {
                Some(e) => format!("{} · {e}", self.t("readError")),
                None => self.t("readError").into(),
            },
            Some(Some((v, _))) => {
                let text = self.reading(n);
                if matches!(n, 96 | 182 | 204 | 214) && text != "—" && *v <= 255 {
                    format!("{text} · 0x{v:02X}")
                } else {
                    text
                }
            }
            None if !batch::BATCH.contains(&n) => self.t("manualVcp").into(),
            _ => "—".into(),
        }
    }
}

impl Scene {
    pub fn report_panel(&mut self, a: &App, x: i32, y: i32, w: i32) -> i32 {
        use view::Style::*;
        let Some(text) = a.report_text() else {
            return y;
        };
        let lines = if a.report_open {
            text.lines().count() as i32
        } else {
            0
        };
        let height = if a.report_open { 79 + lines * 19 } else { 59 };
        self.panel((x, y, w, height));
        self.button(
            (x + 10, y + 11, w - 157, 36),
            a.t("diagReport"),
            if a.report_open {
                "chevron-up"
            } else {
                "chevron-down"
            },
            Flat,
            Act::Report,
        );
        self.button(
            (x + w - 137, y + 11, 121, 36),
            a.t("copy"),
            "copy",
            Plain,
            Act::Copy,
        )
        .enabled = !a.busy;
        if a.report_open {
            let c = self.colors;
            self.shapes.push(view::Shape::Panel(
                (x + 16, y + 53, w - 32, lines * 19 + 12),
                c.side,
                c.edge,
                8,
            ));
            self.shapes.push(view::Shape::CopyArea(
                (x + 16, y + 53, w - 32, lines * 19 + 12),
                text.clone(),
            ));
            for (i, line) in text.lines().enumerate() {
                self.words(
                    (x + 29, y + 59 + i as i32 * 19, w - 58, 19),
                    line,
                    13,
                    400,
                    c.ink,
                );
            }
        }
        y + height
    }
}
