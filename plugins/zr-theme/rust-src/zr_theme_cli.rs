// zr_theme_cli.rs - Pure-std Rust CLI for ZR Theme (Desktop & Android)
// Copyright 2026 zamallrock - Apache License 2.0
// Commands: list | verify | install [--dir <path>] | status [--dir <path>] | uninstall [--dir <path>]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

fn default_install_dir() -> PathBuf {
    let home = env::var("HOME")
        .or_else(|_| env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".gemini")
        .join("config")
        .join("plugins")
        .join("zr-theme")
}

fn source_root() -> PathBuf {
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("plugin.json").is_file() && cwd.join("themes").is_dir() {
        return cwd;
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(p1) = exe.parent() {
            if p1.join("plugin.json").is_file() {
                return p1.to_path_buf();
            }
            if let Some(p2) = p1.parent() {
                if p2.join("plugin.json").is_file() {
                    return p2.to_path_buf();
                }
            }
        }
    }
    cwd
}

fn extract_all_strs(raw: &str, key: &str) -> Vec<String> {
    let mut results = Vec::new();
    let needle = format!("\"{}\"", key);
    let mut from = 0;
    while let Some(rel) = raw[from..].find(&needle) {
        let idx = from + rel + needle.len();
        let rest = raw[idx..].trim_start();
        if let Some(after) = rest.strip_prefix(':') {
            let v = after.trim_start();
            if let Some(stripped) = v.strip_prefix('"') {
                let mut out = String::new();
                let mut chars = stripped.chars();
                while let Some(c) = chars.next() {
                    if c == '\\' {
                        if let Some(e) = chars.next() {
                            match e {
                                'n' => out.push('\n'),
                                'r' => out.push('\r'),
                                't' => out.push('\t'),
                                other => out.push(other),
                            }
                        }
                    } else if c == '"' {
                        results.push(out);
                        break;
                    } else {
                        out.push(c);
                    }
                }
                let consumed = stripped.len() - chars.as_str().len();
                from = (raw.len() - stripped.len()) + consumed;
                continue;
            }
        }
        from = idx;
    }
    results
}

fn extract_str(raw: &str, key: &str) -> Option<String> {
    extract_all_strs(raw, key).into_iter().next()
}

fn parse_hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.trim().strip_prefix('#')?;
    if !h.is_ascii() {
        return None;
    }
    if h.len() == 6 || h.len() == 8 {
        let r = u8::from_str_radix(&h[0..2], 16).ok()?;
        let g = u8::from_str_radix(&h[2..4], 16).ok()?;
        let b = u8::from_str_radix(&h[4..6], 16).ok()?;
        if h.len() == 8 {
            let _a = u8::from_str_radix(&h[6..8], 16).ok()?;
        }
        Some((r, g, b))
    } else if h.len() == 3 {
        let r = u8::from_str_radix(&h[0..1], 16).ok()? * 17;
        let g = u8::from_str_radix(&h[1..2], 16).ok()? * 17;
        let b = u8::from_str_radix(&h[2..3], 16).ok()? * 17;
        Some((r, g, b))
    } else {
        None
    }
}

fn rel_luminance(rgb: (u8, u8, u8)) -> f64 {
    fn lin(c: u8) -> f64 {
        let v = (c as f64) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * lin(rgb.0) + 0.7152 * lin(rgb.1) + 0.0722 * lin(rgb.2)
}

fn contrast_ratio(c1: &str, c2: &str) -> Option<f64> {
    let l1 = rel_luminance(parse_hex_rgb(c1)?);
    let l2 = rel_luminance(parse_hex_rgb(c2)?);
    let hi = if l1 > l2 { l1 } else { l2 };
    let lo = if l1 > l2 { l2 } else { l1 };
    Some((hi + 0.05) / (lo + 0.05))
}

fn theme_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(root.join("themes")) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

fn cmd_list(root: &Path) {
    let files = theme_files(root);
    if files.is_empty() {
        eprintln!("No theme files found in {}", root.join("themes").display());
        process::exit(1);
    }
    println!("ZR Theme presets ({}):", files.len());
    for f in files {
        let raw = match fs::read_to_string(&f) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("  - error reading {}: {}", f.display(), e);
                continue;
            }
        };
        let id = extract_str(&raw, "id").unwrap_or_else(|| "unknown".into());
        let label = extract_str(&raw, "label").unwrap_or_else(|| id.clone());
        let mode = extract_str(&raw, "mode").unwrap_or_else(|| "dark".into());
        let wp = extract_str(&raw, "src").unwrap_or_else(|| "solid".into());
        println!("  - {:12} | {:14} | {:5} | wallpaper: {}", id, label, mode, wp);
    }
}

fn is_safe_rel_asset(root: &Path, rel: &str) -> Option<PathBuf> {
    let p = Path::new(rel);
    if rel.is_empty() || p.is_absolute() || rel.contains("..") || rel.contains('\\') {
        return None;
    }
    let joined = root.join(p);
    let canon_root = fs::canonicalize(root).ok()?;
    let canon_asset = fs::canonicalize(&joined).ok()?;
    if canon_asset.starts_with(&canon_root) {
        Some(canon_asset)
    } else {
        None
    }
}

fn cmd_verify(root: &Path) -> bool {
    let mut all_ok = true;
    let manifest_path = root.join("plugin.json");
    match fs::read_to_string(&manifest_path) {
        Ok(mraw) => {
            if let Some(logo) = extract_str(&mraw, "logo") {
                if is_safe_rel_asset(root, &logo).is_none() {
                    eprintln!("FAIL [plugin.json] logo missing or outside root: {}", logo);
                    all_ok = false;
                }
            }
        }
        Err(e) => {
            eprintln!("FAIL: {}: {}", manifest_path.display(), e);
            all_ok = false;
        }
    }

    let files = theme_files(root);
    if files.is_empty() {
        eprintln!("FAIL: no themes/*.json found in {}", root.display());
        return false;
    }
    for f in files {
        let meta = match fs::metadata(&f) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("FAIL: {}: {}", f.display(), e);
                all_ok = false;
                continue;
            }
        };
        if meta.len() > 65536 {
            eprintln!("FAIL: {} exceeds 64 KiB Antigravity limit ({} B)", f.display(), meta.len());
            all_ok = false;
        }
        let raw = match fs::read_to_string(&f) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("FAIL: cannot read {}: {}", f.display(), e);
                all_ok = false;
                continue;
            }
        };
        let label = extract_str(&raw, "label").unwrap_or_else(|| f.display().to_string());
        let bg = extract_str(&raw, "background").unwrap_or_default();
        let fg = extract_str(&raw, "foreground").unwrap_or_default();
        let sidebar = extract_str(&raw, "sidebar").unwrap_or_else(|| bg.clone());
        let card = extract_str(&raw, "card").unwrap_or_else(|| bg.clone());
        let card_strong = extract_str(&raw, "cardStrong").unwrap_or_else(|| card.clone());
        let primary = extract_str(&raw, "primary").unwrap_or_default();
        let primary_fg = extract_str(&raw, "primaryForeground").unwrap_or_default();
        let code_fg = extract_str(&raw, "codeForeground").unwrap_or_default();
        let link = extract_str(&raw, "link").unwrap_or_default();
        let success = extract_str(&raw, "success").unwrap_or_default();
        let warning = extract_str(&raw, "warning").unwrap_or_default();
        let error = extract_str(&raw, "error").unwrap_or_default();
        let border_strong = extract_str(&raw, "borderStrong").unwrap_or_default();

        // primary (#9333EA) is designated for solid button fills with white text (5.38:1);
        // use link/borderStrong for text or outlines on dark cardStrong surfaces.
        let checks = [
            ("fg/bg", &fg, &bg, 4.5),
            ("fg/card", &fg, &card, 4.5),
            ("fg/cardStrong", &fg, &card_strong, 4.5),
            ("fg/sidebar", &fg, &sidebar, 4.5),
            ("primaryFg/primary", &primary_fg, &primary, 4.5),
            ("primary/card", &primary, &card, 3.0),
            ("codeFg/card", &code_fg, &card, 4.5),
            ("link/bg", &link, &bg, 4.5),
            ("link/card", &link, &card, 4.5),
            ("success/card", &success, &card, 4.5),
            ("warning/card", &warning, &card, 4.5),
            ("error/card", &error, &card, 4.5),
            ("borderStrong/card", &border_strong, &card, 3.0),
            ("borderStrong/cardStrong", &border_strong, &card_strong, 3.0),
        ];

        let mut theme_ok = true;
        for (name, a, b, min_r) in checks {
            match contrast_ratio(a, b) {
                Some(r) if r >= min_r => {}
                Some(r) => {
                    eprintln!("FAIL [{}] {}: {:.2}:1 < {:.1}:1 ({} on {})", label, name, r, min_r, a, b);
                    theme_ok = false;
                }
                None => {
                    eprintln!("FAIL [{}] {}: invalid hex ({} / {})", label, name, a, b);
                    theme_ok = false;
                }
            }
        }

        for src in extract_all_strs(&raw, "src") {
            match is_safe_rel_asset(root, &src) {
                Some(wp_path) => match fs::metadata(&wp_path) {
                    Ok(wm) => {
                        let limit = if src.ends_with(".svg") { 524_288 } else { 4_194_304 };
                        if wm.len() > limit {
                            eprintln!("FAIL [{}] wallpaper {} exceeds size limit", label, src);
                            theme_ok = false;
                        }
                    }
                    Err(_) => {
                        eprintln!("FAIL [{}] wallpaper missing: {}", label, wp_path.display());
                        theme_ok = false;
                    }
                },
                None => {
                    eprintln!("FAIL [{}] wallpaper missing or unsafe path: {}", label, src);
                    theme_ok = false;
                }
            }
        }

        if theme_ok {
            let r_body = contrast_ratio(&fg, &bg).unwrap_or(0.0);
            let r_btn = contrast_ratio(&primary_fg, &primary).unwrap_or(0.0);
            let r_bdr = contrast_ratio(&border_strong, &card).unwrap_or(0.0);
            println!("PASS [{}] body {:.1}:1 | button {:.1}:1 | border {:.2}:1", label, r_body, r_btn, r_bdr);
        } else {
            all_ok = false;
        }
    }
    all_ok
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ft = entry.file_type()?;
        if ft.is_symlink() {
            continue;
        }
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if ft.is_dir() {
            copy_dir_recursive(&p, &target)?;
        } else if ft.is_file() {
            fs::copy(&p, &target)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(meta) = fs::metadata(&p) {
                    let _ = fs::set_permissions(&target, fs::Permissions::from_mode(meta.permissions().mode()));
                }
            }
        }
    }
    Ok(())
}

fn cmd_install(root: &Path, target: &Path) {
    if !cmd_verify(root) {
        eprintln!("Aborting install because verification failed.");
        process::exit(1);
    }
    if let Ok(canon_root) = fs::canonicalize(root) {
        if target.exists() {
            if let Ok(canon_target) = fs::canonicalize(target) {
                if canon_root == canon_target || canon_target.starts_with(&canon_root) {
                    eprintln!("Refusing to install into source directory: {}", target.display());
                    process::exit(1);
                }
            }
        }
    }
    if let Err(e) = fs::create_dir_all(target) {
        eprintln!("Failed to create {}: {}", target.display(), e);
        process::exit(1);
    }
    for file in ["plugin.json", "hooks.json", "LICENSE", "NOTICE"] {
        let s = root.join(file);
        if s.is_file() {
            if let Err(e) = fs::copy(&s, target.join(file)) {
                eprintln!("Failed to copy {}: {}", file, e);
                process::exit(1);
            }
        }
    }
    for dir in ["themes", "assets", "bin"] {
        let s = root.join(dir);
        if s.is_dir() {
            if let Err(e) = copy_dir_recursive(&s, &target.join(dir)) {
                eprintln!("Failed to copy {}/: {}", dir, e);
                process::exit(1);
            }
        }
    }
    println!("Installed ZR Theme plugin to {}", target.display());
    println!("Default is OFF. Open Settings > Appearance > Preset to apply a theme.");
}

fn cmd_status(target: &Path) {
    let manifest = target.join("plugin.json");
    if !manifest.is_file() {
        println!("Status: not installed ({})", target.display());
        return;
    }
    let count = theme_files(target).len();
    println!("Status: installed ({})", target.display());
    println!("Presets available: {}", count);
}

fn is_safe_uninstall_target(target: &Path) -> bool {
    let manifest = target.join("plugin.json");
    if !manifest.is_file() {
        return false;
    }
    if let Ok(canon) = fs::canonicalize(target) {
        if canon.parent().is_none() {
            return false;
        }
        if let Ok(home) = env::var("HOME").or_else(|_| env::var("USERPROFILE")) {
            if let Ok(chome) = fs::canonicalize(home) {
                if canon == chome {
                    return false;
                }
            }
        }
    }
    fs::read_to_string(&manifest)
        .ok()
        .and_then(|raw| extract_str(&raw, "name"))
        .as_deref()
        == Some("zr-theme")
}

fn cmd_uninstall(target: &Path) {
    if !target.exists() {
        println!("ZR Theme is not installed at {}", target.display());
        return;
    }
    if !is_safe_uninstall_target(target) {
        eprintln!(
            "Refusing to remove {}: not a verified zr-theme plugin directory (missing plugin.json with name \"zr-theme\")",
            target.display()
        );
        process::exit(1);
    }
    if let Err(e) = fs::remove_dir_all(target) {
        eprintln!("Failed to remove {}: {}", target.display(), e);
        process::exit(1);
    }
    println!("Removed ZR Theme from {}", target.display());
}

fn parse_target_dir(args: &[String]) -> Result<Option<PathBuf>, String> {
    let mut target: Option<PathBuf> = None;
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--dir" {
            match args.get(i + 1) {
                Some(v) if !v.is_empty() && !v.starts_with('-') => {
                    target = Some(PathBuf::from(v));
                    i += 2;
                }
                _ => return Err("Missing value for --dir".to_string()),
            }
        } else if let Some(v) = args[i].strip_prefix("--dir=") {
            if v.is_empty() {
                return Err("Empty value for --dir=".to_string());
            }
            target = Some(PathBuf::from(v));
            i += 1;
        } else {
            return Err(format!("Unknown option: {}", args[i]));
        }
    }
    Ok(target)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");
    let explicit_dir = match parse_target_dir(&args[1..]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(2);
        }
    };
    let root = explicit_dir.clone().unwrap_or_else(source_root);
    let target = explicit_dir.unwrap_or_else(default_install_dir);

    match cmd {
        "list" => cmd_list(&root),
        "verify" => {
            if !cmd_verify(&root) {
                process::exit(1);
            }
        }
        "install" => cmd_install(&source_root(), &target),
        "status" => cmd_status(&target),
        "uninstall" => cmd_uninstall(&target),
        "--version" | "-v" => println!("zr-theme 1.0.13"),
        _ => {
            println!("zr-theme 1.0.13 (Apache-2.0)");
            println!("Usage: zr-theme <list|verify|install|status|uninstall> [--dir <plugin-dir>]");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wcag_contrast_math_and_safety_guards() {
        let bw = contrast_ratio("#000000", "#FFFFFF").unwrap();
        assert!((bw - 21.0).abs() < 0.01);
        let zr_btn = contrast_ratio("#FFFFFF", "#9333EA").unwrap();
        assert!(zr_btn >= 5.3 && zr_btn <= 5.5);
        let titanium_primary_on_card = contrast_ratio("#9333EA", "#1B1E28").unwrap();
        assert!(titanium_primary_on_card >= 3.0);
        let fail_pair = contrast_ratio("#FFFFFF", "#F5C451").unwrap();
        assert!(fail_pair < 2.0);
        // Non-ASCII UTF-8 hex must return None without panicking
        assert_eq!(parse_hex_rgb("#ééé"), None);
        assert_eq!(parse_hex_rgb("#FFFFFFZZ"), None);
        assert_eq!(parse_hex_rgb("#FFFFFF80"), Some((255, 255, 255)));
        // Missing --dir value must error instead of falling back to default
        assert!(parse_target_dir(&["uninstall".into(), "--dir".into()]).is_err());
        assert_eq!(
            parse_target_dir(&["install".into(), "--dir=/tmp/x".into()]).unwrap(),
            Some(PathBuf::from("/tmp/x"))
        );
    }
}
