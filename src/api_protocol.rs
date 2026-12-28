// Copyright DokuKaefer
// SPDX-License-Identifier: GPL-3.0-only
pub const PIPE: &str = r"\\.\pipe\DDCFlow.RustPreview.v1";

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(tag = "method", rename_all = "lowercase", deny_unknown_fields)]
pub enum Request {
    Profiles {},
    Monitors {},
    Activate {
        id: String,
        // Optional stricter policy for the tester. Older clients omit it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        require_confirmation: bool,
    },
}
