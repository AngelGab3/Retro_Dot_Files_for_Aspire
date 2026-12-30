use aspire_core::paths;
use aspire_core::util;
use std::fs;
use std::path::Path;
use std::process::Command;

fn ok(msg: &str) {
    println!("  [OK]   {msg}");
}

fn warn(msg: &str) {
    println!("  [WARN] {msg}");
}

fn read_meminfo() -> (f64, f64) {
    let raw = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mut total_kb = 0.0f64;
    let mut avail_kb = 0.0f64;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = rest.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kb = rest.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        }
    }
    let used_mb = (total_kb - avail_kb) / 1024.0;
    let total_mb = total_kb / 1024.0;
    (used_mb, total_mb)
}

fn proc_rss_mb(name: &str) -> Option<f64> {
    let out = util::run_output("pgrep", &["-x", name])?;
    let mut total_kb = 0f64;
    let mut found = false;
    for pid in out.lines() {
        let status = fs::read_to_string(format!("/proc/{}/status", pid.trim())).ok()?;
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("VmRSS:") {
                if let Some(val) = rest.split_whitespace().next().and_then(|s| s.parse::<f64>().ok()) {
                    total_kb += val;
                    found = true;
                }
            }
        }
    }
    found.then_some(total_kb / 1024.0)
}

fn is_stowed(path: &Path) -> bool {
    if fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
    {
        return true;
    }
    if path.exists() {
        if let Some(parent) = path.parent() {
            return fs::symlink_metadata(parent)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false);
        }
    }
    false
}

fn main() {
    let kernel = util::run_output("uname", &["-r"]).unwrap_or_else(|| "?".into());
    let theme = fs::read_to_string(paths::current_theme_file())
        .ok()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "?".into());
    let wall = fs::read_to_string(paths::last_wallpaper_file())
        .ok()
        .map(|s| {
            Path::new(s.trim())
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("?")
                .to_string()
        })
        .unwrap_or_else(|| "?".into());

    println!("=== Aspire Doctor v2 (A114-32 / Debian 13) ===");
    println!("Kernel: {kernel} | Tema: {theme} | Fondo: {wall}\n");

    // 1. RAM & ZRAM
    let (used_mb, total_mb) = read_meminfo();
    ok(&format!("RAM en uso: {used_mb:.0} MiB / {total_mb:.0} MiB"));
    let swaps = fs::read_to_string("/proc/swaps").unwrap_or_default();
    if swaps.contains("/dev/zram0") {
        let zinfo = util::run_output("zramctl", &["-n", "-o", "ALGORITHM,DISKSIZE", "/dev/zram0"])
            .unwrap_or_else(|| "activo".into());
        ok(&format!("ZRAM activo (/dev/zram0): {zinfo}"));
    } else {
        warn("ZRAM no detectado en /proc/swaps");
    }

    // 2. Disco y TRIM
    if let Some(df) = util::run_output("df", &["-h", "/"]) {
        if let Some(line) = df.lines().nth(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 5 {
                ok(&format!("Raíz /: {} / {} ({}) — {} libres", cols[2], cols[1], cols[4], cols[3]));
            }
        }
    }
    if util::run_quiet("systemctl", &["is-enabled", "fstrim.timer"]) {
        ok("fstrim.timer habilitado");
    } else {
        warn("fstrim.timer no habilitado");
    }

    // 3. Intel VA-API y TLP/Batería
    if let Some(va) = util::run_output("vainfo", &["--display", "drm", "--device", "/dev/dri/renderD128"]) {
        if va.contains("VAProfileVP9Profile0") {
            ok("Intel VA-API (iHD) disponible (H.264/HEVC/VP9)");
        } else {
            warn("VA-API activo pero sin VP9");
        }
    }
    if util::run_quiet("systemctl", &["is-active", "tlp.service"]) {
        ok("TLP activo");
    } else {
        warn("TLP no está activo");
    }
    if let Ok(rd) = fs::read_dir("/sys/class/power_supply") {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("BAT") {
                let cap = fs::read_to_string(e.path().join("capacity")).unwrap_or_default();
                let st = fs::read_to_string(e.path().join("status")).unwrap_or_default();
                ok(&format!("Batería ({name}): {}% ({})", cap.trim(), st.trim()));
            }
        }
    }

    // 4. Binarios Rust
    println!("\n--- Suite Rust (~/.local/bin) ---");
    for bin in ["aspire-theme", "aspire-pomo", "aspire-osd", "aspire-wall", "aspire-doctor"] {
        let p = paths::bin_dir().join(bin);
        if p.is_file() {
            let kb = fs::metadata(&p).map(|m| m.len() / 1024).unwrap_or(0);
            ok(&format!("{bin} ({kb} KB)"));
        } else {
            warn(&format!("Falta binario: {}", p.display()));
        }
    }

    // 5. Consumo en vivo de la sesión
    println!("\n--- Procesos de Aspire Shell (RSS) ---");
    for proc_name in ["sway", "waybar", "swaync", "swaybg", "aspire-pomo", "aspire-osd"] {
        if let Some(mb) = proc_rss_mb(proc_name) {
            ok(&format!("{proc_name:<12} {mb:>5.1} MiB"));
        }
    }

    // 6. Symlinks GNU Stow
    println!("\n--- Symlinks GNU Stow ---");
    let cfg = paths::config_dir();
    let checks = [
        cfg.join("sway/config"),
        cfg.join("waybar/config.jsonc"),
        cfg.join("swaync/config.json"),
        cfg.join("wlogout/layout"),
        cfg.join("foot/foot.ini"),
        cfg.join("fish/config.fish"),
        cfg.join("fastfetch/config.jsonc"),
        cfg.join("nvim/init.lua"),
        cfg.join("zathura/zathurarc"),
        cfg.join("mpv/mpv.conf"),
        cfg.join("btop/btop.conf"),
    ];
    for p in checks {
        let label = p.to_string_lossy().replace(&paths::home().to_string_lossy().to_string(), "~");
        if is_stowed(&p) {
            ok(&label);
        } else {
            warn(&format!("Falta symlink: {label}"));
        }
    }

    // 7. Lockscreen cache
    if paths::lockscreen_path().is_file() {
        let kb = fs::metadata(paths::lockscreen_path()).map(|m| m.len() / 1024).unwrap_or(0);
        ok(&format!("lockscreen.png pre-renderizado ({kb} KB)"));
    } else {
        warn("Falta ~/.cache/aspire-theme/lockscreen.png (ejecuta: aspire-theme render-lock)");
    }

    // 8. Sway config syntax
    if util::command_exists("sway") {
        let ok_sway = Command::new("sway")
            .env("WLR_BACKENDS", "headless")
            .args(["-C", "-c", &cfg.join("sway/config").to_string_lossy()])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok_sway {
            ok("sway/config sin errores");
        } else {
            warn("sway/config reportó errores");
        }
    }
}
