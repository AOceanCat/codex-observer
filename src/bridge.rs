use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

use crate::stats;

const BINDING_NAME: &str = "__codexObserverBinding";
const OBSERVER_SCRIPT: &str = include_str!("observer.js");
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

fn cdp_cmd(method: &str, params: Value) -> String {
    json!({
        "id": next_id(),
        "method": method,
        "params": params,
    })
    .to_string()
}

pub async fn run_session(ws_url: &str) -> Result<()> {
    let (ws_stream, _) = tokio::time::timeout(Duration::from_secs(5), connect_async(ws_url))
        .await
        .context("CDP websocket connect timeout")?
        .with_context(|| format!("CDP websocket connect {ws_url}"))?;

    let (mut write, mut read) = ws_stream.split();

    for msg in [
        cdp_cmd("Runtime.enable", json!({})),
        cdp_cmd("Page.enable", json!({})),
        cdp_cmd("Runtime.addBinding", json!({ "name": BINDING_NAME })),
        cdp_cmd(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": OBSERVER_SCRIPT }),
        ),
        cdp_cmd(
            "Runtime.evaluate",
            json!({
                "expression": OBSERVER_SCRIPT,
                "returnByValue": false,
                "awaitPromise": false,
            }),
        ),
    ] {
        write.send(Message::Text(msg.into())).await?;
    }

    crate::log_line(&format!("observer injected into {ws_url}"));

    let mut health_tick = tokio::time::interval(Duration::from_secs(10));
    health_tick.tick().await; // skip immediate first tick

    loop {
        tokio::select! {
            _ = health_tick.tick() => {
                // Re-inject silently if document reloaded and lost our custom element
                let check = cdp_cmd(
                    "Runtime.evaluate",
                    json!({
                        "expression": format!("if (!window.__codexObserverInstalled) {{ {OBSERVER_SCRIPT} }}"),
                        "returnByValue": false,
                    }),
                );
                if write.send(Message::Text(check.into())).await.is_err() {
                    bail!("CDP send failed during health check");
                }
            }
            maybe_msg = read.next() => {
                let Some(Ok(msg)) = maybe_msg else {
                    break;
                };
                match msg {
                    Message::Text(text) => {
                        let Ok(val) = serde_json::from_str::<Value>(&text) else {
                            continue;
                        };
                        let method = val.get("method").and_then(Value::as_str).unwrap_or("");
                        if method == "Runtime.bindingCalled" {
                            let name = val.pointer("/params/name").and_then(Value::as_str).unwrap_or("");
                            if name == BINDING_NAME {
                                let payload_str = val
                                    .pointer("/params/payload")
                                    .and_then(Value::as_str)
                                    .unwrap_or("{}");
                                let Ok(req) = serde_json::from_str::<Value>(payload_str) else {
                                    continue;
                                };
                                let req_id = req.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                                if req_id.is_empty() {
                                    continue;
                                }
                                let thread_id = req
                                    .get("threadId")
                                    .and_then(Value::as_str)
                                    .filter(|s| !s.is_empty())
                                    .map(str::to_string);

                                let result = tokio::task::spawn_blocking(move || {
                                    stats::read_stats(thread_id.as_deref())
                                })
                                .await
                                .ok()
                                .flatten();

                                let data_json = match result {
                                    Some(s) => serde_json::to_string(&s).unwrap_or_else(|_| "null".into()),
                                    None => "null".into(),
                                };
                                let id_json = serde_json::to_string(&req_id).unwrap_or_else(|_| "\"\"".into());
                                let expr = format!(
                                    "if (typeof window.__codexObserverResolve === 'function') window.__codexObserverResolve({id_json}, {data_json});"
                                );
                                let eval = cdp_cmd(
                                    "Runtime.evaluate",
                                    json!({ "expression": expr, "returnByValue": false }),
                                );
                                if write.send(Message::Text(eval.into())).await.is_err() {
                                    break;
                                }
                            }
                        } else if method == "Page.loadEventFired" || method == "Page.frameNavigated" {
                            let is_main = val.pointer("/params/frame/parentId").is_none();
                            if is_main {
                                let eval = cdp_cmd(
                                    "Runtime.evaluate",
                                    json!({
                                        "expression": format!("if (!window.__codexObserverInstalled) {{ {OBSERVER_SCRIPT} }}"),
                                        "returnByValue": false,
                                    }),
                                );
                                let _ = write.send(Message::Text(eval.into())).await;
                            }
                        }
                    }
                    Message::Close(_) => break,
                    Message::Ping(p) => {
                        let _ = write.send(Message::Pong(p)).await;
                    }
                    _ => {}
                }
            }
        }
    }

    Ok(())
}
