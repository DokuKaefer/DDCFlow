// Copyright DokuKaefer
// SPDX-License-Identifier: GPL-3.0-only
use serde::Deserialize;
use serde_json::{Value, json};
use std::{io, mem::size_of, ptr::null_mut, sync::Mutex, time::Duration};

use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::windows::named_pipe::{NamedPipeServer, ServerOptions},
    time::timeout,
};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::{
        Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW, SECURITY_ATTRIBUTES,
    },
};

use crate::api_protocol::{PIPE, Request};
const LIMIT: u64 = 4096;

#[derive(Deserialize, serde::Serialize)]
pub struct Monitor {
    pub number: String,
    pub name: String,
    pub input: Option<u32>,
    pub brightness: Option<u8>,
    pub contrast: Option<u8>,
    pub volume: Option<u8>,
    pub blocked: bool,
}

pub(crate) fn respond(
    req: Request,
    config: &Value,
    monitors: &[Monitor],
    activate: impl FnOnce(String, bool) -> bool,
) -> Value {
    let profiles = config["profiles"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    match req {
        Request::Profiles {} => {
            json!({"ok":true,"profiles":profiles.iter().map(|p|json!({"id":p["id"],"name":p["name"]})).collect::<Vec<_>>()})
        }
        Request::Monitors {} => json!({"ok":true,"monitors":monitors}),
        Request::Activate {
            id,
            require_confirmation,
        } => {
            if id.is_empty() || profiles.iter().filter(|p| p["id"] == id).count() != 1 {
                return json!({"ok":false,"error":"unknownProfile"});
            }
            if activate(id, require_confirmation) {
                json!({"ok":true,"accepted":true})
            } else {
                json!({"ok":false,"error":"unavailable"})
            }
        }
    }
}

fn open(name: &str) -> io::Result<NamedPipeServer> {
    // Owner Rights only. Do not inherit a permissive default named-pipe DACL.
    let sddl: Vec<u16> = "D:P(A;;GA;;;OW)\0".encode_utf16().collect();
    let mut descriptor = null_mut();
    // The descriptor lives until CreateNamedPipe returns. Windows makes its own copy.
    unsafe {
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            1,
            &mut descriptor,
            null_mut(),
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let mut attrs = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        };
        let pipe = ServerOptions::new()
            .first_pipe_instance(true)
            .max_instances(1)
            .reject_remote_clients(true)
            .create_with_security_attributes_raw(
                name,
                (&mut attrs as *mut SECURITY_ATTRIBUTES).cast(),
            );
        LocalFree(descriptor);
        pipe
    }
}
async fn exchange(
    pipe: &mut NamedPipeServer,
    handler: impl FnOnce(Request) -> Value,
) -> io::Result<()> {
    let mut line = Vec::new();
    let mut reader = BufReader::new((&mut *pipe).take(LIMIT));
    reader.read_until(b'\n', &mut line).await?;
    let request = if line.ends_with(b"\n") {
        serde_json::from_slice::<Request>(&line).ok()
    } else {
        None
    };
    let mut reply = request
        .map_or_else(|| json!({"ok":false,"error":"invalidRequest"}), handler)
        .to_string();
    reply.push('\n');
    pipe.write_all(reply.as_bytes()).await?;
    // Wait for the peer to finish reading before DisconnectNamedPipe discards buffers.
    let _ = pipe.read(&mut [0u8; 1]).await;
    Ok(())
}

use std::sync::{Arc, mpsc};
use tokio::sync::oneshot;
#[derive(Default)]
pub struct Server {
    data: Arc<Mutex<(Value, Vec<Monitor>, bool)>>,
    end: Option<oneshot::Sender<()>>,
    requests: Option<mpsc::Receiver<(String, bool)>>,
    check: Option<mpsc::Receiver<Result<String, &'static str>>>,
}
impl Server {
    pub fn suspend(&self) {
        if let Ok(mut cache) = self.data.lock() {
            cache.2 = false;
        }
    }
    pub fn stop(&mut self) {
        if let Some(end) = self.end.take() {
            let _ = end.send(());
        }
        self.requests = None;
        self.check = None;
    }
    pub fn update(
        &mut self,
        profiles: Value,
        monitors: Vec<Monitor>,
        enabled: bool,
    ) -> crate::Check<()> {
        let mut list = json!({});
        list["profiles"] = profiles;
        *self.data.lock().map_err(|_| "apiFailed")? = (list, monitors, enabled);
        if self.end.as_ref().is_some_and(|s| !s.is_closed()) {
            return Ok(());
        }
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| "apiFailed")?;
        let mut pipe = {
            let _guard = rt.enter();
            open(PIPE).map_err(|_| "apiFailed")?
        };
        let (end, done) = oneshot::channel();
        let (tx, rx) = mpsc::sync_channel(4);
        let data = self.data.clone();
        self.end = Some(end);
        self.requests = Some(rx);
        std::thread::spawn(move || {
            rt.block_on(async move {
                let task = tokio::spawn(async move {
                    while pipe.connect().await.is_ok() {
                        let _ = timeout(
                            Duration::from_secs(4),
                            exchange(&mut pipe, |request| {
                                if let Ok(cache) = data.lock() {
                                    respond(request, &cache.0, &cache.1, |id, ask| {
                                        cache.2 && tx.try_send((id, ask)).is_ok()
                                    })
                                } else {
                                    json!({"ok":false,"error":"unavailable"})
                                }
                            }),
                        )
                        .await;
                        if pipe.disconnect().is_err() {
                            break;
                        }
                    }
                });
                let _ = done.await;
                task.abort();
            })
        });
        Ok(())
    }
    pub fn next(&self) -> Option<(String, bool)> {
        self.requests.as_ref()?.try_recv().ok()
    }
    pub fn test(&mut self, i: usize, id: String) -> crate::Check<()> {
        if self.check.is_some() {
            return Err("apiBusy");
        }
        let (send, recv) = mpsc::channel();
        self.check = Some(recv);
        std::thread::spawn(move || {
            let result = (|| {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|_| "apiFailed")?;
                let req = match i {
                    1 => Request::Profiles {},
                    3 => Request::Activate {
                        id,
                        require_confirmation: true,
                    },
                    _ => Request::Monitors {},
                };
                let v = rt.block_on(crate::api_client::exchange(PIPE, req))?;
                if v["ok"] != true {
                    return Err("apiUnavailable");
                }
                serde_json::to_string_pretty(&v).map_err(|_| "apiBadReply")
            })();
            let _ = send.send(result);
        });
        Ok(())
    }
    pub fn result(&mut self) -> Option<Result<String, &'static str>> {
        let result = self.check.as_ref()?.try_recv().ok()?;
        self.check = None;
        Some(result)
    }
}
#[test]
fn rejects_unlisted_activation() {
    let v = respond(
        Request::Activate {
            require_confirmation: true,
            id: "missing".into(),
        },
        &Value::Null,
        &[],
        |_, _| panic!(),
    );
    assert_eq!(v["ok"], false);
}

#[test]
fn isolated_local_api_exchanges_complete_responses() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let name = format!("{PIPE}.test.{}", crate::model::unique());
        let mut server = open(&name).unwrap();
        let responder = tokio::spawn(async move {
            let mut profiles = json!({});
            profiles["profiles"] = json!([{"id":"test","name":"Demo"}]);
            let mut accepted = 0;
            for _ in 0..3 {
                server.connect().await.unwrap();
                exchange(&mut server, |request| {
                    respond(request, &profiles, &[], |id, ask| {
                        assert!(ask);
                        assert_eq!(id, "test");
                        accepted += 1;
                        true
                    })
                })
                .await
                .unwrap();
                server.disconnect().unwrap();
            }
            accepted
        });
        let result = crate::api_client::exchange(&name, Request::Profiles {})
            .await
            .unwrap();
        assert_eq!(result["profiles"][0]["name"], "Demo");
        let denied = crate::api_client::exchange(
            &name,
            Request::Activate {
                require_confirmation: true,
                id: "invalid".into(),
            },
        )
        .await
        .unwrap();
        assert_eq!(denied["ok"], false);
        let valid = crate::api_client::exchange(
            &name,
            Request::Activate {
                require_confirmation: true,
                id: "test".into(),
            },
        )
        .await
        .unwrap();
        assert_eq!(valid["accepted"], true);
        assert_eq!(
            timeout(Duration::from_secs(3), responder)
                .await
                .unwrap()
                .unwrap(),
            1
        );
    });
}
