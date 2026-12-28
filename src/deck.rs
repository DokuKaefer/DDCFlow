//! Optional Stream Deck host. No network service, discovery or credentials.
use crate::{
    api_client,
    api_protocol::{PIPE, Request},
    http::Handle,
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::{Win32::Networking::WinHttp::*, w};

const ACTION: &str = "com.dokukaefer.ddcflowrust.activate";
struct Socket {
    ws: Handle,
    _connection: Handle,
    _session: Handle,
}
impl Socket {
    fn open(port: u16) -> Option<Self> {
        // SAFETY: null optional arguments have zero lengths. All handles stay alive
        // through upgrade. Only the local application may supply the port.
        unsafe {
            let session = Handle::take(WinHttpOpen(
                w!("DDCFlow"),
                WINHTTP_ACCESS_TYPE_NO_PROXY,
                null(),
                null(),
                0,
            ))?;
            if WinHttpSetTimeouts(session.0, 2000, 2000, 4000, 0) == 0 {
                return None;
            }
            let connection = Handle::take(WinHttpConnect(session.0, w!("127.0.0.1"), port, 0))?;
            let req = Handle::take(WinHttpOpenRequest(
                connection.0,
                w!("GET"),
                w!("/"),
                null(),
                null(),
                null(),
                0,
            ))?;
            let flags = WINHTTP_DISABLE_REDIRECTS;
            if WinHttpSetOption(
                req.0,
                WINHTTP_OPTION_DISABLE_FEATURE,
                (&flags as *const u32).cast(),
                4,
            ) == 0
                || WinHttpSetOption(req.0, WINHTTP_OPTION_UPGRADE_TO_WEB_SOCKET, null(), 0) == 0
                || WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0) == 0
                || WinHttpReceiveResponse(req.0, null_mut()) == 0
            {
                return None;
            }
            let ws = Handle::take(WinHttpWebSocketCompleteUpgrade(req.0, 0))?;
            Some(Self {
                ws,
                _connection: connection,
                _session: session,
            })
        }
    }
    fn post(&self, event: Value) -> Option<()> {
        let bytes = serde_json::to_vec(&event).ok()?;
        // SAFETY: synchronous send borrows the serialized message until return.
        (unsafe {
            WinHttpWebSocketSend(
                self.ws.0,
                WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE,
                bytes.as_ptr().cast(),
                bytes.len().try_into().ok()?,
            )
        } == 0)
            .then_some(())
    }
    fn read(&self) -> Option<Value> {
        let mut bytes = Vec::new();
        loop {
            let (mut fragment, mut n, mut kind) = ([0u8; 8192], 0, 0);
            // SAFETY: the receive buffer and both output parameters are writable for this call.
            if unsafe {
                WinHttpWebSocketReceive(
                    self.ws.0,
                    fragment.as_mut_ptr().cast(),
                    fragment.len() as u32,
                    &mut n,
                    &mut kind,
                )
            } != 0
            {
                return None;
            }
            if n == 0 || bytes.len() + n as usize > 256 * 1024 {
                return None;
            }
            bytes.extend_from_slice(fragment.get(..n as usize)?);
            match kind {
                WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE => {
                    return serde_json::from_slice(&bytes).ok();
                }
                WINHTTP_WEB_SOCKET_UTF8_FRAGMENT_BUFFER_TYPE => (),
                _ => return None,
            }
        }
    }
}
fn selection<'a>(list: &'a [Value], current: &str, held: bool) -> Option<(&'a Value, bool)> {
    if list.is_empty() {
        return None;
    }
    if let Some(i) = list.iter().position(|p| p["id"] == current) {
        if held {
            return Some((&list[(i + 1) % list.len()], false));
        }
        return Some((&list[i], true));
    }
    if current.is_empty() || held {
        Some((list.first()?, false))
    } else {
        None
    }
}
fn command(context: &str, event: &str, payload: Value) -> Value {
    json!({"event":event,"context":context,"payload":payload})
}
fn release(
    context: &str,
    id: &str,
    held: bool,
    mut exchange: impl FnMut(Request) -> Option<Value>,
) -> Option<Vec<Value>> {
    let available = exchange(Request::Profiles {})?;
    let (p, activate) = selection(available["profiles"].as_array()?, id, held)?;
    let id = p["id"].as_str()?;
    let text = p["name"].as_str()?.chars().take(32).collect::<String>();
    let title = command(context, "setTitle", json!({"title":text,"target":0}));
    if activate {
        if exchange(Request::Activate {
            id: id.into(),
            require_confirmation: false,
        })?["accepted"]
            != true
        {
            return None;
        }
        Some(vec![title, command(context, "showOk", json!({}))])
    } else {
        Some(vec![
            command(context, "setSettings", json!({"profile":id})),
            title,
        ])
    }
}
pub fn run(args: &[String]) -> Option<()> {
    let arg = |k: &str| args.windows(2).find(|v| v[0] == k).map(|p| p[1].as_str());
    let uuid = arg("-pluginUUID")?;
    let port = arg("-port")?.parse::<u16>().ok()?;
    if port == 0
        || uuid.is_empty()
        || uuid.len() > 256
        || arg("-registerEvent")? != "registerPlugin"
    {
        return None;
    }
    let ws = Socket::open(port)?;
    ws.post(json!({"event":"registerPlugin","uuid":uuid}))?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    let simulated = args.first().is_some_and(|s| s == "--sandbox").then(|| {
        let list = monitor_core::workspace::Config::demo()
            .profiles
            .into_iter()
            .map(|p| json!({"id":p.id,"name":crate::lang::t("en",&p.id)}))
            .collect::<Vec<_>>();
        json!({"profiles":list})
    });
    let exchange = |r| {
        if let Some(data) = &simulated {
            return Some(crate::pipe::respond(r, data, &[], |_, _| true));
        }
        rt.block_on(api_client::exchange(PIPE, r))
            .ok()
            .filter(|v| v["ok"] == true)
    };
    let mut presses = BTreeMap::new();
    while let Some(v) = ws.read() {
        if v["action"] != ACTION {
            continue;
        }
        let Some(key) = v["context"]
            .as_str()
            .filter(|k| !k.is_empty() && k.len() < 512)
        else {
            continue;
        };
        let profile = v["payload"]["settings"]["profile"].as_str().unwrap_or("");
        match v["event"].as_str() {
            Some("willAppear" | "didReceiveSettings") if !profile.is_empty() => {
                if let Some(available) = exchange(Request::Profiles {})
                    && let Some(p) = available["profiles"]
                        .as_array()
                        .and_then(|list| list.iter().find(|p| p["id"] == profile))
                    && let Some(name) = p["name"].as_str()
                {
                    let title = name.chars().take(32).collect::<String>();
                    ws.post(command(key, "setTitle", json!({"title":title,"target":0})))?;
                }
            }
            Some("keyDown") if presses.len() < 128 => {
                presses.insert(key.to_owned(), Instant::now());
            }
            Some("willDisappear") => {
                presses.remove(key);
            }
            Some("keyUp") => {
                let Some(start) = presses.remove(key) else {
                    continue;
                };
                let held = start.elapsed() >= Duration::from_millis(750);
                let messages = release(key, profile, held, exchange);
                if let Some(list) = messages {
                    for message in list {
                        ws.post(message)?;
                    }
                } else {
                    ws.post(command(key, "showAlert", json!({})))?;
                }
            }
            _ => (),
        }
    }
    Some(())
}
#[test]
fn only_short_press_on_an_existing_assignment_requests_a_switch() {
    for (saved, held, act) in [
        ("", false, false),
        ("one", true, false),
        ("gone", false, false),
        ("one", false, true),
    ] {
        let mut count = 0;
        let reply = release("key", saved, held, |r| match r {
            Request::Profiles {} => {
                let choices = [
                    json!({"id":"one","name":"A"}),
                    json!({"id":"two","name":"B"}),
                ];
                Some(json!({"profiles":choices}))
            }
            Request::Activate {
                id,
                require_confirmation,
            } => {
                assert!(!require_confirmation);
                assert_eq!(id, "one");
                count += 1;
                Some(json!({"accepted":true}))
            }
            _ => unreachable!(),
        });
        assert_eq!(count, usize::from(act));
        if held {
            assert_eq!(reply.unwrap()[0]["payload"]["profile"], "two");
        }
    }
}

#[test]
fn short_press_and_local_api_use_only_the_saved_profile_id() {
    let mut a = crate::App::new(null_mut(), true);
    let p = &mut a.cfg.profiles[0];
    p.inputs.clear();
    p.levels.insert("demo-1".into(), [Some(0), None, None]);
    let id = p.id.clone();
    let data = serde_json::to_value(&a.cfg).unwrap();
    let (send, jobs) = std::sync::mpsc::channel();
    a.worker.send = send;
    let result = release("key", &id, false, |req| {
        Some(crate::pipe::respond(req, &data, &[], |key, ask| {
            a.requested_profile(&key, ask).is_ok()
        }))
    });
    assert!(result.is_some());
    assert!(
        matches!(jobs.try_recv(),Ok(crate::engine::Job::Apply(ops)) if ops.len()==1 && ops[0].input.is_none() && ops[0].levels[0]==Some(0))
    );
    assert!(jobs.try_recv().is_err());
}
