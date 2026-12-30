use aspire_core::paths;
use aspire_core::util;
use image::imageops::FilterType;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn list_wallpapers() -> Vec<PathBuf> {
    let dir = paths::wallpapers_dir();
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(&dir) else {
        return out;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp") {
            out.push(p);
        }
    }
    out.sort();
    out
}

fn read_last() -> Option<PathBuf> {
    let raw = fs::read_to_string(paths::last_wallpaper_file()).ok()?;
    let p = PathBuf::from(raw.trim());
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

fn ensure_thumb(wp: &Path) -> Option<PathBuf> {
    let fname = wp.file_name()?.to_str()?;
    let thumb_dir = paths::thumbs_dir();
    let _ = fs::create_dir_all(&thumb_dir);
    let stem = fname.rsplit_once('.').map(|(s, _)| s).unwrap_or(fname);
    let thumb = thumb_dir.join(format!("{stem}.png"));

    let needs_build = if !thumb.is_file() {
        true
    } else {
        let wp_m = fs::metadata(wp).and_then(|m| m.modified()).ok();
        let th_m = fs::metadata(&thumb).and_then(|m| m.modified()).ok();
        match (wp_m, th_m) {
            (Some(w), Some(t)) => w > t,
            _ => false,
        }
    };

    if needs_build {
        let img = image::open(wp).ok()?;
        let cropped = img.resize_to_fill(128, 128, FilterType::Triangle);
        let tmp = thumb_dir.join(format!(".{stem}.tmp.png"));
        if cropped.save(&tmp).is_ok() {
            let _ = fs::rename(&tmp, &thumb);
        }
    }
    if thumb.is_file() {
        Some(thumb)
    } else {
        None
    }
}

fn apply_wallpaper(wp: &Path, force_dynamic: bool, notify_change: bool) {
    if !wp.is_file() {
        eprintln!("Wallpaper no encontrado: {}", wp.display());
        std::process::exit(1);
    }
    let abs = fs::canonicalize(wp).unwrap_or_else(|_| wp.to_path_buf());
    let _ = paths::write_atomic(&paths::last_wallpaper_file(), &format!("{}\n", abs.display()));

    if env::var_os("SWAYSOCK").is_some() {
        let _ = util::run_quiet("pkill", &["-x", "swaybg"]);
        util::spawn_detached("swaybg", &["-i", &abs.to_string_lossy(), "-m", "fill"]);
    }

    let theme_bin = paths::bin_dir().join("aspire-theme");
    let cur_theme = fs::read_to_string(paths::current_theme_file())
        .ok()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "cozy-night".into());

    if theme_bin.is_file() {
        if force_dynamic || cur_theme == "dynamic-dark" || cur_theme == "dynamic-light" {
            let mode = if cur_theme == "dynamic-light" {
                "dynamic-light"
            } else {
                "dynamic-dark"
            };
            let _ = util::run_quiet(
                &theme_bin.to_string_lossy(),
                &["apply", mode, "--wallpaper", &abs.to_string_lossy(), "--no-wall"],
            );
            return;
        }
        // Pre-render blurred lockscreen in background so Super+Esc is instant
        util::spawn_detached(
            &theme_bin.to_string_lossy(),
            &["render-lock", &abs.to_string_lossy()],
        );
    }

    if notify_change {
        let label = abs
            .file_name()
            .and_then(|s| s.to_str())
            .map(util::pretty_wallpaper_name)
            .unwrap_or_else(|| "Wallpaper".into());
        util::notify_osd("Fondo aplicado", &label, None, Some("preferences-desktop-wallpaper"));
    }
}

fn cycle(delta: isize) {
    let walls = list_wallpapers();
    if walls.is_empty() {
        eprintln!("Sin wallpapers en {}", paths::wallpapers_dir().display());
        std::process::exit(1);
    }
    let last = read_last();
    let idx = last
        .as_ref()
        .and_then(|l| walls.iter().position(|w| w == l))
        .unwrap_or(0);
    let n = walls.len() as isize;
    let next_idx = ((idx as isize + delta).rem_euclid(n)) as usize;
    apply_wallpaper(&walls[next_idx], false, true);
}

fn cmd_current() {
    if let Some(p) = read_last() {
        apply_wallpaper(&p, false, false);
    } else {
        let walls = list_wallpapers();
        if let Some(first) = walls.first() {
            apply_wallpaper(first, false, false);
        }
    }
}

fn cmd_pick() {
    let walls = list_wallpapers();
    if walls.is_empty() {
        util::notify("Aspire Wall", "No hay wallpapers en ~/Pictures/wallpapers/");
        return;
    }

    let mut entries: Vec<(String, PathBuf)> = Vec::new();
    let mut input = String::new();
    for wp in walls {
        let fname = wp.file_name().and_then(|s| s.to_str()).unwrap_or("fondo");
        let label = util::pretty_wallpaper_name(fname);
        let thumb = ensure_thumb(&wp);
        input.push_str(&label);
        if let Some(t) = thumb {
            input.push('\0');
            input.push_str("icon\x1f");
            input.push_str(&t.to_string_lossy());
        }
        input.push('\n');
        entries.push((label, wp));
    }

    let cfg = paths::cache_dir().join("fuzzel.ini");
    let mut cmd = Command::new("fuzzel");
    cmd.args(["--dmenu", "-p", "󰸉  Fondos ▸ ", "--lines", "8", "--width", "44"]);
    if cfg.exists() {
        cmd.args(["--config", &cfg.to_string_lossy()]);
    }
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped());

    let Ok(mut child) = cmd.spawn() else {
        eprintln!("No se pudo ejecutar fuzzel.");
        return;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    let Ok(out) = child.wait_with_output() else {
        return;
    };
    if !out.status.success() {
        return;
    }
    let chosen = String::from_utf8_lossy(&out.stdout).trim().to_string();
    for (label, wp) in entries {
        if label == chosen {
            apply_wallpaper(&wp, false, true);
            break;
        }
    }
}

fn cmd_thumbs() {
    let walls = list_wallpapers();
    for wp in walls {
        if let Some(t) = ensure_thumb(&wp) {
            println!("{}", t.display());
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("next");
    match cmd {
        "next" => cycle(1),
        "prev" => cycle(-1),
        "current" => cmd_current(),
        "pick" => cmd_pick(),
        "thumbs" => cmd_thumbs(),
        "set" => {
            let Some(path) = args.get(1) else {
                eprintln!("Uso: aspire-wall set <RUTA> [--dynamic]");
                std::process::exit(1);
            };
            let force_dyn = args.iter().any(|a| a == "--dynamic");
            apply_wallpaper(Path::new(path), force_dyn, true);
        }
        "-h" | "--help" | "help" => {
            eprintln!("Uso: aspire-wall {{next|prev|current|pick|thumbs|set <RUTA> [--dynamic]}}");
        }
        other => {
            let p = PathBuf::from(other);
            if p.is_file() {
                apply_wallpaper(&p, false, true);
            } else {
                eprintln!("Subcomando o archivo desconocido: {other}");
                std::process::exit(1);
            }
        }
    }
}
