// Copyright DokuKaefer
// SPDX-License-Identifier: GPL-3.0-only
use crate::api_protocol::Request;
use serde_json::Value;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::windows::named_pipe::ClientOptions,
    time::{Duration, sleep, timeout},
};

// A busy pipe can be opened again. Never replay a submitted activation.
pub async fn exchange(name: &str, request: Request) -> Result<Value, &'static str> {
    let mut message = serde_json::to_vec(&request).map_err(|_| "apiBadReply")?;
    message.push(b'\n');
    if message.len() > 4096 {
        return Err("apiBadReply");
    }
    let mut pipe = timeout(Duration::from_secs(2), async {
        loop {
            match ClientOptions::new().open(name) {
                Ok(client) => return Ok(client),
                Err(e) if e.raw_os_error() == Some(231) => sleep(Duration::from_millis(40)).await,
                Err(_) => return Err("apiOffline"),
            }
        }
    })
    .await
    .map_err(|_| "apiBusy")??;
    timeout(Duration::from_secs(4), async {
        pipe.write_all(&message)
            .await
            .map_err(|_| "apiInterrupted")?;
        let mut bytes = Vec::new();
        BufReader::new(pipe.take(1024 * 1024))
            .read_until(b'\n', &mut bytes)
            .await
            .map_err(|_| "apiInterrupted")?;
        if !bytes.ends_with(b"\n") {
            return Err("apiInterrupted");
        }
        let value: Value = serde_json::from_slice(&bytes).map_err(|_| "apiBadReply")?;
        let valid = match value["ok"].as_bool() {
            Some(false) => value["error"].is_string(),
            Some(true) => match request {
                Request::Profiles {} => value["profiles"].as_array().is_some_and(|p| {
                    p.iter()
                        .all(|v| v["id"].is_string() && v["name"].is_string())
                }),
                Request::Monitors {} => value["monitors"].as_array().is_some_and(|m| {
                    m.iter()
                        .all(|v| v["name"].is_string() && v["number"].is_string())
                }),
                Request::Activate { .. } => value["accepted"] == true,
            },
            None => false,
        };
        if !valid {
            return Err("apiBadReply");
        }
        Ok(value)
    })
    .await
    .map_err(|_| "apiInterrupted")?
}
