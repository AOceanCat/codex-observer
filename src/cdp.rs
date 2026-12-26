use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

const CDP_PROBE_TIMEOUT: Duration = Duration::from_millis(350);
const CDP_CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const CDP_HTTP_TIMEOUT: Duration = Duration::from_millis(1500);
const CDP_HTTP_MAX_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct CdpTarget {
    pub id: String,
    #[serde(rename = "type")]
    pub target_type: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(default, rename = "webSocketDebuggerUrl")]
    pub web_socket_debugger_url: Option<String>,
}

pub fn endpoint_available(debug_port: u16) -> bool {
    fetch_targets(debug_port, CDP_PROBE_TIMEOUT)
        .map(|targets| select_codex_page_target(&targets).is_some())
        .unwrap_or(false)
}

pub fn port_open(debug_port: u16) -> bool {
    let deadline = Instant::now() + CDP_PROBE_TIMEOUT;
    for ip in [IpAddr::V4(Ipv4Addr::LOCALHOST), IpAddr::V6(Ipv6Addr::LOCALHOST)] {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        if TcpStream::connect_timeout(&SocketAddr::new(ip, debug_port), remaining).is_ok() {
            return true;
        }
    }
    false
}

pub fn list_targets(debug_port: u16) -> Result<Vec<CdpTarget>> {
    fetch_targets(debug_port, CDP_HTTP_TIMEOUT)
}

fn fetch_targets(debug_port: u16, timeout: Duration) -> Result<Vec<CdpTarget>> {
    let deadline = Instant::now() + timeout;
    let mut last_err = None;
    for ip in [IpAddr::V4(Ipv4Addr::LOCALHOST), IpAddr::V6(Ipv6Addr::LOCALHOST)] {
        let addr = SocketAddr::new(ip, debug_port);
        match fetch_targets_from(addr, debug_port, deadline) {
            Ok(targets) => return Ok(targets),
            Err(err) => last_err = Some(err),
        }
    }
    Err(last_err.unwrap_or_else(|| anyhow::anyhow!("CDP endpoint unavailable on port {debug_port}")))
}

fn fetch_targets_from(addr: SocketAddr, debug_port: u16, deadline: Instant) -> Result<Vec<CdpTarget>> {
    let remaining = || deadline.saturating_duration_since(Instant::now());
    if remaining().is_zero() {
        bail!("CDP request timed out");
    }
    let mut stream = TcpStream::connect_timeout(&addr, remaining().min(CDP_CONNECT_TIMEOUT))
        .with_context(|| format!("connect {addr}"))?;
    stream.set_write_timeout(Some(remaining()))?;
    let req = format!(
        "GET /json HTTP/1.1\r\nHost: 127.0.0.1:{debug_port}\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes())?;

    let mut buf = Vec::new();
    let mut chunk = [0_u8; 8192];
    let mut expected_total: Option<usize> = None;
    while buf.len() < CDP_HTTP_MAX_BYTES {
        let rem = remaining();
        if rem.is_zero() {
            break;
        }
        let _ = stream.set_read_timeout(Some(rem));
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if expected_total.is_none() {
                    if let Some(sep) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let header = std::str::from_utf8(&buf[..sep]).unwrap_or("");
                        if let Some(cl) = parse_content_length(header) {
                            expected_total = Some(sep + 4 + cl);
                        }
                    }
                }
                if let Some(total) = expected_total {
                    if buf.len() >= total {
                        break;
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => break,
            Err(e) => return Err(e.into()),
        }
    }

    let body = extract_http_body(&buf)?;
    let targets: Vec<CdpTarget> = serde_json::from_slice(body).context("parse /json targets")?;
    Ok(targets)
}

fn parse_content_length(header: &str) -> Option<usize> {
    for line in header.lines() {
        if let Some((name, val)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                return val.trim().parse::<usize>().ok();
            }
        }
    }
    None
}

fn extract_http_body(raw: &[u8]) -> Result<&[u8]> {
    let sep = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .context("invalid HTTP response from CDP")?;
    let header = std::str::from_utf8(&raw[..sep]).unwrap_or("");
    if !header.starts_with("HTTP/1.1 200") && !header.starts_with("HTTP/1.0 200") {
        bail!("unexpected CDP HTTP status: {}", header.lines().next().unwrap_or(""));
    }
    let body = &raw[sep + 4..];
    if let Some(cl) = parse_content_length(header) {
        if body.len() >= cl {
            return Ok(&body[..cl]);
        }
    }
    Ok(body)
}

pub fn select_codex_page_target(targets: &[CdpTarget]) -> Option<&CdpTarget> {
    let pages: Vec<&CdpTarget> = targets
        .iter()
        .filter(|t| {
            t.target_type == "page"
                && t.web_socket_debugger_url.is_some()
                && !t.url.starts_with("devtools://")
                && !t.url.starts_with("chrome-devtools://")
        })
        .collect();

    if pages.is_empty() {
        return None;
    }

    // Prefer app:// main Codex renderer window
    if let Some(t) = pages.iter().find(|t| t.url.starts_with("app://")) {
        return Some(*t);
    }
    if let Some(t) = pages
        .iter()
        .find(|t| t.title.to_ascii_lowercase().contains("codex") || t.title.to_ascii_lowercase().contains("chatgpt"))
    {
        return Some(*t);
    }
    Some(pages[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_app_page_over_devtools_and_workers() {
        let targets = vec![
            CdpTarget {
                id: "1".into(),
                target_type: "worker".into(),
                title: "worker".into(),
                url: "app://-/worker.js".into(),
                web_socket_debugger_url: Some("ws://127.0.0.1:9229/devtools/page/1".into()),
            },
            CdpTarget {
                id: "2".into(),
                target_type: "page".into(),
                title: "DevTools".into(),
                url: "devtools://devtools/bundled/inspector.html".into(),
                web_socket_debugger_url: Some("ws://127.0.0.1:9229/devtools/page/2".into()),
            },
            CdpTarget {
                id: "3".into(),
                target_type: "page".into(),
                title: "Codex".into(),
                url: "app://-/index.html".into(),
                web_socket_debugger_url: Some("ws://127.0.0.1:9229/devtools/page/3".into()),
            },
        ];
        let picked = select_codex_page_target(&targets).unwrap();
        assert_eq!(picked.id, "3");
    }
}
