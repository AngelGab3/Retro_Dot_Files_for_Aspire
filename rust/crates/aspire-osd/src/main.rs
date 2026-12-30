use aspire_core::paths;
use aspire_core::util;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

fn progress_bar(pct: i32) -> String {
    let p = pct.clamp(0, 100);
    let filled = ((p + 5) / 10) as usize;
    let empty = 10usize.saturating_sub(filled);
    format!("[{}{}] {:>3}%", "█".repeat(filled), "░".repeat(empty), p)
}

fn get_volume_pct() -> i32 {
    if util::command_exists("wpctl") {
        if let Some(out) = util::run_output("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]) {
            // e.g. "Volume: 0.45" or "Volume: 0.45 [MUTED]"
            for tok in out.split_whitespace() {
                if let Ok(v) = tok.parse::<f32>() {
                    return (v * 100.0 + 0.5) as i32;
                }
            }
        }
    }
    if let Some(out) = util::run_output("pactl", &["get-sink-volume", "@DEFAULT_SINK@"]) {
        for tok in out.split_whitespace() {
            if let Some(num) = tok.strip_suffix('%') {
                if let Ok(v) = num.parse::<i32>() {
                    return v;
                }
            }
        }
    }
    0
}

fn is_muted() -> bool {
    if util::command_exists("wpctl") {
        if let Some(out) = util::run_output("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]) {
            return out.contains("MUTED");
        }
    }
    if let Some(out) = util::run_output("pactl", &["get-sink-mute", "@DEFAULT_SINK@"]) {
        return out.to_ascii_lowercase().contains("yes");
    }
    false
}

fn get_brightness_pct() -> i32 {
    if let Some(out) = util::run_output("brightnessctl", &["-m"]) {
        let parts: Vec<&str> = out.split(',').collect();
        if let Some(raw) = parts.get(3) {
            if let Ok(v) = raw.trim_end_matches('%').parse::<i32>() {
                return v;
            }
        }
    }
    0
}

fn vol_icon(pct: i32, muted: bool) -> &'static str {
    if muted || pct <= 0 {
        "audio-volume-muted-symbolic"
    } else if pct < 35 {
        "audio-volume-low-symbolic"
    } else if pct < 70 {
        "audio-volume-medium-symbolic"
    } else {
        "audio-volume-high-symbolic"
    }
}

fn sync_zathura() {
    let exe = paths::bin_dir().join("aspire-theme");
    if exe.is_file() {
        let _ = util::run_quiet(&exe.to_string_lossy(), &["sync-zathura"]);
    }
}

fn reading_json(active: bool) -> String {
    if active {
        serde_json::json!({
            "text": "󰂺",
            "tooltip": "Modo Lectura activo (3600K + papel e-ink en Zathura) — clic para desactivar",
            "class": "active"
        })
        .to_string()
    } else {
        serde_json::json!({
            "text": "󰈈",
            "tooltip": "Modo Lectura apagado — clic para activar (3600K + papel e-ink)",
            "class": "idle"
        })
        .to_string()
    }
}

fn cmd_reading_toggle() {
    let marker = paths::reading_marker_file();
    if util::is_reading_mode_active() {
        let _ = util::run_quiet("pkill", &["-x", "gammastep"]);
        let _ = fs::remove_file(&marker);
        sync_zathura();
        util::notify_osd("Modo Lectura: OFF", "Temperatura normal restaurada.", None, Some("display-brightness-symbolic"));
    } else {
        let _ = paths::write_atomic(&marker, "1\n");
        util::spawn_detached("gammastep", &["-O", "3600"]);
        sync_zathura();
        util::notify_osd("Modo Lectura: ON", "Filtro cálido 3600K + papel e-ink.", None, Some("night-light-symbolic"));
    }
}

fn cmd_reading_watch() {
    let mut last = String::new();
    let stdout = io::stdout();
    loop {
        let line = reading_json(util::is_reading_mode_active());
        if line != last {
            let mut out = stdout.lock();
            if writeln!(out, "{line}").is_err() || out.flush().is_err() {
                break;
            }
            last = line;
        }
        thread::sleep(Duration::from_millis(600));
    }
}

fn main() {
    let action = env::args().nth(1).unwrap_or_default();
    match action.as_str() {
        "vol-up" => {
            if util::command_exists("wpctl") {
                util::run_quiet("wpctl", &["set-volume", "-l", "1.0", "@DEFAULT_AUDIO_SINK@", "5%+"]);
            } else {
                util::run_quiet("pactl", &["set-sink-volume", "@DEFAULT_SINK@", "+5%"]);
            }
            let pct = get_volume_pct();
            let muted = is_muted();
            util::notify_osd("Volumen", &progress_bar(pct), Some(pct), Some(vol_icon(pct, muted)));
        }
        "vol-down" => {
            if util::command_exists("wpctl") {
                util::run_quiet("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", "5%-"]);
            } else {
                util::run_quiet("pactl", &["set-sink-volume", "@DEFAULT_SINK@", "-5%"]);
            }
            let pct = get_volume_pct();
            let muted = is_muted();
            util::notify_osd("Volumen", &progress_bar(pct), Some(pct), Some(vol_icon(pct, muted)));
        }
        "vol-mute" => {
            if util::command_exists("wpctl") {
                util::run_quiet("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]);
            } else {
                util::run_quiet("pactl", &["set-sink-mute", "@DEFAULT_SINK@", "toggle"]);
            }
            if is_muted() {
                util::notify_osd("Volumen", "Silenciado", Some(0), Some("audio-volume-muted-symbolic"));
            } else {
                let pct = get_volume_pct();
                util::notify_osd("Volumen", &progress_bar(pct), Some(pct), Some(vol_icon(pct, false)));
            }
        }
        "mic-mute" => {
            if util::command_exists("wpctl") {
                util::run_quiet("wpctl", &["set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"]);
                let muted = util::run_output("wpctl", &["get-volume", "@DEFAULT_AUDIO_SOURCE@"])
                    .map(|s| s.contains("MUTED"))
                    .unwrap_or(false);
                if muted {
                    util::notify_osd("Micrófono", "Silenciado", Some(0), Some("microphone-sensitivity-muted-symbolic"));
                } else {
                    util::notify_osd("Micrófono", "Activo", Some(100), Some("microphone-sensitivity-high-symbolic"));
                }
            }
        }
        "bright-up" => {
            util::run_quiet("brightnessctl", &["-q", "set", "+5%"]);
            let pct = get_brightness_pct();
            util::notify_osd("Brillo", &progress_bar(pct), Some(pct), Some("display-brightness-symbolic"));
        }
        "bright-down" => {
            util::run_quiet("brightnessctl", &["-q", "set", "5%-"]);
            let pct = get_brightness_pct();
            util::notify_osd("Brillo", &progress_bar(pct), Some(pct), Some("display-brightness-symbolic"));
        }
        "reading-toggle" => cmd_reading_toggle(),
        "reading-status" => println!("{}", reading_json(util::is_reading_mode_active())),
        "reading-watch" => cmd_reading_watch(),
        "-h" | "--help" | "help" => {
            eprintln!("Uso: aspire-osd {{vol-up|vol-down|vol-mute|mic-mute|bright-up|bright-down|reading-toggle|reading-status|reading-watch}}");
        }
        _ => {
            eprintln!("Uso: aspire-osd {{vol-up|vol-down|vol-mute|mic-mute|bright-up|bright-down|reading-toggle|reading-status|reading-watch}}");
            std::process::exit(1);
        }
    }
}
