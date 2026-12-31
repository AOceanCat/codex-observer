use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::SystemTime;

use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Default, Serialize)]
pub struct SessionStats {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pet_assets: Option<&'static str>,
    pub state: &'static str,
    #[serde(skip)]
    pub turn_begin_ms: Option<u64>,
    pub completed_at: Option<String>,
    pub turns: u64,
    pub request_top: Vec<(u64, u64, u64, u64, u64)>,
    pub last_input: Option<u64>,
    pub model: Option<String>,
    pub output: u64,
    pub reasoning: u64,
    pub compactions: u64,
    pub live_quota_at: [Option<u64>; 2],
    pub five_reset: Option<u64>,
    pub week_reset: Option<u64>,
    pub history: Vec<(String, Option<f64>, Option<f64>, u64)>,
    pub heavy: Vec<(u64, u64, u64)>,
    pub latest_cache: Option<f64>,
    pub ttft: Option<u64>,
    pub parts: [u64; 8],
    pub activity: [[u64; 2]; 4],
    pub operations: Vec<(String, u64)>,
    pub references: Vec<(String, u64, u64, u64)>,
    pub groups: [u64; 3],
    pub tools: Vec<(String, u64)>,
    pub files: Vec<(String, u64)>,
    pub skills: Vec<(String, u64)>,
    pub recent: Vec<String>,
    pub titles: HashMap<String, String>,
    pub fallback: bool,
    pub turn_tokens: u64,
    pub delta: [Option<f64>; 2],
    pub steps: u64,
    pub speed: Option<f64>,
    pub previous_speed: Option<f64>,
    pub total: u64,
    pub input: u64,
    pub cached: u64,
    pub used: u64,
    pub capacity: u64,
    pub five: Option<f64>,
    pub week: Option<f64>,
    #[serde(skip)]
    pub five_at: u64,
    #[serde(skip)]
    pub week_at: u64,
    pub stamp: Option<String>,
    pub thread_id: Option<String>,
}

struct CachedFile {
    len: u64,
    mtime: SystemTime,
    parser: RolloutParser,
    is_subagent: bool,
    stats: SessionStats,
}

struct StatsCache {
    by_path: HashMap<PathBuf, CachedFile>,
}

static CACHE: LazyLock<Mutex<StatsCache>> = LazyLock::new(|| {
    Mutex::new(StatsCache {
        by_path: HashMap::new(),
    })
});

fn codex_sessions_dir() -> Option<PathBuf> {
    if let Some(home) = std::env::var_os("CODEX_HOME").filter(|h| !h.is_empty()) {
        let p = PathBuf::from(home).join("sessions");
        return p.is_dir().then_some(p);
    }
    let userprofile = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    let p = PathBuf::from(userprofile).join(".codex").join("sessions");
    p.is_dir().then_some(p)
}

fn collect_rollout_files(dir: &Path, out: &mut Vec<(PathBuf, SystemTime, u64)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        if ft.is_dir() {
            collect_rollout_files(&path, out);
        } else if ft.is_file() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if name.starts_with("rollout-") && name.ends_with(".jsonl") {
                if let Ok(meta) = entry.metadata() {
                    let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                    out.push((path, mtime, meta.len()));
                }
            }
        }
    }
}

pub fn read_stats(thread_id: Option<&str>) -> Option<SessionStats> {
    if thread_id == Some("observer-white-dragon-v1") {
        return Some(SessionStats {
            pet_assets: Some(include_str!("white-dragon.json")),
            ..Default::default()
        });
    }
    // A new thread can exist before its first rollout. Keep account quotas available.
    let files = collect_rollout_files_root();
    let mut stats = lookup_in(thread_id, &files).unwrap_or_else(|| SessionStats {
        thread_id: thread_id.filter(|id| !id.is_empty()).map(str::to_owned),
        ..Default::default()
    });
    stats.fallback = thread_id.is_none_or(|x| x.trim().is_empty());
    if let Some(root) = codex_sessions_dir() {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs();
        if stats.five_reset.is_some_and(|r| r <= now) || stats.five_at / 1000 > now + 60 {
            stats.five = None;
            stats.five_reset = None;
            stats.five_at = 0;
        }
        if stats.week_reset.is_some_and(|r| r <= now) || stats.week_at / 1000 > now + 60 {
            stats.week = None;
            stats.week_reset = None;
            stats.week_at = 0;
        }
        let [five, week] = global_quota_from(&files, now);
        if five.reset > now && (stats.five.is_none() || five.at >= stats.five_at) {
            stats.five = Some(five.left);
            stats.five_reset = Some(five.reset);
            stats.five_at = five.at;
        }
        if week.reset > now && (stats.week.is_none() || week.at >= stats.week_at) {
            stats.week = Some(week.left);
            stats.week_reset = Some(week.reset);
            stats.week_at = week.at;
        }
        let index = root.with_file_name("session_index.jsonl");
        let revision = fs::metadata(&index)
            .ok()
            .map(|m| (m.len(), m.modified().ok()));
        type Snapshot = (
            std::time::Instant,
            Option<(u64, Option<SystemTime>)>,
            Vec<String>,
            HashMap<String, String>,
        );
        static RECENT: Mutex<Option<Snapshot>> = Mutex::new(None);
        let mut recent = RECENT.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((t, rev, list, titles)) = recent.as_ref() {
            if t.elapsed().as_secs() < 30 && *rev == revision {
                stats.recent = list.clone();
                stats.titles = titles.clone();
                return Some(stats);
            }
        }
        let names = File::open(index)
            .map(|f| read_names(BufReader::new(f)))
            .unwrap_or_default();
        let mut all = files;
        all.sort_by_key(|f| std::cmp::Reverse(f.1));
        for (path, _, _) in all {
            let Some(id) = rollout_thread(&path) else { continue };
            if id.len() != 36
                || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
                || stats.titles.contains_key(id)
            {
                continue;
            }
            let name = names.get(id).map(String::as_str).unwrap_or("");
            if name.eq_ignore_ascii_case("Guardian review") {
                continue;
            }
            let title = if name.is_empty() {
                format!(
                    "未命名会话 · {}",
                    path.file_stem().and_then(|s|s.to_str())?.get(8..24).unwrap_or("").replace('T', " ")
                )
            } else {
                name.to_owned()
            };
            stats.titles.insert(id.to_owned(), title);
            stats.recent.push(id.to_owned());
            if stats.recent.len() == 25 {
                break;
            }
        }
        *recent = Some((
            std::time::Instant::now(),
            revision,
            stats.recent.clone(),
            stats.titles.clone(),
        ));
    }
    Some(stats)
}
fn read_names(reader: impl BufRead) -> HashMap<String, String> {
    let mut names = HashMap::new();
    for line in reader.lines().map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if let (Some(id), Some(name)) = (v["id"].as_str(), v["thread_name"].as_str()) {
            let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
            if !name.is_empty() {
                names.insert(id.to_ascii_lowercase(), name.chars().take(160).collect());
            }
        }
    }
    names
}
#[test]
fn recent_titles_follow_renames() {
    let names = read_names(
        br#"{"id":"A","thread_name":"old"}
{"id":"A","thread_name":"new   name"}
{"id":"b","thread_name":"new name"}
{"id":"c""#
            .as_slice(),
    );
    assert_eq!(names.len(), 2);
    assert_eq!(names["a"], "new name");
}
// Continued sessions append _<segment UUID> after the original thread UUID.
fn rollout_thread(path: &Path) -> Option<&str> {
    let stem = path.file_stem()?.to_str()?.split('_').next()?;
    let (prefix,id) = stem.split_at_checked(stem.len().checked_sub(36)?)?;
    prefix.ends_with('-').then_some(id)
}

#[test]
fn resumed_rollout_id() {
    let id = "00000000-1111-2222-3333-444444444444";
    for suffix in ["","_12345678-1111-2222-3333-555555555555"] {
        let name = format!("rollout-2026-12-26T06-02-13-{id}{suffix}.jsonl");
        assert_eq!(rollout_thread(Path::new(&name)), Some(id));
    }
}

fn collect_rollout_files_root() -> Vec<(PathBuf, SystemTime, u64)> {
    let Some(root) = codex_sessions_dir() else {
        return Vec::new();
    };
    let mut files = Vec::new();
    collect_rollout_files(&root, &mut files);
    files
}

fn lookup_in(thread_id: Option<&str>, files: &[(PathBuf, SystemTime, u64)]) -> Option<SessionStats> {
    if files.is_empty() {
        return None;
    }
    let target_id = thread_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_lowercase());

    let mut sorted: Vec<&(PathBuf, SystemTime, u64)> = files.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    // If a specific thread_id is requested, compare matching segments by latest event timestamp / mtime.
    if let Some(ref tid) = target_id {
        let mut best: Option<(i64, SystemTime, SessionStats)> = None;
        for (path, mtime, len) in sorted {
            if rollout_thread(path).is_some_and(|id| id.eq_ignore_ascii_case(tid)) {
                if let Some((stats, _)) = load_or_cache(path, *len, *mtime) {
                    if stats.thread_id.as_deref().is_none_or(|id| id.eq_ignore_ascii_case(tid)) {
                        let stamp_ms = stats.stamp.as_deref().and_then(parse_iso_ms).unwrap_or(0);
                        let better = match &best {
                            None => true,
                            Some((best_ms, best_mtime, _)) => {
                                (stamp_ms, *mtime) > (*best_ms, *best_mtime)
                            }
                        };
                        if better {
                            best = Some((stamp_ms, *mtime, stats));
                        }
                    }
                }
            }
        }
        return best.map(|(_, _, s)| s);
    }

    // Fallback: latest non-subagent rollout file (with real token usage if available)
    let mut fallback: Option<SessionStats> = None;
    for (path, mtime, len) in sorted.into_iter().take(20) {
        if let Some((stats, is_subagent)) = load_or_cache(path, *len, *mtime) {
            if !is_subagent {
                if stats.state == "busy" || stats.state == "wait" { return Some(stats); }
                if stats.total > 0 {
                    return Some(stats);
                }
                if fallback.is_none() {
                    fallback = Some(stats);
                }
            }
        }
    }
    fallback
}

fn load_or_cache(path: &Path, len: u64, mtime: SystemTime) -> Option<(SessionStats, bool)> {
    let mut parser = {
        let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = cache.by_path.get(path) {
            if entry.len == len && entry.mtime == mtime {
                return Some((entry.stats.clone(), entry.is_subagent));
            }
        }
        cache
            .by_path
            .remove(path)
            .map(|e| e.parser)
            .unwrap_or_default()
    };

    parser.update(path, len, mtime)?;
    let (stats, is_subagent) = parser.snapshot();
    {
        let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        // Bound retained parsed sessions when browsing long histories.
        if cache.by_path.len() >= 64 && !cache.by_path.contains_key(path) {
            if let Some(old) = cache
                .by_path
                .iter()
                .min_by_key(|(_, f)| f.mtime)
                .map(|(p, _)| p.clone())
            {
                cache.by_path.remove(&old);
            }
        }
        cache.by_path.insert(
            path.to_path_buf(),
            CachedFile {
                len,
                mtime,
                parser,
                is_subagent,
                stats: stats.clone(),
            },
        );
    }
    Some((stats, is_subagent))
}

// Count only visible payload text. Never cache the text itself.
fn text_tokens(text: &str) -> u64 {
    use std::hash::{BuildHasher, RandomState};
    static HASH: LazyLock<RandomState> = LazyLock::new(RandomState::new);
    static MEM: LazyLock<Mutex<HashMap<(u64, usize), u64>>> = LazyLock::new(Default::default);
    if text.is_empty() {
        return 0;
    }
    let key = (HASH.hash_one(text), text.len());
    if let Some(n) = MEM
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&key)
        .copied()
    {
        return n;
    }
    let bpe = tiktoken_rs::o200k_base_singleton();
    let mut rem = text;
    let mut n = 0;
    while !rem.is_empty() {
        let end = rem.floor_char_boundary(rem.len().min(16384));
        let (chunk, tail) = rem.split_at(end);
        n += bpe.count_ordinary(chunk) as u64;
        rem = tail;
    }
    let mut mem = MEM.lock().unwrap_or_else(|e| e.into_inner());
    if mem.len() >= 32768 {
        mem.clear()
    }
    mem.insert(key, n);
    n
}
fn has_rule_wrapper(v: &Value) -> bool {
    let check_str = |s: &str| {
        let t = s.trim_start();
        t.starts_with("<environment_context>")
            || t.starts_with("<INSTRUCTIONS>")
            || t.starts_with("# AGENTS.md instructions")
    };
    match v {
        Value::String(s) => check_str(s),
        Value::Array(arr) => arr.iter().any(has_rule_wrapper),
        Value::Object(_) => ["text", "content"]
            .iter()
            .filter_map(|k| v.get(k))
            .any(has_rule_wrapper),
        _ => false,
    }
}

fn payload_tokens(v: &Value) -> u64 {
    match v {
        Value::String(t) => text_tokens(t),
        Value::Array(v) => v.iter().map(payload_tokens).sum(),
        Value::Object(_) => ["text", "content", "output", "input", "arguments"]
            .iter()
            .find_map(|k| v.get(k))
            .map(payload_tokens)
            .unwrap_or(0),
        _ => 0,
    }
}

// Recognize common shell file arguments without evaluating the command.
fn shell_file_arg(mut args: &str) -> Option<&str> {
    let mut skip_value = false;
    while !args.trim_start().is_empty() {
        args = args.trim_start();
        let token;
        if let Some(quote @ ('\'' | '"')) = args.chars().next() {
            (token, args) = args[1..].split_once(quote)?;
        } else {
            let end = args.find(char::is_whitespace).unwrap_or(args.len());
            (token, args) = args.split_at(end);
        }
        if skip_value {
            skip_value = false;
        } else if token.starts_with('-') {
            skip_value = matches!(token.to_ascii_lowercase().as_str(),
                "-encoding" | "-totalcount" | "-first" | "-last" | "-tail" | "-pattern"
                | "-readcount" | "-delimiter" | "-n" | "-c");
        } else if token.contains('.') {
            return Some(token);
        }
    }
    None
}

// Detect replacements that grew between polls without rereading a large rollout.
// Keep only a hash of the previous head and tail, never the sampled message text.
fn revision_sample(file: &mut File, len: u64) -> std::io::Result<u64> {
    use std::hash::{DefaultHasher, Hasher};
    use std::io::Read;
    let mut hash = DefaultHasher::new();
    let mut buf = [0u8; 4096];
    let n = len.min(buf.len() as u64) as usize;
    file.seek(SeekFrom::Start(0))?;
    file.read_exact(&mut buf[..n])?;
    hash.write(&buf[..n]);
    if len > n as u64 {
        file.seek(SeekFrom::Start(len - n as u64))?;
        file.read_exact(&mut buf[..n])?;
        hash.write(&buf[..n]);
    }
    Ok(hash.finish())
}

#[derive(Clone, Default)]
struct RolloutParser {
    offset: u64,
    sample: u64,
    len: u64,
    mtime: Option<SystemTime>,
    trailing_line: Option<String>,
    stats: SessionStats,
    is_subagent: bool,
    last_total_tokens: u64,
    current_output_tokens: u64,
    turn_start_output: Option<u64>,
    turn_start_ts_ms: Option<i64>,
    tools: HashMap<String, u64>,
    files: HashMap<String, u64>,
    skills: HashMap<String, u64>,
    start: u64,
    baseline: [Option<f64>; 2],
    resets: [Option<u64>; 2],
    calls: HashMap<String, (usize, usize, String, u64, Vec<(String, bool)>)>,
    requests: std::collections::HashSet<String>,
    request_output: u64,
    compact_ids: std::collections::HashSet<String>,
    has_activity: bool,
    has_boundary: bool,
    step: u64,
}

impl RolloutParser {
    fn update(&mut self, path: &Path, len: u64, mtime: SystemTime) -> Option<()> {
        if len < self.len || (len == self.len && self.mtime.is_some_and(|m| m != mtime)) {
            *self = Self::default();
        }
        let mut file = File::open(path).ok()?;
        if self.len > 0 && revision_sample(&mut file, self.len).ok()? != self.sample {
            *self = Self::default();
        }
        self.sample = revision_sample(&mut file, len).ok()?;
        file.seek(SeekFrom::Start(self.offset)).ok()?;
        let capped = std::io::Read::take(file, len.saturating_sub(self.offset));
        let mut reader = BufReader::new(capped);
        let mut buf = Vec::new();
        let mut bytes = self.offset;
        self.trailing_line = None;
        loop {
            buf.clear();
            let n = match reader.read_until(b'\n', &mut buf) {
                Ok(n) => n,
                Err(_) => return None,
            };
            if n == 0 {
                break;
            }
            bytes += n as u64;
            let ended_nl = buf.last() == Some(&b'\n');
            if let Ok(text) = std::str::from_utf8(&buf) {
                if ended_nl {
                    self.offset += n as u64;
                    self.parse_line(text);
                } else {
                    self.trailing_line = Some(text.to_owned());
                }
            } else if ended_nl {
                self.offset += n as u64;
            }
        }
        if bytes != len {
            return None;
        }
        self.len = len;
        self.mtime = Some(mtime);
        Some(())
    }

    fn snapshot(&self) -> (SessionStats, bool) {
        let mut owned;
        let p = if let Some(ref tail) = self.trailing_line {
            owned = self.clone();
            owned.trailing_line = None;
            owned.parse_line(tail);
            &owned
        } else {
            self
        };
        let mut stats = p.stats.clone();
        // If a turn is currently in progress, estimate live speed
        if let (Some(start_out), Some(start_ts), Some(last_stamp)) =
            (p.turn_start_output, p.turn_start_ts_ms, &stats.stamp)
        {
            let delta_out = p.current_output_tokens.saturating_sub(start_out).max(p.request_output);
            if delta_out > 0 {
                if let Some(end_ts) = parse_iso_ms(last_stamp) {
                    let diff = end_ts - start_ts;
                    if diff > 0 {
                        let spd = (delta_out as f64) / (diff as f64 / 1000.0);
                        stats.speed = Some((spd * 10.0).round() / 10.0);
                    }
                }
            }
        }
        let mut references: HashMap<String, (u64, u64, u64)> = HashMap::new();
        for (_, _, tool, cost, refs) in p.calls.values() {
            let label = format!(
                "[{}] {}",
                tool,
                refs.first().map(|x| x.0.as_str()).unwrap_or("")
            );
            stats.operations.push((label, *cost));
            for (file, write) in refs {
                let entry = references.entry(file.clone()).or_default();
                if *write {
                    entry.1 += 1
                } else {
                    entry.0 += 1
                }
                entry.2 += *cost / refs.len() as u64;
            }
        }
        stats
            .operations
            .sort_by_key(|x| (std::cmp::Reverse(x.1), x.0.clone()));
        stats.operations.truncate(5);
        stats.references = references
            .into_iter()
            .map(|(f, (r, w, b))| (f, r, w, b))
            .collect();
        stats.references.sort_by_key(|x| {
            (
                std::cmp::Reverse(x.1 + x.2),
                std::cmp::Reverse(x.3),
                x.0.clone(),
            )
        });
        stats.references.truncate(5);
        stats.turn_tokens = stats.total.saturating_sub(p.start);
        fn rank(map: &HashMap<String, u64>) -> Vec<(String, u64)> {
            let mut v: Vec<_> = map.iter().map(|(k, v)| (k.clone(), *v)).collect();
            v.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0.clone()));
            v.truncate(30);
            v
        }
        stats.tools = rank(&p.tools);
        stats.files = rank(&p.files);
        stats.skills = rank(&p.skills);
        (stats, p.is_subagent)
    }

    fn parse_line(&mut self, line: &str) {
        let stats = &mut self.stats;
        let is_subagent = &mut self.is_subagent;
        let last_total_tokens = &mut self.last_total_tokens;
        let current_output_tokens = &mut self.current_output_tokens;
        let turn_start_output = &mut self.turn_start_output;
        let turn_start_ts_ms = &mut self.turn_start_ts_ms;
        let tools = &mut self.tools;
        let files = &mut self.files;
        let skills = &mut self.skills;
        let start = &mut self.start;
        let baseline = &mut self.baseline;
        let resets = &mut self.resets;
        let calls = &mut self.calls;
        let requests = &mut self.requests;
        let request_output = &mut self.request_output;
        let compact_ids = &mut self.compact_ids;
        let has_activity = &mut self.has_activity;
        let has_boundary = &mut self.has_boundary;
        let step = &mut self.step;
        {
            if line.trim().is_empty() {
                return;
            }
            let Ok(v) = serde_json::from_str::<Value>(line) else {
                return;
            };

        let ts = v.get("timestamp").and_then(Value::as_str);
        if let Some(t) = ts {
            stats.stamp = Some(t.to_string());
        }

        let top_type = v.get("type").and_then(Value::as_str).unwrap_or("");
        let payload = v.get("payload");
        let kind = payload.and_then(|p|p["type"].as_str()).unwrap_or("");
        if top_type == "compacted" || (top_type == "response_item" && kind == "compaction") {
            // A leading summary can be inherited from a different session.
            let id = payload.and_then(|p|p["compaction_response_id"].as_str().or_else(||p["id"].as_str()));
            if id.filter(|v| !v.is_empty()).is_some_and(|v| !compact_ids.insert(v.to_owned())) { return; }
            if *has_activity && !*has_boundary { stats.compactions += 1; }
            *has_boundary = true;
            stats.parts = [0; 8];
            if let Some(p) = payload {
                if let Some(items) = p["replacement_history"].as_array().filter(|a| !a.is_empty()) {
                    for item in items {
                        let itype = item["type"].as_str().unwrap_or("");
                        let role = item["role"].as_str().unwrap_or("");
                        let tok = payload_tokens(item);
                        if tok == 0 {
                            continue;
                        }
                        match itype {
                            "message" => {
                                if matches!(role, "system" | "developer") {
                                    stats.parts[0] += tok;
                                } else if role == "user" && has_rule_wrapper(item) {
                                    stats.parts[5] += tok;
                                } else {
                                    stats.parts[7] += tok;
                                }
                            }
                            "function_call"
                            | "function_call_output"
                            | "custom_tool_call"
                            | "custom_tool_call_output"
                            | "web_search_call" => {
                                stats.parts[6] += tok;
                            }
                            "additional_tools" => {
                                stats.parts[0] += tok;
                            }
                            _ => {
                                stats.parts[7] += tok;
                            }
                        }
                    }
                } else {
                    stats.parts[7] = payload_tokens(&p["message"]);
                }
            }
            return;
        }
        if (top_type == "event_msg" && matches!(kind,"task_started"|"user_message"|"agent_message"))
            || (top_type == "response_item" && matches!(kind,"message"|"function_call"|"custom_tool_call")) {
            *has_activity = true;
            *has_boundary = false;
        }
        if top_type == "token_usage_record" {
            if let Some(p) = payload {
                if let Some(id) = p["response_id"].as_str().filter(|x| !x.is_empty()) {
                    if !requests.insert(id.to_owned()) {
                        return;
                    }
                }
                let u = &p["usage"];
                if turn_start_output.is_some() {
                    *request_output = request_output.saturating_add(u["output_tokens"].as_u64().unwrap_or(0));
                }
                if let Some(total) = u["total_tokens"].as_u64().filter(|v| *v > 0) {
                    *step += 1;
                    let input = u["input_tokens"].as_u64().unwrap_or(0);
                    let output = u["output_tokens"].as_u64().unwrap_or(0);
                    stats.last_input = Some(input);
                    stats
                        .request_top
                        .push((*step, stats.turns, total, input, output));
                    stats.request_top.sort_by_key(|x| std::cmp::Reverse(x.2));
                    stats.request_top.truncate(5);
                }
            }
            return;
        }

        if top_type == "session_meta" {
            if let Some(p) = payload {
                if let Some(id) = p.get("id").and_then(Value::as_str) {
                    stats.thread_id = Some(id.to_string());
                }
                if p["source"].get("subagent").is_some_and(|v| !v.is_null()) || p.get("parent_thread_id")
                    .is_some_and(|pv| !pv.is_null() && pv.as_str().is_some_and(|s| !s.is_empty()))
                {
                    *is_subagent = true;
                }
            }
            return;
        }

        if let Some(p) = payload {
            if top_type == "turn_context" {
                if let Some(m) = p["model"].as_str() {
                    stats.model = Some(m.chars().take(70).collect());
                }
            }

            if top_type == "response_item" {
                let kind = p["type"].as_str().unwrap_or("");
                let group = match kind {
                    "message" => {
                        if matches!(p["role"].as_str(), Some("system" | "developer")) {
                            0
                        } else {
                            2
                        }
                    }
                    "function_call"
                    | "function_call_output"
                    | "custom_tool_call"
                    | "custom_tool_call_output"
                    | "web_search_call" => 1,
                    _ => return,
                };

                let tokens = payload_tokens(p) + text_tokens(p["name"].as_str().unwrap_or(""));
                stats.groups[group] += tokens;
                let key = p["call_id"].as_str().unwrap_or("").to_owned();
                if group != 1 {
                    let part = if group == 0 {
                        0
                    } else if p["role"].as_str() == Some("user") && has_rule_wrapper(p) {
                        5
                    } else {
                        7
                    };
                    stats.parts[part] += tokens;
                } else if kind.ends_with("_output") {
                    if let Some((g, part, _, cost, _)) = calls.get_mut(&key) {
                        stats.parts[*part] += tokens;
                        stats.activity[*g][1] += tokens;
                        *cost += tokens;
                    } else {
                        stats.parts[6] += tokens;
                    }
                }
                if matches!(
                    kind,
                    "function_call" | "custom_tool_call" | "web_search_call"
                ) {
                    let name = p["name"].as_str().unwrap_or(kind);
                    *tools
                        .entry(name.chars().take(96).collect::<String>())
                        .or_insert(0u64) += 1;
                    let a = p["arguments"]
                        .as_str()
                        .and_then(|s| serde_json::from_str::<Value>(s).ok())
                        .or_else(|| {
                            p["input"]
                                .as_str()
                                .filter(|s| s.trim_start().starts_with('{'))
                                .and_then(|s| serde_json::from_str::<Value>(s).ok())
                        })
                        .unwrap_or(Value::Null);
                    let raw_cmd = a["cmd"]
                        .as_str()
                        .or_else(|| a["command"].as_str())
                        .or_else(|| p["input"].as_str())
                        .unwrap_or("");
                    let cmd = raw_cmd.to_lowercase();
                    let has =
                        |xs: &[&str]| xs.iter().any(|x| name.contains(x) || cmd.starts_with(x));
                    let write = has(&[
                        "write",
                        "edit",
                        "patch",
                        "set-content",
                        "add-content",
                        "out-file",
                    ]);
                    let part = if name.contains("agent") {
                        2
                    } else if cmd.contains("skill.md") {
                        3
                    } else if name.contains("plugin") {
                        4
                    } else if name.starts_with("mcp__") {
                        1
                    } else {
                        6
                    };
                    let mut g = if matches!(part, 1 | 2 | 4) {
                        3
                    } else if write {
                        2
                    } else if has(&[
                        "read",
                        "search",
                        "get-content",
                        "cat ",
                        "rg ",
                        "select-string",
                        "view_image",
                    ]) {
                        0
                    } else {
                        1
                    };
                    stats.parts[part] += tokens;
                    stats.activity[g][0] += 1;
                    stats.activity[g][1] += tokens;
                    let mut refs = Vec::new();
                    let mut note = |raw: &str, writing: bool| {
                        let clean = raw
                            .trim_matches(|c: char| matches!(c, '"' | '\'' | ',' | ';' | ')' | '('))
                            .replace('\\', "/");
                        let mut parts = clean.rsplit('/');
                        let leaf = parts.next().unwrap_or("");
                        if leaf.len() > 100
                            || leaf.starts_with('-')
                            || leaf.contains(['?', '#', '='])
                            || !leaf.contains('.')
                            || leaf == ".."
                        {
                            return;
                        }
                        if leaf.eq_ignore_ascii_case("skill.md") {
                            if let Some(n) = parts.next() {
                                *skills
                                    .entry(n.chars().take(70).collect::<String>())
                                    .or_insert(0u64) += 1;
                            }
                        } else {
                            refs.push((leaf.to_owned(), writing));
                            *files.entry(leaf.to_owned()).or_insert(0u64) += 1;
                        }
                    };
                    for key in ["file_path", "path", "filename"] {
                        if let Some(x) = a[key].as_str() {
                            note(x, write);
                        }
                    }
                    if !raw_cmd.is_empty() {
                        let cmd = raw_cmd.replace([';', '|', '\u{60}'], "\n");
                        let cmd = cmd.replace("cmd:", "\n").replace("cmd :", "\n");
                        for l in cmd.lines().take(80) {
                            let l = l.trim_start().trim_start_matches(['"', '\'']);
                            let Some((op, args)) = l.split_once(char::is_whitespace) else { continue };
                            let op = op.to_ascii_lowercase();
                            if matches!(
                                op.as_str(),
                                "cat"
                                    | "get-content"
                                    | "set-content"
                                    | "add-content"
                                    | "type"
                                    | "select-string"
                                    | "out-file"
                                    | "head"
                                    | "tail"
                            ) && let Some(path) = shell_file_arg(args) {
                                note(path, matches!(op.as_str(), "set-content" | "add-content" | "out-file"));
                            }
                        }
                    }
                    if name == "apply_patch" {
                        for l in p["input"].as_str().unwrap_or("").lines() {
                            if l.starts_with("*** ") {
                                if let Some((_, f)) = l.split_once(" File: ") {
                                    note(f, true)
                                }
                            }
                        }
                    }
                    if matches!(name, "exec" | "exec_command" | "shell" | "shell_command")
                        && !refs.is_empty()
                    {
                        let group = if refs.iter().any(|x| x.1) { 2 } else { 0 };
                        stats.activity[g][0] -= 1;
                        stats.activity[g][1] -= tokens;
                        g = group;
                        stats.activity[g][0] += 1;
                        stats.activity[g][1] += tokens;
                    }
                    let key = if key.is_empty() {
                        format!("anonymous-{}", calls.len())
                    } else {
                        key
                    };
                    calls.insert(
                        key,
                        (g, part, name.chars().take(64).collect(), tokens, refs),
                    );
                }
            }
        }
        if top_type != "event_msg" {
            return;
        }
        let Some(p) = payload else {
            return;
        };
        let ptype = p.get("type").and_then(Value::as_str).unwrap_or("");

        match ptype {
            "request_user_input"
            | "exec_approval_request"
            | "apply_patch_approval_request"
            | "request_permissions" => {
                stats.state = "wait";
            }
            "exec_command_begin" | "request_user_input_response" | "approval_resolved" => {
                if stats.state == "wait" {
                    stats.state = "busy";
                }
            }
            "task_started" => {
                stats.state = "busy";
                stats.turns += 1;
                *start = stats.total;
                *baseline = [stats.five, stats.week];
                *resets = [stats.five_reset, stats.week_reset];
                // Do not attribute an idle gap to this turn. If the prior sample
                // is stale, establish a baseline from this turn's first reading.
                if let Some(begin) = ts.and_then(parse_iso_ms).and_then(|v| u64::try_from(v).ok()) {
                    for (i, at) in [stats.five_at, stats.week_at].into_iter().enumerate() {
                        if at > begin || begin.saturating_sub(at) > 60_000 {
                            baseline[i] = None;
                            resets[i] = None;
                        }
                    }
                }
                stats.delta = [None, None];
                stats.previous_speed = stats.speed.take();
                *request_output = 0;
                stats.ttft = None;
                stats.completed_at = None;
                *turn_start_output = Some(*current_output_tokens);
                *turn_start_ts_ms = ts.and_then(parse_iso_ms);
                stats.turn_begin_ms = turn_start_ts_ms.and_then(|v| v.try_into().ok());
            }
            "token_count" => {
                if let Some(info) = p.get("info") {
                    if let Some(total_u) = info.get("total_token_usage") {
                        let total = total_u
                            .get("total_tokens")
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        let input = total_u
                            .get("input_tokens")
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        let cached = total_u
                            .get("cached_input_tokens")
                            .and_then(Value::as_u64)
                            .unwrap_or(0);
                        let output = total_u
                            .get("output_tokens")
                            .and_then(Value::as_u64)
                            .unwrap_or(0);

                        if total > *last_total_tokens {
                            stats.steps += 1;
                            stats
                                .heavy
                                .push((stats.steps, stats.turns, total - *last_total_tokens));
                            stats.heavy.sort_by_key(|x| std::cmp::Reverse(x.2));
                            stats.heavy.truncate(5);
                            *last_total_tokens = total;
                        }
                        if total > 0 {
                            stats.total = total;
                            stats.input = input;
                            stats.cached = cached;
                            stats.output = output;
                            stats.reasoning =
                                total_u["reasoning_output_tokens"].as_u64().unwrap_or(0);
                            *current_output_tokens = output;
                        }
                    }

                    if let Some(last_u) = info.get("last_token_usage") {
                        stats.last_input = last_u["input_tokens"].as_u64().or(stats.last_input);
                        stats.latest_cache = last_u["input_tokens"]
                            .as_u64()
                            .filter(|n| *n > 0)
                            .zip(last_u["cached_input_tokens"].as_u64())
                            .map(|(n, c)| 100.0 * c as f64 / n as f64);
                        let used = last_u
                            .get("total_tokens")
                            .and_then(Value::as_u64)
                            .unwrap_or_else(|| {
                                last_u
                                    .get("input_tokens")
                                    .and_then(Value::as_u64)
                                    .unwrap_or(0)
                                    + last_u
                                        .get("output_tokens")
                                        .and_then(Value::as_u64)
                                        .unwrap_or(0)
                            });
                        if used > 0 {
                            stats.used = used;
                        }
                    }

                    if let Some(cap) = info.get("model_context_window").and_then(Value::as_u64) {
                        if cap > 0 {
                            stats.capacity = cap;
                        }
                    }
                }

                let rl = &p["rate_limits"];
                if rl["limit_id"].as_str().is_some_and(|id| id != "codex") {
                    return;
                }
                let event_at = match ts {
                    None => 0,
                    Some(t) => {
                        let Some(ms) = parse_iso_ms(t).and_then(|x| u64::try_from(x).ok()) else { return };
                        ms
                    }
                };
                let before = (stats.five, stats.week, stats.five_reset, stats.week_reset);
                let mut observed = [false; 2];
                for k in ["primary", "secondary"] {
                    let q = &rl[k];
                    let Some(n) = q["used_percent"].as_f64() else {
                        continue;
                    };
                    if !(0.0..=100.0).contains(&n) { continue; }
                    let left = Some(100. - n);
                    let reset = q["resets_at"].as_u64();
                    if reset.is_none_or(|r| r <= event_at / 1000) { continue; }
                    match q["window_minutes"].as_u64() {
                        Some(300) if event_at >= stats.five_at => {
                            observed[0] = true;
                            stats.five = left;
                            stats.five_reset = reset;
                            stats.five_at = event_at;
                        }
                        Some(10080) if event_at >= stats.week_at => {
                            observed[1] = true;
                            stats.week = left;
                            stats.week_reset = reset;
                            stats.week_at = event_at;
                        }
                        _ => continue,
                    }
                }
                if before != (stats.five, stats.week, stats.five_reset, stats.week_reset) {
                    stats.history.push((
                        ts.unwrap_or("").into(),
                        stats.five,
                        stats.week,
                        stats.turns,
                    ));
                    if stats.history.len() > 200 {
                        stats.history.remove(0);
                    }
                }
                for (i, (left, reset)) in [
                    (stats.five, stats.five_reset),
                    (stats.week, stats.week_reset),
                ]
                .into_iter()
                .enumerate()
                {
                    if !observed[i] || turn_start_output.is_none() {
                        continue;
                    }
                    // Reset estimates jitter. Compare to the original, unexpired anchor.
                    let same_window = |old: Option<u64>| old.zip(reset).is_some_and(|(a,b)|
                        a > event_at / 1000 && a.abs_diff(b) <= 30);
                    if baseline[i].is_none() {
                        // A short turn may have only one sample after an idle gap.
                        // An unchanged reading in the same window shows no visible
                        // movement. Never attribute a change across the gap to it.
                        let prior = if i == 0 { (before.0, before.2) } else { (before.1, before.3) };
                        if same_window(prior.1) && prior.0 == left {
                            stats.delta[i] = Some(0.);
                        }
                        baseline[i] = left;
                        resets[i] = reset;
                        continue;
                    }
                    stats.delta[i] = if same_window(resets[i]) {
                        baseline[i].zip(left).and_then(|(a, b)| (a >= b).then_some(a - b))
                    } else {
                        None
                    };
                }
            }
            "turn_aborted" => {
                stats.state = "aborted";
                *turn_start_output = None;
                *turn_start_ts_ms = None;
            }
            "task_complete" => {
                stats.state = "complete";
                stats.completed_at = ts.map(str::to_owned);
                if let Some(start_out) = turn_start_output.take() {
                    let delta_out = current_output_tokens.saturating_sub(start_out).max(*request_output);
                    stats.ttft = p["time_to_first_token_ms"].as_u64();
                    let dur_ms = p.get("duration_ms").and_then(Value::as_u64).filter(|ms| *ms > 0).or_else(|| {
                        let end = ts.and_then(parse_iso_ms)?;
                        let start = *turn_start_ts_ms.as_ref()?;
                        let diff = end - start;
                        (diff > 0).then_some(diff as u64)
                    });
                    if let Some(ms) = dur_ms {
                        if ms > 0 && delta_out > 0 {
                            let spd = (delta_out as f64) / (ms as f64 / 1000.0);
                            stats.speed = Some((spd * 10.0).round() / 10.0);
                        }
                    }
                }
                *turn_start_ts_ms = None;
            }
            _ => {}
        }
        }
    }
}

#[cfg(test)]
pub fn parse_rollout_file(path: &Path) -> Option<(SessionStats, bool)> {
    let meta = fs::metadata(path).ok()?;
    let mtime = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    let mut parser = RolloutParser::default();
    parser.update(path, meta.len(), mtime)?;
    Some(parser.snapshot())
}

pub(crate) fn parse_iso_ms(s: &str) -> Option<i64> {
    let s = s.trim();
    let bytes = s.as_bytes();
    if bytes.len() < 19 || bytes[4] != b'-' || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't' | b' ') || bytes[13] != b':' || bytes[16] != b':'
    {
        return None;
    }
    let digits = |v: &str| -> Option<i64> {
        v.bytes().all(|b| b.is_ascii_digit()).then(|| v.parse().ok()).flatten()
    };
    let y = digits(s.get(..4)?)?;
    let mo = digits(s.get(5..7)?)?;
    let d = digits(s.get(8..10)?)?;
    let h = digits(s.get(11..13)?)?;
    let mi = digits(s.get(14..16)?)?;
    let sec = digits(s.get(17..19)?)?;
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let month_days = [0,31,28 + i64::from(leap),31,30,31,30,31,31,30,31,30,31];
    if d == 0 || d > *month_days.get(mo as usize)? || h > 23 || mi > 59 || sec > 59 {
        return None;
    }
    let mut rest = &s[19..];
    let mut ms = 0;
    if let Some(frac) = rest.strip_prefix('.') {
        let n = frac.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 { return None; }
        let k = n.min(3);
        ms = digits(&frac[..k])? * 10_i64.pow(3 - k as u32);
        rest = &frac[n..];
    }
    let offset = match rest.as_bytes() {
        b"" | b"Z" | b"z" => 0,
        [sign @ (b'+' | b'-'), _, _, b':', _, _] => {
            let hours = digits(rest.get(1..3)?)?;
            let mins = digits(rest.get(4..)?)?;
            if hours > 23 || mins > 59 { return None; }
            (hours * 60 + mins) * if *sign == b'+' { 1 } else { -1 }
        }
        _ => return None,
    };
    let days = days_from_civil(y, mo, d);
    Some((((days * 24 + h) * 60 + mi - offset) * 60 + sec) * 1000 + ms)
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_local_session_if_present() {
        // A fresh profile or a just-started turn has no token_count yet.
        if let Some(s) = read_stats(None) {
            assert!(s.fallback);
            if s.total > 0 {
                assert!(s.steps > 0, "usage should register at least one step");
            }
            if s.input > 0 {
                let pct = 100.0 * (s.cached as f64) / (s.input as f64);
                assert!((0.0..=100.0).contains(&pct));
            }
        }
    }
}
#[cfg(test)]
mod inspector_tests {
    use super::*;
    #[test]
    fn limits_steps_and_tools() {
        let f = std::env::temp_dir().join(format!("observer-check-{}.jsonl", std::process::id()));
        fs::write(&f,r#"{"type":"event_msg","payload":{"type":"token_count","rate_limits":{"secondary":{"window_minutes":300,"used_percent":10,"resets_at":90}}}}
{"type":"event_msg","payload":{"type":"task_started"}}
{"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"total_tokens":50,"output_tokens":8}},"rate_limits":{"secondary":{"window_minutes":300,"used_percent":12,"resets_at":90}}}}
{"type":"response_item","payload":{"type":"function_call","name":"read_file","arguments":"{\"path\":\"a/test.js\"}"}}
{"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"total_tokens":50,"output_tokens":8}},"rate_limits":{"secondary":{"window_minutes":300,"used_percent":12,"resets_at":90}}}}
{"type":"compacted"}
{"type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"window_minutes":10080,"used_percent":10,"resets_at":800}}}}
{"bad"
"#).unwrap();
        let (s, _) = parse_rollout_file(&f).unwrap();
        fs::remove_file(f).unwrap();
        assert_eq!(s.five, Some(88.));
        assert_eq!(s.week, Some(90.));
        assert_eq!(s.history.len(), 3);
        assert_eq!(s.heavy, vec![(1, 1, 50)]);
        assert_eq!(s.delta[0], Some(2.));
        assert_eq!(s.files[0].0, "test.js");
        assert_eq!(s.compactions, 1);
    }
}

#[test]
fn verify_token_measurements() {
    assert_eq!(text_tokens("hello world"), 2);
    assert_eq!(
        payload_tokens(
            &serde_json::json!({"type":"message","content":[{"text":"hello world","id":"ignore"}]})
        ),
        2
    );
    let f = std::env::temp_dir().join(format!("obs-token-{}.jsonl", std::process::id()));
    fs::write(&f,r#"{"type":"token_usage_record","payload":{"response_id":"abc","usage":{"input_tokens":120,"output_tokens":15,"total_tokens":135}}}
{"type":"token_usage_record","payload":{"response_id":"abc","usage":{"input_tokens":120,"output_tokens":15,"total_tokens":135}}}
{"type":"response_item","payload":{"type":"function_call","name":"read","arguments":"hello world","call_id":"test"}}
{"type":"response_item","payload":{"type":"function_call_output","output":"hello world","call_id":"test"}}"#).unwrap();
    let (s, _) = parse_rollout_file(&f).unwrap();
    fs::remove_file(f).unwrap();
    assert_eq!(s.request_top, vec![(1, 0, 135, 120, 15)]);
    assert_eq!(s.activity[0][1], 5);
    assert_eq!(s.parts[6], 5);
}

#[test]
fn pet_state_transitions() {
    let f = std::env::temp_dir().join(format!("observer-state-{}.jsonl", std::process::id()));
    let mut log = String::new();
    for (event, expected) in [
        ("task_started", "busy"),
        ("exec_approval_request", "wait"),
        ("exec_command_begin", "busy"),
        ("task_complete", "complete"),
        ("task_started", "busy"),
        ("turn_aborted", "aborted"),
    ] {
        let v = serde_json::json!({"type":"event_msg","timestamp":"2026-01-01T00:00:01Z","payload":{"type":event}});
        log.push_str(&v.to_string());
        log.push('\n');
        fs::write(&f, &log).unwrap();
        assert_eq!(parse_rollout_file(&f).unwrap().0.state, expected);
    }
    fs::remove_file(f).unwrap();
    let a: Value = serde_json::from_str(
        read_stats(Some("observer-white-dragon-v1"))
            .unwrap()
            .pet_assets
            .unwrap(),
    )
    .unwrap();
    for k in ["idle", "eat", "xd", "grin", "wait", "blink", "review_alert"] {
        assert!(a[k].as_str().unwrap().starts_with("data:"))
    }
}

use std::io::{Seek, SeekFrom};
#[derive(Clone, Copy, Default, Debug)]
struct Reading {
    at: u64,
    reset: u64,
    left: f64,
}
#[derive(Default)]
struct QuotaLog {
    offset: u64,
    sample: u64,
    revision: Option<(u64, SystemTime)>,
    values: [Reading; 2],
}
impl QuotaLog {
    fn update(&mut self, path: &Path, len: u64, time: SystemTime, now: u64) -> std::io::Result<()> {
        if self.revision == Some((len, time)) {
            return Ok(());
        }
        let mut file = File::open(path)?;
        if let Some((old, _)) = self.revision
            && (len <= old || revision_sample(&mut file, old)? != self.sample)
        {
            *self = Self::default();
        }
        self.sample = revision_sample(&mut file, len)?;
        file.seek(SeekFrom::Start(self.offset))?;
        // Never advance past the metadata snapshot if Codex appends during a scan.
        let file = std::io::Read::take(file, len.saturating_sub(self.offset));
        let mut reader = BufReader::new(file);
        let mut line = Vec::new();
        let mut bytes = self.offset;
        loop {
            line.clear();
            let n = reader.read_until(b'\n', &mut line)?;
            if n == 0 {
                break;
            }
            bytes += n as u64;
            if line.last() == Some(&b'\n') {
                self.offset += n as u64
            }
            if !std::str::from_utf8(&line).is_ok_and(|s| s.contains("token_count")) {
                continue;
            }
            let Ok(v) = serde_json::from_slice::<Value>(&line) else {
                continue;
            };
            let p = &v["payload"];
            if v["type"] != "event_msg" || p["type"] != "token_count" {
                continue;
            }
            let r = &p["rate_limits"];
            if r["limit_id"].as_str().is_some_and(|id| id != "codex") {
                continue;
            }
            let Some(at) = v["timestamp"]
                .as_str()
                .and_then(parse_iso_ms)
                .and_then(|x| u64::try_from(x).ok())
            else {
                continue;
            };
            if at / 1000 > now + 60 {
                continue;
            }
            for key in ["primary", "secondary"] {
                let q = &r[key];
                let i = match q["window_minutes"].as_u64() {
                    Some(300) => 0,
                    Some(10080) => 1,
                    _ => continue,
                };
                let (Some(reset), Some(used)) =
                    (q["resets_at"].as_u64(), q["used_percent"].as_f64())
                else {
                    continue;
                };
                if reset > now && (0.0..=100.0).contains(&used) && at >= self.values[i].at {
                    self.values[i] = Reading {
                        at,
                        reset,
                        left: 100. - used,
                    };
                }
            }
        }
        if bytes != len {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        self.revision = Some((len, time));
        Ok(())
    }
}
#[cfg(test)]
fn global_quota(root: &Path, now: u64) -> [Reading; 2] {
    let mut files = Vec::new();
    collect_rollout_files(root, &mut files);
    global_quota_from(&files, now)
}

fn global_quota_from(files: &[(PathBuf, SystemTime, u64)], now: u64) -> [Reading; 2] {
    static LOGS: LazyLock<Mutex<HashMap<PathBuf, QuotaLog>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));
    let mut logs = LOGS.lock().unwrap_or_else(|e| e.into_inner());
    let mut best = [Reading::default(); 2];
    for (path, time, len) in files {
        if time
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            + 8 * 86400
            < now
        {
            logs.remove(path);
            continue;
        }
        let log = logs.entry(path.clone()).or_default();
        if log.update(path, *len, *time, now).is_err() {
            logs.remove(path);
            continue;
        }
        for (dst, val) in best.iter_mut().zip(log.values) {
            if val.reset > now && val.at > dst.at {
                *dst = val
            }
        }
    }
    best
}
#[test]
fn global_windows() {
    use std::io::Write;
    let root = std::env::temp_dir().join(format!("quota-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let put = |name: &str, t: u64, w: u64, n: u64, reset: u64| {
        let mut f = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(root.join(format!("rollout-{name}.jsonl")))
            .unwrap();
        writeln!(f,"{}",serde_json::json!({"timestamp":format!("1970-01-01T00:00:{t:02}Z"),"type":"event_msg","payload":{"type":"token_count","rate_limits":{"limit_id":"codex","primary":{"window_minutes":w,"used_percent":n,"resets_at":reset}}}})).unwrap();
    };
    put("a", 10, 300, 22, 100);
    put("b", 15, 10080, 15, 200);
    put("b", 8, 300, 45, 90);
    assert_eq!(global_quota(&root, 20).map(|q| q.left), [78., 85.]);
    put("b", 21, 300, 31, 100);
    assert_eq!(global_quota(&root, 22).map(|q| q.left), [69., 85.]);
    assert_eq!(global_quota(&root, 100).map(|q| q.reset), [0, 200]);
    for n in ["a", "b"] {
        fs::remove_file(root.join(format!("rollout-{n}.jsonl"))).unwrap()
    }
    fs::remove_dir(root).unwrap()
}
#[test]
fn check_local_quota() {
    if let Some(root) = codex_sessions_dir() {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        eprintln!("local windows {:?}", global_quota(&root, now));
    }
}

#[test]
fn verify_live_pet_thread() {
    if let Ok(id) = std::env::var("OBSERVER_TEST_THREAD") {
        let s=read_stats(Some(&id)).unwrap();
        assert_eq!(s.thread_id.as_ref(),Some(&id));
        eprintln!("pet state={} stamp={:?} completion={:?}",s.state,s.stamp,s.completed_at);
        assert!(s.state=="busy" || s.state=="complete");
    }
}


#[test]
fn qa_new_turn_and_limit_isolation() {
    let path=std::env::temp_dir().join(format!("observer-turn-{}.jsonl",std::process::id()));
    fs::write(&path,r#"{"type":"session_meta","payload":{"source":{"subagent":{"thread_spawn":{}}}}}
{"type":"event_msg","payload":{"type":"task_started"}}
{"type":"event_msg","timestamp":"2026-01-01T01:02:03Z","payload":{"type":"task_complete","time_to_first_token_ms":550}}
{"type":"event_msg","payload":{"type":"token_count","rate_limits":{"limit_id":"codex","primary":{"window_minutes":300,"used_percent":12,"resets_at":100}}}}
{"type":"event_msg","payload":{"type":"task_started"}}
{"type":"event_msg","payload":{"type":"token_count","rate_limits":{"limit_id":"other","primary":{"window_minutes":300,"used_percent":98,"resets_at":100}}}}
{"type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"window_minutes":300,"used_percent":-1,"resets_at":100}}}}
"#).unwrap();
    let (s,sub)=parse_rollout_file(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert!(sub);
    assert_eq!((s.state,s.ttft,s.completed_at,s.five),("busy",None,None,Some(88.)));
}
#[test]
fn qa_partial_quota_record() {
    let path=std::env::temp_dir().join(format!("observer-part-{}.jsonl",std::process::id()));
    let data=r#"{"type":"event_msg","timestamp":"1970-01-01T00:00:10Z","payload":{"type":"token_count","rate_limits":{"secondary":{"window_minutes":10080,"used_percent":25,"resets_at":999}}}}"#;
    fs::write(&path,data).unwrap();
    let mut log=QuotaLog::default();
    log.update(&path,40,SystemTime::now(),20).unwrap();
    assert_eq!(log.values[1].reset,0);
    log.update(&path,data.len() as u64,SystemTime::now(),20).unwrap();
    fs::remove_file(path).unwrap();
    assert_eq!(log.values[1].left,75.);
}

#[test]
fn qa_compaction_and_rate() {
    let path=std::env::temp_dir().join(format!("observer-speed-{}.jsonl",std::process::id()));
    let data=r#"{"type":"response_item","payload":{"type":"compaction","id":"inherited"}}
{"timestamp":"2026-01-01T00:00:00Z","type":"event_msg","payload":{"type":"task_started"}}
{"type":"response_item","payload":{"type":"compaction","id":"A"}}
{"type":"compacted","payload":{"message":"summary"}}
{"type":"token_usage_record","payload":{"response_id":"one","usage":{"output_tokens":90}}}
{"type":"token_usage_record","payload":{"response_id":"one","usage":{"output_tokens":90}}}
{"timestamp":"2026-01-01T00:00:03Z","type":"event_msg","payload":{"type":"task_complete","duration_ms":0}}
"#;
    fs::write(&path,data).unwrap();
    let s=parse_rollout_file(&path).unwrap().0;
    assert_eq!((s.compactions,s.speed),(1,Some(30.)));
    fs::write(&path,format!("{}{}",data,r#"{"timestamp":"2026-01-01T00:01:00Z","type":"event_msg","payload":{"type":"task_started"}}
{"type":"compacted","payload":{"message":"new"}}
"#)).unwrap();
    let s=parse_rollout_file(&path).unwrap().0;
    fs::remove_file(path).unwrap();
    assert_eq!((s.compactions,s.previous_speed,s.speed),(2,Some(30.),None));
}

#[test]
fn qa_replacement_history_and_rule_classification() {
    let path = std::env::temp_dir().join(format!("observer-rh-{}.jsonl", std::process::id()));
    let data = r#"{"type":"event_msg","payload":{"type":"task_started"}}
{"type":"compacted","payload":{"message":"","replacement_history":[{"type":"message","role":"developer","content":[{"type":"input_text","text":"system prompt text"}]},{"type":"message","role":"user","content":[{"type":"input_text","text":"<environment_context>\n  <cwd>C:/repo</cwd>\n</environment_context>"}]},{"type":"message","role":"user","content":[{"type":"input_text","text":"hello world"}]}]}}
{"type":"response_item","payload":{"type":"message","role":"assistant","content":[{"type":"output_text","text":"Let us inspect <INSTRUCTIONS> in code."}]}}
{"type":"response_item","payload":{"type":"custom_tool_call","name":"exec_command","input":"{\"cmd\":\"cat src/main.rs\"}"}}
"#;
    fs::write(&path, data).unwrap();
    let s = parse_rollout_file(&path).unwrap().0;
    fs::remove_file(path).unwrap();
    assert!(s.parts[0] > 0, "developer instructions should stay in parts[0]");
    assert!(s.parts[5] > 0, "user <environment_context> should map to parts[5]");
    assert!(s.parts[7] > 2, "assistant mentioning <INSTRUCTIONS> should stay in parts[7]");
    assert_eq!(s.files[0].0, "main.rs");
    assert_eq!(s.activity[0][0], 1, "exec_command reading main.rs should classify as read");
}

#[test]
fn qa_incremental_matches_full_parse() {
    use std::io::Write;
    let path = std::env::temp_dir().join(format!("observer-inc-{}.jsonl", std::process::id()));
    let lines = [
        r#"{"timestamp":"2026-01-01T00:00:00Z","type":"session_meta","payload":{"id":"inc-test"}}"#,
        r#"{"timestamp":"2026-01-01T00:00:01Z","type":"event_msg","payload":{"type":"task_started"}}"#,
        r#"{"timestamp":"2026-01-01T00:00:02Z","type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"hello world"}]}}"#,
        r#"{"timestamp":"2026-01-01T00:00:03Z","type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"input_tokens":100,"cached_input_tokens":50,"output_tokens":30,"total_tokens":130},"last_token_usage":{"total_tokens":130},"model_context_window":1000}}}"#,
        r#"{"timestamp":"2026-01-01T00:00:04Z","type":"event_msg","payload":{"type":"task_complete","duration_ms":2000}}"#,
    ];
    let mut parser = RolloutParser::default();
    let mut written = String::new();
    for (idx, l) in lines.iter().enumerate() {
        written.push_str(l);
        if idx < lines.len() - 1 {
            written.push('\n');
        }
        fs::write(&path, &written).unwrap();
        let meta = fs::metadata(&path).unwrap();
        parser.update(&path, meta.len(), meta.modified().unwrap()).unwrap();
    }
    // Also test a mid-line flush followed by completion
    let mut f = fs::OpenOptions::new().append(true).open(&path).unwrap();
    write!(f, "\n{{\"timestamp\":\"2026-01-01T00:00:05Z\",\"type\":\"event_msg\"").unwrap();
    drop(f);
    let meta = fs::metadata(&path).unwrap();
    parser.update(&path, meta.len(), meta.modified().unwrap()).unwrap();
    let mut f = fs::OpenOptions::new().append(true).open(&path).unwrap();
    writeln!(f, ",\"payload\":{{\"type\":\"task_started\"}}}}").unwrap();
    drop(f);
    let meta = fs::metadata(&path).unwrap();
    parser.update(&path, meta.len(), meta.modified().unwrap()).unwrap();

    let inc = parser.snapshot().0;
    let (full, full_sub) = parse_rollout_file(&path).unwrap();
    fs::remove_file(&path).unwrap();

    assert_eq!(parser.is_subagent, full_sub);
    assert_eq!(serde_json::to_value(&inc).unwrap(), serde_json::to_value(&full).unwrap());
}

#[test]
fn qa_global_quota_not_blocked_by_active_message_stamp() {
    let dir = std::env::temp_dir().join(format!("observer-qmerge-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let f1 = dir.join("rollout-2026-01-01T00-00-00-aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa.jsonl");
    let f2 = dir.join("rollout-2026-01-01T00-00-00-bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb.jsonl");
    fs::write(
        &f1,
        r#"{"timestamp":"1970-01-01T00:00:10Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"limit_id":"codex","primary":{"window_minutes":300,"used_percent":10,"resets_at":500}}}}
{"timestamp":"1970-01-01T00:00:50Z","type":"event_msg","payload":{"type":"task_started"}}
"#,
    )
    .unwrap();
    fs::write(
        &f2,
        r#"{"timestamp":"1970-01-01T00:00:20Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"limit_id":"codex","primary":{"window_minutes":300,"used_percent":35,"resets_at":500}}}}
"#,
    )
    .unwrap();

    let (mut active, _) = parse_rollout_file(&f1).unwrap();
    let files = vec![
        (f1.clone(), SystemTime::now(), fs::metadata(&f1).unwrap().len()),
        (f2.clone(), SystemTime::now(), fs::metadata(&f2).unwrap().len()),
    ];
    let now = 30u64;
    let [five, _] = global_quota_from(&files, now);
    if five.reset > now && (active.five.is_none() || five.at >= active.five_at) {
        active.five = Some(five.left);
        active.five_at = five.at;
    }
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(active.five, Some(65.0));
}

#[test]
fn qa_timestamp_offsets_and_invalid_dates() {
    assert_eq!(parse_iso_ms("1970-01-01T08:00:00.25+08:00"), Some(250));
    assert_eq!(parse_iso_ms("1969-12-31T19:00:00-05:00"), Some(0));
    for bad in ["2026-02-29T00:00:00Z", "2026-01-01T24:00:00Z", "2026-01-01T00:00:00+01:99"] {
        assert_eq!(parse_iso_ms(bad), None);
    }
}

#[test]
fn qa_rewritten_rollout_and_quota() {
    let path = std::env::temp_dir().join(format!("observer-rewrite-{}.jsonl", std::process::id()));
    let event = r#"{"timestamp":"1970-01-01T00:00:10Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"window_minutes":300,"used_percent":10,"resets_at":500}}}}"#;
    let mut parser = RolloutParser::default();
    let mut log = QuotaLog::default();
    for data in [
        format!("{event}\n"),
        format!("{}\n", " ".repeat(event.len() + 3)),
    ] {
        fs::write(&path, &data).unwrap();
        let len = data.len() as u64;
        let now = SystemTime::now();
        parser.update(&path, len, now).unwrap();
        log.update(&path, len, now, 20).unwrap();
    }
    fs::remove_file(path).unwrap();
    assert_eq!(parser.snapshot().0.five, None);
    assert_eq!(log.values[0].reset, 0);
}

#[test]
fn qa_stale_quota_and_reordered_fields() {
    let path = std::env::temp_dir().join(format!("observer-order-{}.jsonl", std::process::id()));
    let event = r#"{"type":"event_msg","timestamp":"1970-01-01T00:00:20Z","payload":{"type":"token_count","rate_limits":{"primary":{"window_minutes":300,"used_percent":40,"resets_at":500}}}}"#;
    let old = event.replace("20Z", "10Z").replace(":40,", ":10,");
    let data = format!("{}{event}\n{old}\n", " ".repeat(201));
    fs::write(&path, &data).unwrap();
    let mut log = QuotaLog::default();
    log.update(&path, data.len() as u64, SystemTime::now(), 25).unwrap();
    let s = parse_rollout_file(&path).unwrap().0;
    fs::remove_file(path).unwrap();
    assert_eq!((s.five, log.values[0].left), (Some(60.), 60.));
}

#[test]
fn qa_unterminated_subagent_metadata() {
    let path = std::env::temp_dir().join(format!("observer-tail-{}.jsonl", std::process::id()));
    fs::write(&path, r#"{"type":"session_meta","payload":{"source":{"subagent":{}}}}"#).unwrap();
    let (_, sub) = parse_rollout_file(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert!(sub);
}

#[test]
fn qa_quoted_windows_file_arguments() {
    let mut parser = RolloutParser::default();
    let cmd = r#"Get-Content -Encoding UTF8 -LiteralPath "C:\new folder\my file.rs"; Set-Content 'C:\new folder\out file.md' hello"#;
    parser.parse_line(&serde_json::json!({
        "type":"response_item",
        "payload":{"name":"exec_command","type":"function_call",
            "arguments":serde_json::json!({"cmd":cmd}).to_string()}
    }).to_string());
    let stats = parser.snapshot().0;
    assert!(stats.references.iter().any(|(f,r,w,_)| f=="my file.rs" && (*r,*w)==(1,0)));
    assert!(stats.references.iter().any(|(f,r,w,_)| f=="out file.md" && (*r,*w)==(0,1)));
}

#[test]
fn short_turn_after_idle_reports_only_unchanged_same_window() {
    for (prior, reset, expected) in [
        (Some(74.), Some(500), Some(0.)),
        (Some(74.), Some(494), Some(0.)),
        (Some(74.), Some(531), None),
        (Some(76.), Some(500), None),
        (Some(74.), Some(150), None),
        (None, None, None),
    ] {
        let mut p = RolloutParser::default();
        p.stats.five = prior;
        p.stats.five_at = 37_000;
        p.stats.five_reset = reset;
        p.parse_line(r#"{"timestamp":"1970-01-01T00:02:00Z","type":"event_msg","payload":{"type":"task_started"}}"#);
        p.parse_line(r#"{"timestamp":"1970-01-01T00:02:03Z","type":"event_msg","payload":{"type":"token_count","rate_limits":{"primary":{"window_minutes":300,"used_percent":26,"resets_at":500}}}}"#);
        p.parse_line(r#"{"timestamp":"1970-01-01T00:02:03Z","type":"event_msg","payload":{"type":"task_complete"}}"#);
        assert_eq!(p.stats.delta, [expected, None]);
    }
}

#[test]
fn turn_delta_excludes_idle_gap_and_missing_windows() {
    let mut p = RolloutParser::default();
    let sample = |sec, used, reset| serde_json::json!({
        "timestamp":format!("1970-01-01T00:02:{sec:02}Z"),
        "type":"event_msg","payload":{"type":"token_count","rate_limits":{
            "primary":{"window_minutes":300,"used_percent":used,"resets_at":reset}
        }}
    }).to_string();
    p.stats.five = Some(95.);
    p.stats.five_at = 1000;
    p.stats.five_reset = Some(500);
    p.parse_line(r#"{"timestamp":"1970-01-01T00:02:00Z","type":"event_msg","payload":{"type":"task_started"}}"#);
    p.parse_line(&sample(1, 25, 500));
    assert_eq!(p.stats.delta, [None, None]);
    p.parse_line(&sample(2, 28, 500));
    assert_eq!(p.stats.delta, [Some(3.), None]);
    p.parse_line(&sample(3, 30, 506));
    assert_eq!(p.stats.delta, [Some(5.), None]);
    p.parse_line(&sample(4, 31, 496));
    assert_eq!(p.stats.delta, [Some(6.), None]);
    p.parse_line(&sample(5, 32, 531));
    assert_eq!(p.stats.delta, [None, None]);
    p.parse_line(&sample(6, 1, 900));
    assert_eq!(p.stats.delta, [None, None]);
}
