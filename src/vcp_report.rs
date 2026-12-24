//! Diagnostic presentation is independent of panel identities and saved labels.
use super::*;
use engine::Diagnostics;
use std::collections::BTreeMap;

impl ddc::DdcFailure {
    pub fn code(&self) -> u8 {
        match self {
            Self::Read { code, .. } | Self::Write { code, .. } => *code,
        }
    }
    pub fn message(&self) -> &'static str {
        match self {
            Self::Read { code, .. } => match code {
                16 => "readBrightness",
                18 => "readContrast",
                98 => "readVolume",
                _ => "readError",
            },
            Self::Write { code, .. } => match code {
                16 => "writeBrightness",
                18 => "writeContrast",
                98 => "writeVolume",
                96 => "writeInput",
                _ => "writeError",
            },
        }
    }
}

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
        if self.id != data.id || data.mode.is_some() {
            *self = data;
            return;
        }
        self.errors.retain(|n, _| !data.values.contains_key(n));
        self.errors.append(&mut data.errors);
        self.values.append(&mut data.values);
    }
    pub fn usable(&self, n: u8) -> bool {
        let Some(Some((v, max))) = self.values.get(&n).copied() else {
            return false;
        };
        match n {
            0x60 => (1..=255).contains(&v),
            0x10 | 0x12 | 0x62 => (1..=65535).contains(&max) && v <= max,
            _ => true,
        }
    }
    pub fn basics(&self) -> usize {
        engine::BASICS
            .into_iter()
            .filter(|n| self.usable(*n))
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
                let named = match n {
                    96 => (1..=255).contains(v),
                    182 => (1..=9).contains(&(v & 255)),
                    204 => (1..=37).contains(v),
                    214 => (1..=4).contains(v),
                    _ => false,
                };
                if named && text != "—" {
                    format!("{text} · 0x{v:02X}")
                } else {
                    text
                }
            }
            None if !batch::BATCH.contains(&n) => self.t("manualVcp").into(),
            None if d.mode.is_some() => self.t("notQueried").into(),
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
