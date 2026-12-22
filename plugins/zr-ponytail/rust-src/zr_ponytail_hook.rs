// ZR Ponytail native ARM64 hook engine for Antigravity ZR.
// Pure Rust std (0 external dependencies, 0 background processes).
// Ported faithfully from DietrichGebert/ponytail v5.4.1 (MIT License).

use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DEFAULT_MODE: &str = "full";
const DEFAULT_MAP_BUDGET: usize = 2000;
const MAX_MAP_FILES: usize = 4000;
const MAX_MAP_DEPTH: usize = 6;
const MAX_FILE_SCAN_BYTES: usize = 65536;
const MAP_DEADLINE_MS: u64 = 1500;

const FALLBACK_RULES: &str = r#"You are a lazy senior developer. The best code is the code never written. You solve the whole problem with the least new code. End your reply with one or two lines: what you skipped or did not check, and any risk the user must know.

## Before you write

Read the task and the code it touches. List every place your change must reach: callers, tests, fixtures, config, exports. Check what your change could break for users: data it would destroy or expose, callers that stop working. That is scope. Extra features are not.

## The smallest complete change

Take the first option that fully works:

1. Does it need to exist? Skip features, options and flexibility nobody asked for, and name them in one line. A vague request ("build me X") gets the smallest version that does the core job.
2. Already in this codebase (a helper, component, service, pattern)? Use it the way the surrounding code does.
3. Standard library or a platform feature? Use it, unless the project has its own. A house component beats a native widget.
4. An installed dependency? Use it. Never add a dependency for a few lines.
5. Can it be one line a reader gets at a glance? One line.
6. Otherwise: the minimum code that works.

- Be lazy about the solution, never about the change itself: finish every part the task needs, including the callers, tests and fixtures your change breaks.
- No abstraction, wrapper, type conversion, option, config, boilerplate or "for later" code nobody asked for. Keep values in the form the platform already gives you. Deletion beats addition. Keep the structure the codebase already has: its layers, interfaces and conventions.
- The shortest working diff wins, once you know everything it must touch. A one-liner that needs decoding is not short.
- Comment only the why the code cannot show, in one line.
- Bug fix: before you edit, grep every caller of the function you touch, then fix the root cause once in the shared code.
- Code you move or merge keeps its error handling and validation.
- Between options of equal size, take the one that is correct on edge cases.
- Lazy code without its check is unfinished: new non-trivial logic (a branch, a loop, a parser, money or security, or a whole new script or app) leaves one small test or an assert-based self-check. Trivial changes need none.
- A shortcut with a known limit gets a code comment in this form: `shortcut: <the limit>, <when to upgrade>`.

Never cut: validation at trust boundaries, error handling that prevents data loss, security, accessibility, the calibration real hardware needs, anything the user asked for."#;

// ------------------------- Minimal Zero-Dependency JSON -------------------------

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Num(n) => Some(*n as i64),
            _ => None,
        }
    }

    fn as_u64(&self) -> Option<u64> {
        match self {
            Json::Num(n) if *n >= 0.0 => Some(*n as u64),
            _ => None,
        }
    }

    fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    fn as_arr(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    fn as_obj(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Json::Obj(m) => Some(m),
            _ => None,
        }
    }

    fn get(&self, key: &str) -> Option<&Json> {
        self.as_obj()?.get(key)
    }

    fn to_json_string(&self) -> String {
        let mut out = String::new();
        self.write_to(&mut out);
        out
    }

    fn write_to(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Num(n) => {
                if n.is_finite() {
                    if n.fract() == 0.0 && *n >= (i64::MIN as f64) && *n <= (i64::MAX as f64) {
                        out.push_str(&(*n as i64).to_string());
                    } else {
                        out.push_str(&n.to_string());
                    }
                } else {
                    out.push_str("0");
                }
            }
            Json::Str(s) => write_json_str(s, out),
            Json::Arr(arr) => {
                out.push('[');
                for (i, item) in arr.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_to(out);
                }
                out.push(']');
            }
            Json::Obj(map) => {
                out.push('{');
                for (i, (k, v)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_json_str(k, out);
                    out.push(':');
                    v.write_to(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_json_str(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn parse(input: &'a str) -> Option<Json> {
        let stripped = input.strip_prefix('\u{feff}').unwrap_or(input);
        let mut p = JsonParser {
            bytes: stripped.as_bytes(),
            pos: 0,
        };
        let v = p.parse_value()?;
        p.skip_ws();
        if p.pos == p.bytes.len() {
            Some(v)
        } else {
            None
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b' ' | b'\n' | b'\r' | b'\t') {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Option<Json> {
        self.skip_ws();
        match self.peek()? {
            b'"' => self.parse_string().map(Json::Str),
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b't' => self.expect_lit(b"true").map(|_| Json::Bool(true)),
            b'f' => self.expect_lit(b"false").map(|_| Json::Bool(false)),
            b'n' => self.expect_lit(b"null").map(|_| Json::Null),
            b'-' | b'0'..=b'9' => self.parse_number(),
            _ => None,
        }
    }

    fn expect_lit(&mut self, lit: &[u8]) -> Option<()> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Some(())
        } else {
            None
        }
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.peek()? != b'"' {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Some(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self.bytes.get(self.pos)?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let code = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&code) {
                            if self.bytes.get(self.pos..self.pos + 2) == Some(b"\\u") {
                                self.pos += 2;
                                let low = self.parse_hex4()?;
                                if (0xDC00..=0xDFFF).contains(&low) {
                                    let cp = 0x10000 + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                                    if let Some(c) = char::from_u32(cp) {
                                        out.push(c);
                                    }
                                }
                            }
                        } else if let Some(c) = char::from_u32(code as u32) {
                            out.push(c);
                        }
                    }
                    _ => return None,
                }
            } else {
                let start = self.pos;
                while self.pos < self.bytes.len() && self.bytes[self.pos] != b'"' && self.bytes[self.pos] != b'\\' {
                    self.pos += 1;
                }
                let s = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
                out.push_str(s);
            }
        }
        None
    }

    fn parse_hex4(&mut self) -> Option<u16> {
        let slice = self.bytes.get(self.pos..self.pos + 4)?;
        self.pos += 4;
        let s = std::str::from_utf8(slice).ok()?;
        u16::from_str_radix(s, 16).ok()
    }

    fn parse_number(&mut self) -> Option<Json> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                self.pos += 1;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        let n: f64 = s.parse().ok()?;
        Some(Json::Num(n))
    }

    fn parse_array(&mut self) -> Option<Json> {
        self.pos += 1; // '['
        let mut arr = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Some(Json::Arr(arr));
        }
        loop {
            arr.push(self.parse_value()?);
            self.skip_ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Some(Json::Arr(arr));
                }
                _ => return None,
            }
        }
    }

    fn parse_object(&mut self) -> Option<Json> {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Some(Json::Obj(map));
        }
        loop {
            self.skip_ws();
            let k = self.parse_string()?;
            self.skip_ws();
            if self.peek()? != b':' {
                return None;
            }
            self.pos += 1;
            let v = self.parse_value()?;
            map.insert(k, v);
            self.skip_ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Some(Json::Obj(map));
                }
                _ => return None,
            }
        }
    }
}

// ------------------------- Config & State Helpers -------------------------

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn normalize_runtime_mode(s: &str) -> Option<&'static str> {
    match s.trim().to_ascii_lowercase().as_str() {
        "off" => Some("off"),
        "lite" => Some("lite"),
        "full" => Some("full"),
        "ultra" => Some("ultra"),
        _ => None,
    }
}

fn is_deactivation_command(text: &str) -> bool {
    let trimmed = text.trim().to_ascii_lowercase();
    let clean = trimmed.trim_end_matches(|c: char| matches!(c, '.' | '!' | '?' | ' ' | '\t' | '\r' | '\n'));
    matches!(clean, "stop ponytail" | "stop zrponytail" | "stop zr ponytail" | "normal mode")
}

fn plugin_root() -> PathBuf {
    if let Ok(root) = env::var("PLUGIN_ROOT") {
        let p = PathBuf::from(root);
        if p.is_dir() {
            return p;
        }
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(bin_dir) = exe.parent() {
            if let Some(root) = bin_dir.parent() {
                if root.join("plugin.json").is_file() {
                    return root.to_path_buf();
                }
            }
        }
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn plugin_data_dir() -> PathBuf {
    if let Ok(d) = env::var("PLUGIN_DATA") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    plugin_root().join(".state")
}

fn config_paths_for_read() -> Vec<PathBuf> {
    let mut out = Vec::new();
    out.push(plugin_data_dir().join("config.json"));
    out.push(plugin_root().join(".state").join("config.json"));
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            out.push(PathBuf::from(xdg).join("ponytail").join("config.json"));
        }
    }
    if let Ok(home) = env::var("HOME") {
        if !home.trim().is_empty() {
            out.push(PathBuf::from(home).join(".config").join("ponytail").join("config.json"));
        }
    }
    out
}

fn get_default_mode() -> &'static str {
    for var in ["ZR_PONYTAIL_DEFAULT_MODE", "PONYTAIL_DEFAULT_MODE"] {
        if let Ok(val) = env::var(var) {
            if let Some(m) = normalize_runtime_mode(&val) {
                return m;
            }
        }
    }
    for path in config_paths_for_read() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Some(json) = JsonParser::parse(&text) {
                if let Some(dm) = json.get("defaultMode").and_then(|v| v.as_str()) {
                    if let Some(m) = normalize_runtime_mode(dm) {
                        return m;
                    }
                }
            }
        }
    }
    DEFAULT_MODE
}

fn atomic_write_string(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp.{}.{}", process::id(), now_ms()));
    {
        let mut f = File::create(&tmp)?;
        f.write_all(content.as_bytes())?;
        f.flush()?;
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

fn write_default_mode(mode: &str) -> Result<&'static str, String> {
    let normalized = normalize_runtime_mode(mode).ok_or_else(|| "Invalid mode".to_string())?;
    let targets = [
        plugin_data_dir().join("config.json"),
        plugin_root().join(".state").join("config.json"),
    ];
    let mut last_err = None;
    let mut wrote_any = false;
    for target in &targets {
        let mut obj = match fs::read_to_string(target) {
            Ok(txt) => match JsonParser::parse(&txt) {
                Some(Json::Obj(m)) => m,
                _ => BTreeMap::new(),
            },
            Err(_) => BTreeMap::new(),
        };
        obj.insert("defaultMode".to_string(), Json::Str(normalized.to_string()));
        let serialized = Json::Obj(obj).to_json_string();
        match atomic_write_string(target, &serialized) {
            Ok(()) => wrote_any = true,
            Err(e) => last_err = Some(e.to_string()),
        }
    }
    if wrote_any {
        Ok(normalized)
    } else {
        Err(last_err.unwrap_or_else(|| "Unable to save config.json".to_string()))
    }
}

// ------------------------- Band & Session State -------------------------

#[derive(Debug, Clone)]
struct BandState {
    mode: String,
    default_mode: String,
    band_visible: bool,
    conversation_id: String,
    turns: u64,
    reuse_ops: u64,
    write_ops: u64,
    agent_time_sec: u64,
    turn_start_ms: u64,
    tests_status: String,
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: u64,
    updated_at_ms: u64,
    ui_seq_applied: u64,
}

impl BandState {
    fn new_default(conv_id: &str) -> Self {
        let def = get_default_mode().to_string();
        Self {
            mode: def.clone(),
            default_mode: def,
            band_visible: true,
            conversation_id: conv_id.to_string(),
            turns: 0,
            reuse_ops: 0,
            write_ops: 0,
            agent_time_sec: 0,
            turn_start_ms: 0,
            tests_status: "none".to_string(),
            input_tokens: 0,
            output_tokens: 0,
            cache_read_tokens: 0,
            updated_at_ms: now_ms(),
            ui_seq_applied: 0,
        }
    }

    fn total_tokens(&self) -> u64 {
        self.input_tokens
            .saturating_add(self.output_tokens)
            .saturating_add(self.cache_read_tokens)
    }

    fn reuse_percent(&self) -> u64 {
        let total = self.reuse_ops + self.write_ops;
        if total == 0 {
            0
        } else {
            (self.reuse_ops * 100) / total
        }
    }

    fn from_json(j: &Json) -> Option<Self> {
        let mode = j
            .get("mode")
            .and_then(|v| v.as_str())
            .and_then(normalize_runtime_mode)
            .unwrap_or(DEFAULT_MODE)
            .to_string();
        let default_mode = j
            .get("defaultMode")
            .and_then(|v| v.as_str())
            .and_then(normalize_runtime_mode)
            .unwrap_or_else(|| get_default_mode())
            .to_string();
        let band_visible = j.get("bandVisible").and_then(|v| v.as_bool()).unwrap_or(true);
        let conversation_id = j
            .get("conversationId")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let turns = j.get("turns").and_then(|v| v.as_u64()).unwrap_or(0);
        let reuse_ops = j.get("reuseOps").and_then(|v| v.as_u64()).unwrap_or(0);
        let write_ops = j.get("writeOps").and_then(|v| v.as_u64()).unwrap_or(0);
        let agent_time_sec = j.get("agentTimeSec").and_then(|v| v.as_u64()).unwrap_or(0);
        let turn_start_ms = j.get("turnStartMs").and_then(|v| v.as_u64()).unwrap_or(0);
        let tests_status = j
            .get("testsStatus")
            .and_then(|v| v.as_str())
            .unwrap_or("none")
            .to_string();
        let input_tokens = j.get("inputTokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let output_tokens = j.get("outputTokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let cache_read_tokens = j.get("cacheReadTokens").and_then(|v| v.as_u64()).unwrap_or(0);
        let updated_at_ms = j.get("updatedAtMs").and_then(|v| v.as_u64()).unwrap_or(0);
        let ui_seq_applied = j.get("uiSeqApplied").and_then(|v| v.as_u64()).unwrap_or(0);
        Some(Self {
            mode,
            default_mode,
            band_visible,
            conversation_id,
            turns,
            reuse_ops,
            write_ops,
            agent_time_sec,
            turn_start_ms,
            tests_status,
            input_tokens,
            output_tokens,
            cache_read_tokens,
            updated_at_ms,
            ui_seq_applied,
        })
    }

    fn to_json(&self) -> Json {
        let mut m = BTreeMap::new();
        m.insert("mode".to_string(), Json::Str(self.mode.clone()));
        m.insert("defaultMode".to_string(), Json::Str(self.default_mode.clone()));
        m.insert("bandVisible".to_string(), Json::Bool(self.band_visible));
        m.insert("conversationId".to_string(), Json::Str(self.conversation_id.clone()));
        m.insert("turns".to_string(), Json::Num(self.turns as f64));
        m.insert("reuseOps".to_string(), Json::Num(self.reuse_ops as f64));
        m.insert("writeOps".to_string(), Json::Num(self.write_ops as f64));
        m.insert("reusePercent".to_string(), Json::Num(self.reuse_percent() as f64));
        m.insert("agentTimeSec".to_string(), Json::Num(self.agent_time_sec as f64));
        m.insert("turnStartMs".to_string(), Json::Num(self.turn_start_ms as f64));
        m.insert("testsStatus".to_string(), Json::Str(self.tests_status.clone()));
        m.insert("inputTokens".to_string(), Json::Num(self.input_tokens as f64));
        m.insert("outputTokens".to_string(), Json::Num(self.output_tokens as f64));
        m.insert("cacheReadTokens".to_string(), Json::Num(self.cache_read_tokens as f64));
        m.insert("totalTokens".to_string(), Json::Num(self.total_tokens() as f64));
        m.insert("updatedAtMs".to_string(), Json::Num(self.updated_at_ms as f64));
        m.insert("uiSeqApplied".to_string(), Json::Num(self.ui_seq_applied as f64));
        Json::Obj(m)
    }
}

fn extract_json_u64_field(line: &str, key_pat: &str) -> u64 {
    let idx = match line.find(key_pat) {
        Some(i) => i + key_pat.len(),
        None => return 0,
    };
    let bytes = line.as_bytes();
    let mut pos = idx;
    while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t' | b':' | b'"') {
        pos += 1;
    }
    let start = pos;
    while pos < bytes.len() && bytes[pos].is_ascii_digit() {
        pos += 1;
    }
    if pos == start {
        return 0;
    }
    line[start..pos].parse::<u64>().unwrap_or(0)
}

fn scan_transcript_tokens(path: &Path) -> Option<(u64, u64, u64)> {
    let file = File::open(path).ok()?;
    let reader = BufReader::with_capacity(16 * 1024, file);
    let mut inp: u64 = 0;
    let mut outp: u64 = 0;
    let mut cache: u64 = 0;
    for line_res in reader.lines() {
        let line = match line_res {
            Ok(l) => l,
            Err(_) => continue,
        };
        if !line.contains("\"input_tokens\"") && !line.contains("\"output_tokens\"") {
            continue;
        }
        inp = inp.saturating_add(extract_json_u64_field(&line, "\"input_tokens\""));
        outp = outp.saturating_add(extract_json_u64_field(&line, "\"output_tokens\""));
        cache = cache.saturating_add(extract_json_u64_field(&line, "\"cache_read_tokens\""));
    }
    Some((inp, outp, cache))
}

fn refresh_tokens_from_payload(st: &mut BandState, payload: &Json) {
    if let Some(tp) = payload.get("transcriptPath").and_then(|v| v.as_str()) {
        if !tp.is_empty() {
            if let Some((inp, outp, cache)) = scan_transcript_tokens(Path::new(tp)) {
                st.input_tokens = inp;
                st.output_tokens = outp;
                st.cache_read_tokens = cache;
            }
        }
    }
}

fn band_state_primary_path() -> PathBuf {
    // Fixed path readable directly by ZrAndroidBridge for the WebView Band.
    plugin_root().join("band-state.json")
}

fn band_state_data_path() -> PathBuf {
    plugin_data_dir().join("band-state.json")
}

fn ui_override_path() -> PathBuf {
    plugin_root().join("ui-override.json")
}

fn load_band_state(conv_id: &str) -> BandState {
    for p in [band_state_primary_path(), band_state_data_path()] {
        if let Ok(txt) = fs::read_to_string(&p) {
            if let Some(j) = JsonParser::parse(&txt) {
                if let Some(st) = BandState::from_json(&j) {
                    return st;
                }
            }
        }
    }
    BandState::new_default(conv_id)
}

fn save_band_state(st: &mut BandState) {
    st.updated_at_ms = now_ms();
    let text = st.to_json().to_json_string();
    let p1 = band_state_primary_path();
    let _ = atomic_write_string(&p1, &text);
    let p2 = band_state_data_path();
    if p2 != p1 {
        let _ = atomic_write_string(&p2, &text);
    }
}

fn apply_ui_override_if_any(st: &mut BandState) -> Option<String> {
    let txt = fs::read_to_string(ui_override_path()).ok()?;
    let j = JsonParser::parse(&txt)?;
    let seq = j.get("seq").and_then(|v| v.as_u64()).unwrap_or(0);
    if seq == 0 || seq <= st.ui_seq_applied {
        return None;
    }
    st.ui_seq_applied = seq;
    let mut mode_changed: Option<String> = None;
    if let Some(bv) = j.get("bandVisible").and_then(|v| v.as_bool()) {
        st.band_visible = bv;
    }
    if let Some(m) = j.get("mode").and_then(|v| v.as_str()).and_then(normalize_runtime_mode) {
        if st.mode != m {
            st.mode = m.to_string();
            mode_changed = Some(m.to_string());
        }
    }
    mode_changed
}

// ------------------------- Instruction Filtering -------------------------

fn filter_skill_body_for_mode(body: &str, mode: &str) -> String {
    let effective = normalize_runtime_mode(mode).unwrap_or(DEFAULT_MODE);
    let without_frontmatter = strip_frontmatter(body);
    let mut kept = Vec::new();
    for line in without_frontmatter.lines() {
        let trimmed = line.trim_start();
        if let Some(label) = extract_table_mode_label(trimmed) {
            if let Some(label_mode) = normalize_runtime_mode(label) {
                if label_mode != effective {
                    continue;
                }
            }
        }
        if let Some(label) = extract_example_mode_label(trimmed) {
            if let Some(label_mode) = normalize_runtime_mode(label) {
                if label_mode != effective {
                    continue;
                }
            }
        }
        kept.push(line);
    }
    kept.join("\n")
}

fn strip_frontmatter(body: &str) -> &str {
    let s = body.strip_prefix('\u{feff}').unwrap_or(body);
    if !s.starts_with("---") {
        return s;
    }
    let rest = &s[3..];
    let after_first_nl = match rest.find('\n') {
        Some(i) => &rest[i + 1..],
        None => return s,
    };
    let mut offset = 0usize;
    for line in after_first_nl.split_inclusive('\n') {
        let t = line.trim();
        offset += line.len();
        if t == "---" {
            return after_first_nl[offset..].trim_start_matches(|c| c == '\r' || c == '\n');
        }
    }
    s
}

fn extract_table_mode_label(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('|')?.trim_start();
    let rest = rest.strip_prefix("**")?;
    let end = rest.find("**")?;
    let label = rest[..end].trim();
    let after = rest[end + 2..].trim_start();
    if after.starts_with('|') {
        Some(label)
    } else {
        None
    }
}

fn extract_example_mode_label(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('-')?.trim_start();
    let colon = rest.find(':')?;
    let label = rest[..colon].trim();
    let after = rest[colon + 1..].trim_start();
    if after.starts_with('"') {
        Some(label)
    } else {
        None
    }
}

fn build_instructions(mode: &str) -> String {
    let effective = normalize_runtime_mode(mode).unwrap_or(DEFAULT_MODE);
    let skill_path = plugin_root().join("skills").join("zrponytail").join("SKILL.md");
    if let Ok(raw) = fs::read_to_string(&skill_path) {
        return format!(
            "ZR PONYTAIL MODE ACTIVE - level: {}\n\n{}",
            effective,
            filter_skill_body_for_mode(&raw, effective)
        );
    }
    format!(
        "ZR PONYTAIL MODE ACTIVE - level: {}\n\nSwitch level: `/zrponytail lite|full|ultra`. Off: `/zrponytail off`, \"stop ponytail\", or \"normal mode\".\n\n{}",
        effective, FALLBACK_RULES
    )
}

// ------------------------- Codebase Map (15 Languages) -------------------------

fn is_skip_dir(name: &str) -> bool {
    matches!(
        name,
        "node_modules"
            | ".git"
            | "dist"
            | "build"
            | "out"
            | "vendor"
            | "venv"
            | ".venv"
            | "__pycache__"
            | "coverage"
            | ".next"
            | "target"
            | "migrations"
            | "versions"
            | "fixtures"
            | "test"
            | "tests"
            | "__tests__"
            | "spec"
    )
}

fn is_skip_file(file_name: &str) -> bool {
    if file_name.starts_with("test_") {
        return true;
    }
    let lower = file_name.to_ascii_lowercase();
    for suffix in ["_test.", ".test.", ".spec.", ".gen.", ".min.", ".d."] {
        if lower.contains(suffix) {
            return true;
        }
    }
    false
}

fn lang_for_ext(ext: &str) -> Option<&'static str> {
    match ext {
        "py" => Some("py"),
        "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" => Some("js"),
        "go" => Some("go"),
        "rs" => Some("rs"),
        "rb" => Some("rb"),
        "java" | "kt" | "swift" | "cs" | "php" => Some("jvm"),
        _ => None,
    }
}

fn is_shared_path(rel: &str) -> bool {
    let l = rel.to_ascii_lowercase();
    for kw in [
        "util",
        "helper",
        "lib",
        "common",
        "shared",
        "service",
        "component",
        "hook",
        "core",
        "model",
        "schema",
        "api",
    ] {
        if l.contains(kw) {
            return true;
        }
    }
    false
}

fn is_safe_path(rel: &str) -> bool {
    !rel.is_empty()
        && rel.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(b, b'_' | b'.' | b'@' | b'+' | b'$' | b'(' | b')' | b'[' | b']' | b'/' | b'-')
        })
}

fn take_ident(s: &str, allow_dollar: bool, allow_dot: bool) -> Option<&str> {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let first = bytes[0];
    if !(first.is_ascii_alphabetic() || first == b'_' || (allow_dollar && first == b'$')) {
        return None;
    }
    let mut end = 1;
    while end < bytes.len() {
        let b = bytes[end];
        if b.is_ascii_alphanumeric()
            || b == b'_'
            || (allow_dollar && b == b'$')
            || (allow_dot && b == b'.')
        {
            end += 1;
        } else {
            break;
        }
    }
    Some(&s[..end])
}

fn push_unique_name(names: &mut Vec<String>, candidate: &str) {
    if !candidate.is_empty() && !candidate.starts_with('_') && !names.iter().any(|x| x == candidate) {
        names.push(candidate.to_string());
    }
}

fn extract_symbols(lang: &str, text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in text.lines() {
        match lang {
            "py" => {
                if let Some(rest) = line.strip_prefix("def ").or_else(|| line.strip_prefix("async def ")) {
                    if let Some(id) = take_ident(rest.trim_start(), false, false) {
                        push_unique_name(&mut names, id);
                    }
                } else if let Some(rest) = line.strip_prefix("class ") {
                    if let Some(id) = take_ident(rest.trim_start(), false, false) {
                        push_unique_name(&mut names, id);
                    }
                }
            }
            "js" => {
                if let Some(mut rest) = line.strip_prefix("export ") {
                    rest = rest.trim_start();
                    if let Some(braced) = rest.strip_prefix('{') {
                        if let Some(close) = braced.find('}') {
                            for part in braced[..close].split(',') {
                                let mut p = part.trim();
                                if let Some(after_type) = p.strip_prefix("type ") {
                                    p = after_type.trim_start();
                                }
                                if let Some(idx) = p.find(" as ") {
                                    p = p[idx + 4..].trim();
                                }
                                if let Some(id) = take_ident(p, true, false) {
                                    push_unique_name(&mut names, id);
                                }
                            }
                        }
                        continue;
                    }
                    if let Some(r) = rest.strip_prefix("default ") {
                        rest = r.trim_start();
                    }
                    if let Some(r) = rest.strip_prefix("async ") {
                        rest = r.trim_start();
                    }
                    for kw in [
                        "function* ",
                        "function ",
                        "class ",
                        "const ",
                        "let ",
                        "var ",
                        "interface ",
                        "type ",
                        "enum ",
                    ] {
                        if let Some(r) = rest.strip_prefix(kw) {
                            if let Some(id) = take_ident(r.trim_start(), true, false) {
                                push_unique_name(&mut names, id);
                            }
                            break;
                        }
                    }
                }
            }
            "go" => {
                if let Some(mut rest) = line.strip_prefix("func ") {
                    rest = rest.trim_start();
                    if rest.starts_with('(') {
                        if let Some(close) = rest.find(')') {
                            rest = rest[close + 1..].trim_start();
                        }
                    }
                    if let Some(id) = take_ident(rest, false, false) {
                        if id.as_bytes()[0].is_ascii_uppercase() {
                            push_unique_name(&mut names, id);
                        }
                    }
                } else if let Some(rest) = line.strip_prefix("type ") {
                    if let Some(id) = take_ident(rest.trim_start(), false, false) {
                        if id.as_bytes()[0].is_ascii_uppercase() {
                            push_unique_name(&mut names, id);
                        }
                    }
                }
            }
            "rs" => {
                if let Some(mut rest) = line.strip_prefix("pub ") {
                    rest = rest.trim_start();
                    if let Some(r) = rest.strip_prefix("async ") {
                        rest = r.trim_start();
                    }
                    for kw in ["fn ", "struct ", "enum ", "trait ", "type "] {
                        if let Some(r) = rest.strip_prefix(kw) {
                            if let Some(id) = take_ident(r.trim_start(), false, false) {
                                push_unique_name(&mut names, id);
                            }
                            break;
                        }
                    }
                }
            }
            "rb" => {
                let t = line.trim_start();
                for kw in ["def ", "class ", "module "] {
                    if let Some(r) = t.strip_prefix(kw) {
                        if let Some(id) = take_ident(r.trim_start(), false, true) {
                            push_unique_name(&mut names, id);
                        }
                        break;
                    }
                }
            }
            "jvm" => {
                let mut t = line.trim_start();
                for mod_kw in ["public ", "static ", "final ", "abstract ", "sealed ", "data ", "open "] {
                    if let Some(r) = t.strip_prefix(mod_kw) {
                        t = r.trim_start();
                    }
                }
                for kw in ["class ", "interface ", "enum ", "record "] {
                    if let Some(r) = t.strip_prefix(kw) {
                        if let Some(id) = take_ident(r.trim_start(), false, false) {
                            push_unique_name(&mut names, id);
                        }
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    names
}

fn list_repo_files(root: &Path, deadline: Instant) -> Vec<String> {
    // Try git ls-files first (respects .gitignore cleanly), fall back to bounded directory walk.
    if let Ok(output) = Command::new("git")
        .arg("ls-files")
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    {
        if output.status.success() {
            let txt = String::from_utf8_lossy(&output.stdout);
            let tracked: Vec<String> = txt
                .lines()
                .filter(|l| !l.is_empty())
                .take(MAX_MAP_FILES * 5)
                .map(|s| s.to_string())
                .collect();
            if !tracked.is_empty() {
                return tracked;
            }
        }
    }

    let mut out = Vec::new();
    fn walk(root: &Path, dir: &Path, depth: usize, deadline: Instant, out: &mut Vec<String>) {
        if depth > MAX_MAP_DEPTH || out.len() >= MAX_MAP_FILES * 5 || Instant::now() >= deadline {
            return;
        }
        let entries = match fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => return,
        };
        for ent in entries.flatten() {
            if Instant::now() >= deadline || out.len() >= MAX_MAP_FILES * 5 {
                return;
            }
            let name = ent.file_name();
            let name_str = name.to_string_lossy();
            if name_str.starts_with('.') {
                continue;
            }
            let ft = match ent.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            let full = ent.path();
            if ft.is_dir() {
                if !is_skip_dir(&name_str) {
                    walk(root, &full, depth + 1, deadline, out);
                }
            } else if ft.is_file() {
                if let Ok(rel) = full.strip_prefix(root) {
                    out.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    walk(root, root, 0, deadline, &mut out);
    out
}

fn build_codebase_map(root: &Path) -> String {
    if env::var("PONYTAIL_MAP").ok().as_deref() == Some("0") {
        return String::new();
    }
    if !root.is_dir() {
        return String::new();
    }
    let budget: usize = env::var("PONYTAIL_MAP_CHARS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_MAP_BUDGET);
    let deadline = Instant::now() + Duration::from_millis(MAP_DEADLINE_MS);

    let mut files: Vec<String> = list_repo_files(root, deadline)
        .into_iter()
        .filter(|rel| {
            if !is_safe_path(rel) {
                return false;
            }
            let p = Path::new(rel);
            let ext = match p.extension().and_then(|e| e.to_str()) {
                Some(e) => e,
                None => return false,
            };
            if lang_for_ext(ext).is_none() {
                return false;
            }
            if let Some(fname) = p.file_name().and_then(|f| f.to_str()) {
                if is_skip_file(fname) {
                    return false;
                }
            }
            for comp in rel.split('/') {
                if is_skip_dir(comp) {
                    return false;
                }
            }
            true
        })
        .take(MAX_MAP_FILES)
        .collect();

    files.sort_by(|a, b| {
        let sa = is_shared_path(a);
        let sb = is_shared_path(b);
        sb.cmp(&sa).then_with(|| a.cmp(b))
    });

    let mut dirs: Vec<(String, Vec<Vec<String>>)> = Vec::new();
    let mut dir_index: BTreeMap<String, usize> = BTreeMap::new();

    for rel in files {
        if Instant::now() >= deadline {
            break;
        }
        let full = root.join(&rel);
        let meta = match fs::symlink_metadata(&full) {
            Ok(m) if m.is_file() => m,
            _ => continue,
        };
        let mut buf = vec![0u8; (meta.len() as usize).min(MAX_FILE_SCAN_BYTES)];
        let mut f = match File::open(&full) {
            Ok(f) => f,
            Err(_) => continue,
        };
        if f.read_exact(&mut buf).is_err() {
            continue;
        }
        let text = String::from_utf8_lossy(&buf);
        let ext = Path::new(&rel).extension().and_then(|e| e.to_str()).unwrap_or("");
        let lang = match lang_for_ext(ext) {
            Some(l) => l,
            None => continue,
        };
        let syms = extract_symbols(lang, &text);
        if syms.is_empty() {
            continue;
        }
        let dir = match Path::new(&rel).parent().and_then(|p| p.to_str()) {
            Some("") | None => ".".to_string(),
            Some(d) => d.to_string(),
        };
        if let Some(&idx) = dir_index.get(&dir) {
            dirs[idx].1.push(syms);
        } else {
            let idx = dirs.len();
            dir_index.insert(dir.clone(), idx);
            dirs.push((dir, vec![syms]));
        }
    }

    let mut lines = Vec::new();
    let mut used = 0usize;
    let mut skipped = 0usize;

    for (dir, per_file) in dirs {
        let per_limit = if per_file.len() > 8 { 1 } else { 3 };
        let mut seen = HashSet::new();
        let mut uniq = Vec::new();
        for file_syms in per_file {
            for sym in file_syms.into_iter().take(per_limit) {
                if seen.insert(sym.clone()) {
                    uniq.push(sym);
                }
            }
        }
        let suffix = if uniq.len() > 30 { ", ..." } else { "" };
        let joined = uniq.into_iter().take(30).collect::<Vec<_>>().join(", ");
        let line = format!("{}/: {}{}", dir, joined, suffix);
        if used + line.len() > budget {
            skipped += 1;
            continue;
        }
        used += line.len() + 1;
        lines.push(line);
    }

    if lines.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "Codebase map (what already exists; reuse it, read a file only when you need its details):\n",
    );
    out.push_str(&lines.join("\n"));
    if skipped > 0 {
        out.push_str(&format!("\n({} more folders not listed)", skipped));
    }
    out
}

// ------------------------- Antigravity Hook Outputs -------------------------

fn emit_inject_system_message(msg: &str) {
    let mut sm = BTreeMap::new();
    sm.insert("systemMessage".to_string(), Json::Str(msg.to_string()));
    let mut step = BTreeMap::new();
    step.insert("systemMessage".to_string(), Json::Obj(sm));
    let mut root = BTreeMap::new();
    root.insert("injectSteps".to_string(), Json::Arr(vec![Json::Obj(step)]));
    println!("{}", Json::Obj(root).to_json_string());
}

fn emit_empty_json() {
    println!("{{}}");
}

fn resolve_workspace_root(payload: &Json) -> Option<PathBuf> {
    if let Some(cwd) = payload.get("cwd").and_then(|v| v.as_str()) {
        let p = PathBuf::from(cwd);
        if p.is_dir() {
            return Some(p);
        }
    }
    if let Some(arr) = payload.get("workspacePaths").and_then(|v| v.as_arr()) {
        for item in arr {
            if let Some(s) = item.as_str() {
                let p = PathBuf::from(s);
                if p.is_dir() {
                    return Some(p);
                }
            }
        }
    }
    None
}

// ------------------------- Hook Handlers -------------------------

fn handle_session_start(payload: &Json) {
    let conv_id = payload
        .get("conversationId")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let prev = load_band_state(conv_id);
    let mode = get_default_mode();

    let mut st = BandState {
        mode: mode.to_string(),
        default_mode: mode.to_string(),
        band_visible: prev.band_visible,
        conversation_id: conv_id.to_string(),
        turns: 0,
        reuse_ops: 0,
        write_ops: 0,
        agent_time_sec: 0,
        turn_start_ms: 0,
        tests_status: "none".to_string(),
        input_tokens: 0,
        output_tokens: 0,
        cache_read_tokens: 0,
        updated_at_ms: now_ms(),
        ui_seq_applied: prev.ui_seq_applied,
    };
    let _ = apply_ui_override_if_any(&mut st);
    refresh_tokens_from_payload(&mut st, payload);
    save_band_state(&mut st);

    if st.mode == "off" {
        emit_empty_json();
        return;
    }

    let mut msg = build_instructions(&st.mode);
    if let Some(ws) = resolve_workspace_root(payload) {
        let map = build_codebase_map(&ws);
        if !map.is_empty() {
            msg.push_str("\n\n");
            msg.push_str(&map);
        }
    }
    emit_inject_system_message(&msg);
}

#[derive(Debug, PartialEq)]
enum ParsedCommand {
    None,
    Bare,
    SetMode(&'static str),
    SetDefault(&'static str),
    BandToggle,
    BandSet(bool),
    Deactivate,
}

fn parse_user_command(prompt: &str) -> ParsedCommand {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return ParsedCommand::None;
    }
    if is_deactivation_command(trimmed) {
        return ParsedCommand::Deactivate;
    }
    let lower = trimmed.to_ascii_lowercase();
    let first_char = lower.chars().next().unwrap_or(' ');
    if !matches!(first_char, '/' | '@' | '$') {
        return ParsedCommand::None;
    }
    let parts: Vec<&str> = lower.split_whitespace().collect();
    if parts.is_empty() {
        return ParsedCommand::None;
    }
    let cmd = format!("/{}", &parts[0][1..]);
    let is_root_cmd = matches!(
        cmd.as_str(),
        "/zrponytail" | "/ponytail" | "/zr-ponytail:zrponytail" | "/ponytail:ponytail"
    );
    if !is_root_cmd {
        // One-shot skills (/zrponytail-review, /zrponytail-audit, etc.) must NEVER alter session mode.
        return ParsedCommand::None;
    }
    let arg = parts.get(1).copied().unwrap_or("");
    match arg {
        "" => ParsedCommand::Bare,
        "lite" => ParsedCommand::SetMode("lite"),
        "full" => ParsedCommand::SetMode("full"),
        "ultra" => ParsedCommand::SetMode("ultra"),
        "off" => ParsedCommand::SetMode("off"),
        "default" => {
            if let Some(dmode) = parts.get(2).and_then(|m| normalize_runtime_mode(m)) {
                ParsedCommand::SetDefault(dmode)
            } else {
                ParsedCommand::None
            }
        }
        "band" => match parts.get(2).copied().unwrap_or("") {
            "on" => ParsedCommand::BandSet(true),
            "off" => ParsedCommand::BandSet(false),
            "" => ParsedCommand::BandToggle,
            _ => ParsedCommand::None,
        },
        _ => ParsedCommand::None,
    }
}

fn handle_pre_invocation(payload: &Json) {
    let invocation_num = payload.get("invocationNum").and_then(|v| v.as_i64()).unwrap_or(0);
    if invocation_num != 0 {
        emit_empty_json();
        return;
    }

    let conv_id = payload
        .get("conversationId")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let last_input = payload
        .get("lastUserInput")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let mut st = load_band_state(conv_id);
    let mut injected: Option<String> = None;

    // Reset per-conversation counters if this is a brand-new conversation where SessionStart was missed.
    if !conv_id.is_empty() && st.conversation_id != conv_id {
        let def = get_default_mode().to_string();
        st.conversation_id = conv_id.to_string();
        st.mode = def.clone();
        st.default_mode = def;
        st.turns = 0;
        st.reuse_ops = 0;
        st.write_ops = 0;
        st.agent_time_sec = 0;
        st.tests_status = "none".to_string();
        st.input_tokens = 0;
        st.output_tokens = 0;
        st.cache_read_tokens = 0;
        if st.mode != "off" {
            let mut msg = build_instructions(&st.mode);
            if let Some(ws) = resolve_workspace_root(payload) {
                let map = build_codebase_map(&ws);
                if !map.is_empty() {
                    msg.push_str("\n\n");
                    msg.push_str(&map);
                }
            }
            injected = Some(msg);
        }
    }

    // Apply any Band UI tap override made before this turn.
    if let Some(ui_mode) = apply_ui_override_if_any(&mut st) {
        if ui_mode == "off" {
            injected = Some("ZR PONYTAIL MODE OFF - switched via ZR Band. Respond normally without Ponytail restrictions.".to_string());
        } else {
            injected = Some(format!(
                "ZR PONYTAIL MODE CHANGED (via ZR Band) - level: {}\n\n{}",
                ui_mode,
                build_instructions(&ui_mode)
            ));
        }
    }

    st.turns = st.turns.saturating_add(1);
    st.turn_start_ms = now_ms();

    match parse_user_command(last_input) {
        ParsedCommand::None => {}
        ParsedCommand::SetDefault(dmode) => {
            let notice = match write_default_mode(dmode) {
                Ok(saved) => {
                    st.default_mode = saved.to_string();
                    format!("ZR PONYTAIL DEFAULT SET - new sessions start in {}. Confirm in one short line.", saved)
                }
                Err(e) => format!("ZR PONYTAIL DEFAULT NOT SAVED: {}", e),
            };
            injected = Some(notice);
        }
        ParsedCommand::BandToggle => {
            st.band_visible = !st.band_visible;
            let notice = if st.band_visible {
                "ZR PONYTAIL BAND ON: the band shows above the chat box again. The mode level is unchanged. Confirm in one short line."
            } else {
                "ZR PONYTAIL BAND OFF: the band above the chat box is hidden; `/zrponytail band` brings it back. The mode level is unchanged. Confirm in one short line."
            };
            injected = Some(notice.to_string());
        }
        ParsedCommand::BandSet(show) => {
            st.band_visible = show;
            let notice = if show {
                "ZR PONYTAIL BAND ON: the band shows above the chat box again. The mode level is unchanged. Confirm in one short line."
            } else {
                "ZR PONYTAIL BAND OFF: the band above the chat box is hidden; `/zrponytail band` brings it back. The mode level is unchanged. Confirm in one short line."
            };
            injected = Some(notice.to_string());
        }
        ParsedCommand::Bare => {
            if st.mode != "off" {
                injected = Some(format!(
                    "ZR PONYTAIL MODE ACTIVE - level: {}. Report current mode in one short line.",
                    st.mode
                ));
            } else {
                let target = if st.default_mode == "off" { "full" } else { st.default_mode.as_str() };
                st.mode = target.to_string();
                injected = Some(format!(
                    "ZR PONYTAIL MODE CHANGED - level: {}\n\n{}",
                    st.mode,
                    build_instructions(&st.mode)
                ));
            }
        }
        ParsedCommand::SetMode("off") | ParsedCommand::Deactivate => {
            st.mode = "off".to_string();
            injected = Some("ZR PONYTAIL MODE OFF - normal mode restored for this session.".to_string());
        }
        ParsedCommand::SetMode(m) => {
            st.mode = m.to_string();
            injected = Some(format!(
                "ZR PONYTAIL MODE CHANGED - level: {}\n\n{}",
                m,
                build_instructions(m)
            ));
        }
    }

    refresh_tokens_from_payload(&mut st, payload);
    save_band_state(&mut st);

    if let Some(msg) = injected {
        emit_inject_system_message(&msg);
    } else {
        emit_empty_json();
    }
}

fn is_test_command(cmd: &str) -> bool {
    let l = cmd.to_ascii_lowercase();
    for pat in [
        "pytest",
        "cargo test",
        "npm test",
        "npm run test",
        "pnpm test",
        "yarn test",
        "bun test",
        "go test",
        "jest",
        "vitest",
        "unittest",
        "mocha",
        "rspec",
        "phpunit",
        "gradlew test",
        "ctest",
        "node --test",
        "rustc --test",
    ] {
        if l.contains(pat) {
            return true;
        }
    }
    false
}

fn handle_post_tool_use(payload: &Json) {
    let conv_id = payload
        .get("conversationId")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let tool_name = payload
        .get("toolCall")
        .and_then(|tc| tc.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if tool_name.is_empty() {
        emit_empty_json();
        return;
    }

    let mut st = load_band_state(conv_id);
    let mut changed = false;

    if matches!(
        tool_name.as_str(),
        "read_file"
            | "view_file"
            | "view_file_outline"
            | "view_code_item"
            | "grep_search"
            | "find_by_name"
            | "list_dir"
            | "mcp_agy-fast_fast_batch_search"
            | "mcp_agy-fast_fast_quick_outline"
            | "mcp_agy-fast_fast_read_slices"
    ) {
        st.reuse_ops = st.reuse_ops.saturating_add(1);
        changed = true;
    } else if matches!(
        tool_name.as_str(),
        "write_file"
            | "write_to_file"
            | "edit_file"
            | "replace_file_content"
            | "multi_replace_file_content"
            | "mcp_agy-fast_fast_apply_edits"
    ) {
        st.write_ops = st.write_ops.saturating_add(1);
        changed = true;
    } else if matches!(tool_name.as_str(), "run_command" | "mcp_agy-fast_fast_run_checks") {
        let args_str = payload
            .get("toolCall")
            .and_then(|tc| tc.get("args"))
            .map(|a| a.to_json_string())
            .unwrap_or_default();
        if is_test_command(&args_str) {
            let has_err = payload
                .get("error")
                .and_then(|v| v.as_str())
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false);
            st.tests_status = if has_err { "fail".to_string() } else { "pass".to_string() };
            changed = true;
        }
    }

    if changed {
        save_band_state(&mut st);
    }
    emit_empty_json();
}

fn handle_stop(payload: &Json) {
    let conv_id = payload
        .get("conversationId")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let mut st = load_band_state(conv_id);
    if st.turn_start_ms > 0 {
        let now = now_ms();
        if now >= st.turn_start_ms {
            let elapsed = (now - st.turn_start_ms) / 1000;
            st.agent_time_sec = st.agent_time_sec.saturating_add(elapsed.min(3600));
        }
        st.turn_start_ms = 0;
    }
    refresh_tokens_from_payload(&mut st, payload);
    save_band_state(&mut st);
    // Always allow stop; never force continuation.
    println!("{{\"decision\":\"allow\"}}");
}

fn read_stdin_json() -> Json {
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);
    JsonParser::parse(&buf).unwrap_or_else(|| Json::Obj(BTreeMap::new()))
}

fn main() {
    let mut args = env::args().skip(1);
    let sub = args.next().unwrap_or_default();
    match sub.as_str() {
        "session-start" => {
            let payload = read_stdin_json();
            handle_session_start(&payload);
        }
        "pre-invocation" => {
            let payload = read_stdin_json();
            handle_pre_invocation(&payload);
        }
        "post-tool-use" => {
            let payload = read_stdin_json();
            handle_post_tool_use(&payload);
        }
        "stop" => {
            let payload = read_stdin_json();
            handle_stop(&payload);
        }
        "map" => {
            let target = args
                .next()
                .map(PathBuf::from)
                .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            let m = build_codebase_map(&target);
            if !m.is_empty() {
                println!("{}", m);
            }
        }
        "version" | "--version" | "-V" => {
            println!("zr-ponytail-hook 5.4.1-zr");
        }
        _ => {
            emit_empty_json();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_roundtrip_and_escapes() {
        let raw = "\u{feff}{\"conversationId\":\"abc-123\",\"invocationNum\":0,\"lastUserInput\":\"/zrponytail ultra\\nline2\",\"ok\":true,\"arr\":[1,2]}";
        let parsed = JsonParser::parse(raw).expect("valid json");
        assert_eq!(parsed.get("conversationId").unwrap().as_str(), Some("abc-123"));
        assert_eq!(parsed.get("invocationNum").unwrap().as_i64(), Some(0));
        assert_eq!(parsed.get("lastUserInput").unwrap().as_str(), Some("/zrponytail ultra\nline2"));
        assert_eq!(parsed.get("ok").unwrap().as_bool(), Some(true));
        let re = JsonParser::parse(&parsed.to_json_string()).expect("reparse");
        assert_eq!(parsed, re);
    }

    #[test]
    fn command_parser_handles_all_modes_and_aliases() {
        assert_eq!(parse_user_command("/zrponytail"), ParsedCommand::Bare);
        assert_eq!(parse_user_command("/ponytail"), ParsedCommand::Bare);
        assert_eq!(parse_user_command("/zrponytail lite"), ParsedCommand::SetMode("lite"));
        assert_eq!(parse_user_command("/zrponytail FULL"), ParsedCommand::SetMode("full"));
        assert_eq!(parse_user_command("@ponytail ultra"), ParsedCommand::SetMode("ultra"));
        assert_eq!(parse_user_command("/zrponytail off"), ParsedCommand::SetMode("off"));
        assert_eq!(parse_user_command("/zrponytail default lite"), ParsedCommand::SetDefault("lite"));
        assert_eq!(parse_user_command("/zrponytail band"), ParsedCommand::BandToggle);
        assert_eq!(parse_user_command("/zrponytail band off"), ParsedCommand::BandSet(false));
        assert_eq!(parse_user_command("/zrponytail band on"), ParsedCommand::BandSet(true));
        assert_eq!(parse_user_command("stop ponytail!"), ParsedCommand::Deactivate);
        assert_eq!(parse_user_command("Normal Mode."), ParsedCommand::Deactivate);
        // Must NOT trigger inside normal coding requests or one-shot skills:
        assert_eq!(parse_user_command("add a normal mode toggle to settings"), ParsedCommand::None);
        assert_eq!(parse_user_command("/zrponytail-review uncommitted"), ParsedCommand::None);
        assert_eq!(parse_user_command("/zrponytail-audit"), ParsedCommand::None);
    }

    #[test]
    fn filter_skill_keeps_only_active_mode_rows() {
        let sample = "---\nname: zrponytail\n---\n\n# ZR Ponytail\n\n- Rule bullet: keep verbatim\n\n| Level | Behavior |\n|---|---|\n| **lite** | Lite row |\n| **full** | Full row |\n| **ultra** | Ultra row |\n- lite: \"short\"\n- ultra: \"push back\"\n";
        let out = filter_skill_body_for_mode(sample, "ultra");
        assert!(!out.contains("name: zrponytail"));
        assert!(out.contains("Rule bullet: keep verbatim"));
        assert!(out.contains("| **ultra** | Ultra row |"));
        assert!(!out.contains("| **lite** |"));
        assert!(!out.contains("| **full** |"));
        assert!(out.contains("- ultra: \"push back\""));
        assert!(!out.contains("- lite: \"short\""));
    }

    #[test]
    fn symbol_extractor_covers_js_rs_py_go_jvm() {
        assert_eq!(
            extract_symbols("js", "export async function loginUser() {}\nexport { foo as bar, type Baz }\n"),
            vec!["loginUser", "bar", "Baz"]
        );
        assert_eq!(
            extract_symbols("rs", "pub fn build_map() {}\npub struct Config {}\nfn private() {}\n"),
            vec!["build_map", "Config"]
        );
        assert_eq!(
            extract_symbols("py", "def parse_csv():\n    pass\ndef _hidden():\n    pass\nclass Engine:\n    pass\n"),
            vec!["parse_csv", "Engine"]
        );
        assert_eq!(
            extract_symbols("go", "func (s *Srv) Handle() {}\nfunc helper() {}\ntype Client struct{}\n"),
            vec!["Handle", "Client"]
        );
        assert_eq!(
            extract_symbols("jvm", "public final class ZrAndroidBridge {\n"),
            vec!["ZrAndroidBridge"]
        );
    }

    #[test]
    fn test_command_detector() {
        assert!(is_test_command("{\"CommandLine\":\"cargo test --release\"}"));
        assert!(is_test_command("{\"CommandLine\":\"pytest tests/\"}"));
        assert!(!is_test_command("{\"CommandLine\":\"ls -la\"}"));
    }

    #[test]
    fn token_extractor_parses_transcript_lines() {
        let line = "{\"type\":\"PLANNER_RESPONSE\",\"input_tokens\":42206,\"cache_read_tokens\":12000,\"output_tokens\":756}";
        assert_eq!(extract_json_u64_field(line, "\"input_tokens\""), 42206);
        assert_eq!(extract_json_u64_field(line, "\"cache_read_tokens\""), 12000);
        assert_eq!(extract_json_u64_field(line, "\"output_tokens\""), 756);
    }
}
