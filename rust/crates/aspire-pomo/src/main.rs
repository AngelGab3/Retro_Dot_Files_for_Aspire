use aspire_core::paths;
use aspire_core::util;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const WORK_SEC: i64 = 25 * 60;
const BREAK_SEC: i64 = 5 * 60;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct State {
    mode: String,
    running: bool,
    remaining: i64,
    end_ts: i64,
    #[serde(default)]
    focus_active: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mode: "work".into(),
            running: false,
            remaining: WORK_SEC,
            end_ts: 0,
            focus_active: false,
        }
    }
}

fn now_sec() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn load_state() -> State {
    fs::read_to_string(paths::pomodoro_state_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_state(s: &State) {
    if let Ok(raw) = serde_json::to_string(s) {
        let _ = paths::write_atomic(&paths::pomodoro_state_file(), &raw);
    }
}

fn tick(mut s: State, allow_notify: bool) -> (State, bool) {
    if !s.running {
        return (s, false);
    }
    let now = now_sec();
    let rem = s.end_ts - now;
    if rem <= 0 {
        if s.mode == "work" {
            if allow_notify {
                util::notify("Sesión completa", "¡25 minutos cumplidos! Descanso de 5 min.");
            }
            s.mode = "break".into();
            s.running = true;
            s.remaining = BREAK_SEC;
            s.end_ts = now + BREAK_SEC;
        } else {
            if allow_notify {
                util::notify("Descanso terminado", "Listo para la siguiente sesión de 25 min.");
            }
            s.mode = "work".into();
            s.running = false;
            s.remaining = WORK_SEC;
            s.end_ts = 0;
            s.focus_active = false;
            if allow_notify && util::command_exists("swaync-client") {
                let _ = util::run_quiet("swaync-client", &["-df"]);
            }
        }
        save_state(&s);
        (s, true)
    } else {
        let changed = s.remaining != rem;
        s.remaining = rem;
        (s, changed)
    }
}

fn fmt_time(sec: i64) -> String {
    let s = sec.max(0);
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn render_json(s: &State) -> String {
    let t = fmt_time(s.remaining);
    let (text, tooltip, class) = if !s.running && s.mode == "work" && s.remaining == WORK_SEC {
        (
            format!("󱎫 {t}"),
            "Pomodoro en reposo · Clic izq: iniciar · Clic der: reiniciar",
            "idle",
        )
    } else if s.running && s.mode == "work" {
        if s.focus_active {
            (
                format!("󰂛 {t}"),
                "Focus Mode activo (DND) · Clic izq: pausar",
                "focus",
            )
        } else {
            (
                format!("󰔟 {t}"),
                "Sesión de enfoque · Clic izq: pausar",
                "work",
            )
        }
    } else if s.running && s.mode == "break" {
        (
            format!("󰅶 {t}"),
            "Descanso corto · Clic izq: pausar",
            "break",
        )
    } else {
        (
            format!("󰏤 {t}"),
            "En pausa · Clic izq: reanudar · Clic der: reiniciar",
            "paused",
        )
    };
    serde_json::json!({
        "text": text,
        "tooltip": tooltip,
        "class": class
    })
    .to_string()
}

fn cmd_status() {
    let (s, _) = tick(load_state(), true);
    println!("{}", render_json(&s));
}

fn cmd_watch() {
    let mut last_line = String::new();
    let stdout = io::stdout();
    loop {
        let (s, _) = tick(load_state(), true);
        let line = render_json(&s);
        if line != last_line {
            let mut out = stdout.lock();
            if writeln!(out, "{line}").is_err() || out.flush().is_err() {
                // Waybar closed the pipe; exit cleanly
                break;
            }
            last_line = line;
        }
        // Check state file frequently while idle with zero subprocess spawns
        let sleep_ms = if s.running { 350 } else { 450 };
        thread::sleep(Duration::from_millis(sleep_ms));
    }
}

fn cmd_toggle() {
    let (mut s, _) = tick(load_state(), false);
    if s.running {
        s.remaining = (s.end_ts - now_sec()).max(1);
        s.running = false;
        s.end_ts = 0;
    } else {
        s.running = true;
        s.end_ts = now_sec() + s.remaining.max(1);
    }
    save_state(&s);
}

fn cmd_start() {
    let (mut s, _) = tick(load_state(), false);
    if !s.running {
        s.running = true;
        s.end_ts = now_sec() + s.remaining.max(1);
        save_state(&s);
    }
}

fn cmd_pause() {
    let (mut s, _) = tick(load_state(), false);
    if s.running {
        s.remaining = (s.end_ts - now_sec()).max(1);
        s.running = false;
        s.end_ts = 0;
        save_state(&s);
    }
}

fn cmd_reset() {
    let s = State::default();
    save_state(&s);
    if util::command_exists("swaync-client") {
        let _ = util::run_quiet("swaync-client", &["-df"]);
    }
}

fn cmd_focus_toggle() {
    let (mut s, _) = tick(load_state(), false);
    if s.focus_active {
        s.focus_active = false;
        if s.running {
            s.remaining = (s.end_ts - now_sec()).max(1);
            s.running = false;
            s.end_ts = 0;
        }
        save_state(&s);
        if util::command_exists("swaync-client") {
            let _ = util::run_quiet("swaync-client", &["-df"]);
        } else {
            let _ = util::run_quiet("makoctl", &["mode", "-r", "dnd"]);
        }
        util::notify("Focus Mode: OFF", "Notificaciones activadas y sesión en pausa.");
    } else {
        s.focus_active = true;
        if !s.running {
            s.running = true;
            s.end_ts = now_sec() + s.remaining.max(1);
        }
        save_state(&s);
        util::notify("Focus Mode: ON", "No Molestar activo — ¡Buena sesión!");
        thread::sleep(Duration::from_millis(220));
        if util::command_exists("swaync-client") {
            let _ = util::run_quiet("swaync-client", &["-dn"]);
        } else {
            let _ = util::run_quiet("makoctl", &["mode", "-a", "dnd"]);
        }
    }
}

fn main() {
    let action = env::args().nth(1).unwrap_or_else(|| "status".into());
    match action.as_str() {
        "status" => cmd_status(),
        "watch" => cmd_watch(),
        "toggle" => cmd_toggle(),
        "start" => cmd_start(),
        "pause" => cmd_pause(),
        "reset" => cmd_reset(),
        "focus-toggle" => cmd_focus_toggle(),
        "-h" | "--help" | "help" => {
            eprintln!("Uso: aspire-pomo {{watch|status|toggle|start|pause|reset|focus-toggle}}");
        }
        other => {
            eprintln!("Acción desconocida: {other}");
            std::process::exit(1);
        }
    }
}
