use crate::paths;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

pub fn run_quiet(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn run_output(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        None
    }
}

pub fn spawn_detached(cmd: &str, args: &[&str]) {
    let _ = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

pub fn notify(title: &str, body: &str) {
    run_quiet("notify-send", &["-a", "aspire", title, body]);
}

pub fn notify_osd(title: &str, body: &str, pct: Option<i32>, icon: Option<&str>) {
    let mut args = vec![
        "-a".to_string(),
        "aspire-osd".to_string(),
        "-h".to_string(),
        "string:x-canonical-private-synchronous:aspire-osd".to_string(),
        "-t".to_string(),
        "1400".to_string(),
    ];
    if let Some(p) = pct {
        args.push("-h".to_string());
        args.push(format!("int:value:{}", p.clamp(0, 100)));
    }
    if let Some(ic) = icon {
        args.push("-i".to_string());
        args.push(ic.to_string());
    }
    args.push(title.to_string());
    args.push(body.to_string());
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    run_quiet("notify-send", &arg_refs);
}

pub fn is_reading_mode_active() -> bool {
    if paths::reading_marker_file().exists() {
        return true;
    }
    run_quiet("pgrep", &["-x", "gammastep"])
}

/// Non-blocking reload guard using atomic lockfile creation with stale-timeout.
pub fn acquire_reload_guard() -> Option<ReloadGuard> {
    let dir = paths::cache_dir();
    let _ = fs::create_dir_all(&dir);
    let lock_path = dir.join("reload.lock");
    if let Ok(meta) = fs::metadata(&lock_path) {
        if let Ok(modified) = meta.modified() {
            if let Ok(elapsed) = modified.elapsed() {
                if elapsed.as_secs() > 8 {
                    let _ = fs::remove_file(&lock_path);
                }
            }
        }
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&lock_path)
        .ok()?;
    let _ = writeln!(file, "{}", std::process::id());
    Some(ReloadGuard(lock_path))
}

pub struct ReloadGuard(std::path::PathBuf);

impl Drop for ReloadGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn command_exists(name: &str) -> bool {
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let full = dir.join(name);
            if full.is_file() {
                return true;
            }
        }
    }
    false
}

pub fn pretty_wallpaper_name(filename: &str) -> String {
    let stem = filename
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(filename);
    let stripped = stem
        .split_once('-')
        .and_then(|(prefix, rest)| {
            if prefix.chars().all(|c| c.is_ascii_digit()) {
                Some(rest)
            } else {
                None
            }
        })
        .unwrap_or(stem);
    stripped
        .split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn json_escape(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into())
}
