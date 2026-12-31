//! Obtain account limits independently of turns. Use the bundled Codex CLI's
//! authenticated stdio transport, never read credentials or open a network port.
use crate::{packaged_launch, stats::SessionStats};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Stdio};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const PERIOD: u64 = 60;
const MAX_AGE: u64 = 150;
#[derive(Clone, Copy, Debug, PartialEq)]
struct Window {
    left: f64,
    reset: u64,
    at: u64,
}
type Limits = [Option<Window>; 2];
static CACHE: Mutex<Limits> = Mutex::new([None; 2]);

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn parse(result: &Value, at: u64) -> Limits {
    let limits = result
        .pointer("/rateLimitsByLimitId/codex")
        .filter(|v| v.is_object())
        .unwrap_or(&result["rateLimits"]);
    let mut values = [None; 2];
    if limits["limitId"].as_str().is_some_and(|s| s != "codex") {
        return values;
    }
    for field in ["primary", "secondary"] {
        let q = &limits[field];
        let index = match q["windowDurationMins"].as_u64() {
            Some(300) => 0,
            Some(10080) => 1,
            _ => continue,
        };
        let (Some(used), Some(reset)) = (q["usedPercent"].as_f64(), q["resetsAt"].as_u64()) else {
            continue;
        };
        if (0.0..=100.0).contains(&used) && reset > at / 1000 {
            values[index] = Some(Window {
                left: 100.0 - used,
                reset,
                at,
            });
        }
    }
    values
}

fn apply(s: &mut SessionStats, values: Limits, time: u64) {
    for (i, (value, reset, stamp)) in [
        (&mut s.five, &mut s.five_reset, &mut s.five_at),
        (&mut s.week, &mut s.week_reset, &mut s.week_at),
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(w) = values[i]
            && w.reset > time / 1000
            && w.at >= *stamp
            && time
                .checked_sub(w.at)
                .is_some_and(|age| age <= MAX_AGE * 1000)
        {
            *value = Some(w.left);
            *reset = Some(w.reset);
            *stamp = w.at;
            s.live_quota_at[i] = Some(w.at);
        }
    }
}

// Keep account samples in memory so an idle gap or a single log event
// doesn't discard the opening reading. Never count later turns as the end.
use std::sync::atomic::{AtomicU64, Ordering};
static REFRESH: AtomicU64 = AtomicU64::new(0);
static SAMPLES: Mutex<Vec<Window>> = Mutex::new(Vec::new());

fn measured(samples: &[Window], begin: u64, end: u64) -> Option<f64> {
    let a = samples.iter().rev().find(|w| w.at <= begin && begin-w.at <= 65_000)?;
    let b = samples.iter().find(|w| w.at >= end && w.at-end <= 10_000)?;
    (end > begin && a.reset > b.at/1000 && a.reset.abs_diff(b.reset) <= 30
        && a.left >= b.left).then_some(a.left-b.left)
}

pub fn merge(s: &mut SessionStats) {
    if s.state == "complete" && s.delta[0].is_none()
        && let Some(begin) = s.turn_begin_ms
        && let Some(end) = s.completed_at.as_deref().and_then(crate::stats::parse_iso_ms)
            .and_then(|v| u64::try_from(v).ok())
        && now().checked_sub(end).is_some_and(|age| age < 30_000)
    {
        let samples = SAMPLES.lock().unwrap_or_else(|e| e.into_inner());
        s.delta[0] = measured(&samples, begin, end);
        if samples.last().is_some_and(|w| w.at < end) && now().saturating_sub(end) < 9_000 {
            REFRESH.fetch_max(end, Ordering::Relaxed);
        }
    }
    let values = *CACHE.lock().unwrap_or_else(|e| e.into_inner());
    apply(s, values, now());
}

struct Server {
    child: Child,
    replies: mpsc::Receiver<Value>,
    seq: u64,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.child.stdin.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    fn start() -> Option<Self> {
        let app = packaged_launch::discover_codex_install().ok()?;
        let exe = app.executable.parent()?.join("resources").join("codex.exe");
        if !exe.is_file() {
            return None;
        }
        let mut child = packaged_launch::hidden_command(exe)
            .args(["app-server", "--stdio"])
            .current_dir(std::env::var_os("USERPROFILE")?)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdout = child.stdout.take()?;
        let (tx, replies) = mpsc::sync_channel(4);
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if let Ok(v) = serde_json::from_str::<Value>(&line)
                    && v["id"].is_u64()
                    && v.get("method").is_none()
                    && tx.send(v).is_err()
                {
                    break;
                }
            }
        });
        let mut server = Self {
            child,
            replies,
            seq: 0,
        };
        server.request(
            "initialize",
            json!({"clientInfo":{"name":"codex_observer","version":env!("CARGO_PKG_VERSION")}}),
        )?;
        writeln!(
            server.child.stdin.as_mut()?,
            "{}",
            json!({"method":"initialized"})
        )
        .ok()?;
        Some(server)
    }

    fn request(&mut self, method: &str, params: Value) -> Option<Value> {
        self.seq += 1;
        let msg = json!({"id":self.seq,"method":method,"params":params});
        writeln!(self.child.stdin.as_mut()?, "{msg}").ok()?;
        let reply = self.replies.recv_timeout(Duration::from_secs(10)).ok()?;
        (reply["id"] == self.seq && reply["result"].is_object()).then(|| reply["result"].clone())
    }
}

fn next_delay(values: Limits, time: u64) -> u64 {
    values
        .into_iter()
        .flatten()
        .map(|w| w.reset.saturating_sub(time / 1000) + 1)
        .min()
        .unwrap_or(PERIOD)
        .min(PERIOD)
}

pub fn start() {
    std::thread::spawn(|| {
        let mut server: Option<Server> = None;
        let mut retry = 15;
        let mut previous = None;
        loop {
            if server.is_none() {
                server = Server::start();
            }
            let at = now();
            let result = server
                .as_mut()
                .and_then(|s| s.request("account/rateLimits/read", json!({})));
            let values = result.as_ref().map(|r| parse(r, at)).unwrap_or_default();
            let ok = values.iter().any(Option::is_some);
            if previous != Some(ok) {
                crate::log_line(if ok {
                    "account limits connected"
                } else {
                    "account limits unavailable; using session records"
                });
                previous = Some(ok);
            }
            let delay = if ok {
                if let Some(w) = values[0] {
                    let mut samples = SAMPLES.lock().unwrap_or_else(|e| e.into_inner());
                    if samples.len() >= 512 { samples.remove(0); }
                    samples.push(w);
                }
                *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = values;
                retry = 15;
                next_delay(values, now())
            } else {
                server = None;
                let delay = retry;
                retry = (retry * 2).min(300);
                delay
            };
            let start = Instant::now();
            let deadline = now() + delay * 1000;
            while now() < deadline && start.elapsed().as_secs() < delay {
                if ok && REFRESH.load(Ordering::Relaxed) > at { break; }
                std::thread::sleep(Duration::from_secs(1));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completion_samples() {
        let a = Window { left: 95., reset: 500, at: 1000 };
        let b = Window { left: 92., reset: 506, at: 81000 };
        assert_eq!(measured(&[a,b], 2000, 80000), Some(3.));
        assert_eq!(measured(&[a,b], 2000, 70000), None);
        assert_eq!(measured(&[a,b], 70000, 80000), None);
        assert_eq!(measured(&[a,Window{reset:900,..b}], 2000, 80000), None);
    }
    #[test]
    fn independent_windows_and_resets() {
        let result = json!({"rateLimits":{"limitId":"other"},"rateLimitsByLimitId":{"codex":{
            "secondary":{"windowDurationMins":300,"usedPercent":20,"resetsAt":105},
            "primary":{"windowDurationMins":10080,"usedPercent":100,"resetsAt":500}}}});
        let values = parse(&result, 100000);
        assert_eq!(next_delay(values, 100000), 6);
        let mut s = SessionStats::default();
        apply(&mut s, values, 101000);
        assert_eq!((s.five, s.week), (Some(80.), Some(0.)));
        let mut s = SessionStats::default();
        apply(&mut s, values, 105000);
        assert_eq!((s.five, s.week), (None, Some(0.)));
    }
    #[test]
    fn respects_newer_log_and_fallback() {
        let values = parse(
            &json!({"rateLimits":{
                "primary":{"windowDurationMins":300,"usedPercent":101,"resetsAt":800},
                "secondary":{"windowDurationMins":10080,"usedPercent":25,"resetsAt":900}
            }}),
            100000,
        );
        assert!(values[0].is_none());
        let mut s = SessionStats {
            week: Some(64.),
            week_at: 100001,
            ..Default::default()
        };
        apply(&mut s, values, 101000);
        assert_eq!(s.week, Some(64.));
        let mut s = SessionStats::default();
        apply(&mut s, values, 251000);
        assert_eq!(s.week, None);
        assert_eq!(
            parse(
                &json!({"rateLimits":{"limitId":"other","primary":{"windowDurationMins":300,"usedPercent":0,"resetsAt":900}}}),
                100000
            ),
            [None; 2]
        );
    }
    #[test]
    #[ignore = "requires installed Codex and signed-in account"]
    fn live_read_without_turn() {
        let mut server = Server::start().unwrap();
        for _ in 0..2 {
            let result = server
                .request("account/rateLimits/read", json!({}))
                .unwrap();
            assert!(parse(&result, now()).iter().all(Option::is_some));
        }
    }
}
