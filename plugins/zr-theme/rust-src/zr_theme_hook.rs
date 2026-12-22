// zr_theme_hook.rs - Pure-std Rust lifecycle hook for ZR Theme (Antigravity ZR Android)
// Copyright 2026 zamallrock - Apache License 2.0
// Short-lived hook (zero external crates) that exits between events.
// Atomically updates robot-state.json so the ZR Typing Robot (enabled by default
// when ZR Theme is active) reflects real agent lifecycle phases without heavy DOM polling.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn plugin_root() -> PathBuf {
    if let Ok(p) = env::var("ZR_THEME_PLUGIN_DIR") {
        let trimmed = p.trim();
        if !trimmed.is_empty() {
            let cand = PathBuf::from(trimmed);
            if cand.join("plugin.json").is_file() {
                return cand;
            }
        }
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(bin_dir) = exe.parent() {
            if bin_dir.file_name().and_then(|n| n.to_str()) == Some("bin") {
                if let Some(root) = bin_dir.parent() {
                    return root.to_path_buf();
                }
            }
            return bin_dir.to_path_buf();
        }
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

fn extract_json_string(raw: &str, keys: &[&str]) -> Option<String> {
    for key in keys {
        let needle = format!("\"{}\"", key);
        let mut search_from = 0;
        while let Some(rel) = raw[search_from..].find(&needle) {
            let idx = search_from + rel + needle.len();
            let rest = raw[idx..].trim_start();
            if let Some(after_colon) = rest.strip_prefix(':') {
                let val = after_colon.trim_start();
                if let Some(stripped) = val.strip_prefix('"') {
                    let mut out = String::new();
                    let mut chars = stripped.chars();
                    while let Some(c) = chars.next() {
                        if c == '\\' {
                            if let Some(esc) = chars.next() {
                                match esc {
                                    'n' => out.push(' '),
                                    'r' => out.push(' '),
                                    't' => out.push(' '),
                                    other => out.push(other),
                                }
                            }
                        } else if c == '"' {
                            return Some(out);
                        } else {
                            out.push(c);
                        }
                    }
                }
            }
            search_from = idx;
        }
    }
    None
}

fn extract_json_u64(raw: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{}\"", key);
    let pos = raw.find(&needle)?;
    let rest = raw[pos + needle.len()..].trim_start();
    let after = rest.strip_prefix(':')?.trim_start();
    let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u64>().ok()
    }
}

fn sanitize_tool_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || *c == '.')
        .take(32)
        .collect();
    cleaned
}

fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "refusing to overwrite symlink"));
        }
    }
    let tmp = path.with_extension(format!("tmp.{}.{}", std::process::id(), now_ms()));
    let write_res = (|| -> io::Result<()> {
        let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(content.as_bytes())?;
        let _ = f.sync_all();
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

fn read_turns(state_path: &Path) -> u64 {
    fs::read_to_string(state_path)
        .ok()
        .and_then(|s| extract_json_u64(&s, "turns"))
        .unwrap_or(0)
}

fn handle_event(root: &Path, event: &str, stdin_json: &str) -> String {
    let state_path = root.join("robot-state.json");
    let prev_turns = read_turns(&state_path);
    let ts = now_ms();

    let (phase, tool, turns) = match event {
        "session-start" => ("idle", String::new(), 0),
        "pre-invocation" => ("thinking", String::new(), prev_turns.saturating_add(1)),
        "pre-tool-use" | "post-tool-use" => {
            let tname = extract_json_string(
                stdin_json,
                &["toolName", "tool_name", "tool", "name"],
            )
            .map(|s| sanitize_tool_name(&s))
            .unwrap_or_default();
            ("tool", tname, prev_turns.max(1))
        }
        "stop" => (if prev_turns > 0 { "done" } else { "idle" }, String::new(), prev_turns),
        _ => ("idle", String::new(), prev_turns),
    };

    let payload = format!(
        "{{\"phase\":\"{}\",\"tool\":\"{}\",\"turns\":{},\"updatedAtMs\":{}}}\n",
        phase,
        json_escape(&tool),
        turns,
        ts
    );
    if let Err(e) = write_atomic(&state_path, &payload) {
        eprintln!("zr-theme-hook: failed to write {}: {}", state_path.display(), e);
    }
    "{}".to_string()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let event = match args.get(1) {
        Some(s) if !s.is_empty() => s.as_str(),
        _ => {
            eprintln!("Usage: zr-theme-hook <session-start|pre-invocation|pre-tool-use|post-tool-use|stop|--version>");
            std::process::exit(2);
        }
    };
    if event == "--version" || event == "-v" {
        println!("zr-theme-hook 1.0.13");
        return;
    }

    let mut raw_bytes = Vec::new();
    let _ = io::stdin().take(262_144).read_to_end(&mut raw_bytes);
    let stdin_buf = String::from_utf8_lossy(&raw_bytes);
    let root = plugin_root();
    let out = handle_event(&root, event, &stdin_buf);
    println!("{}", out);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let p = env::temp_dir().join(format!("zr_theme_hook_test_{}_{}", name, now_ms()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn lifecycle_transitions_and_atomic_write() {
        let dir = temp_dir("lifecycle");
        assert_eq!(handle_event(&dir, "session-start", "{}"), "{}");
        let s1 = fs::read_to_string(dir.join("robot-state.json")).unwrap();
        assert!(s1.contains("\"phase\":\"idle\""));
        assert!(s1.contains("\"turns\":0"));

        handle_event(&dir, "pre-invocation", "{\"prompt\":\"test\"}");
        let s2 = fs::read_to_string(dir.join("robot-state.json")).unwrap();
        assert!(s2.contains("\"phase\":\"thinking\""));
        assert!(s2.contains("\"turns\":1"));

        handle_event(&dir, "post-tool-use", "{\"toolName\":\"run_command\"}");
        let s3 = fs::read_to_string(dir.join("robot-state.json")).unwrap();
        assert!(s3.contains("\"phase\":\"tool\""));
        assert!(s3.contains("\"tool\":\"run_command\""));
        assert!(s3.contains("\"turns\":1"));

        handle_event(&dir, "stop", "{}");
        let s4 = fs::read_to_string(dir.join("robot-state.json")).unwrap();
        assert!(s4.contains("\"phase\":\"done\""));
        assert!(s4.contains("\"turns\":1"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sanitizes_tool_name_and_handles_corrupt_input() {
        let dir = temp_dir("sanitize");
        handle_event(&dir, "post-tool-use", "{\"tool_name\":\"bash; rm -rf /\"}");
        let s = fs::read_to_string(dir.join("robot-state.json")).unwrap();
        assert!(s.contains("\"tool\":\"bashrm-rf\""));
        handle_event(&dir, "post-tool-use", "not valid json");
        let s2 = fs::read_to_string(dir.join("robot-state.json")).unwrap();
        assert!(s2.contains("\"phase\":\"tool\""));
        let _ = fs::remove_dir_all(&dir);
    }
}
