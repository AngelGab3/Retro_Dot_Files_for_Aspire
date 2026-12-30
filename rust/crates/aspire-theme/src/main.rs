use aspire_core::palette::{self, hex_to_rgb, mix, rgba_css, strip_hash, Palette, PRESET_NAMES};
use aspire_core::paths;
use aspire_core::util;
use image::imageops::FilterType;
use image::{Rgb, RgbImage};
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::UNIX_EPOCH;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        std::process::exit(1);
    }

    match args[0].as_str() {
        "apply" => cmd_apply(&args[1..]),
        "ensure" => cmd_ensure(),
        "menu" => cmd_menu(),
        "current" => cmd_current(),
        "render-lock" => cmd_render_lock(&args[1..]),
        "sync-zathura" => cmd_sync_zathura(),
        "-h" | "--help" | "help" => print_usage(),
        other => {
            eprintln!("Subcomando desconocido: {other}");
            print_usage();
            std::process::exit(1);
        }
    }
}

fn print_usage() {
    eprintln!(
        "aspire-theme — Motor de paletas OKLab y sincronización de Aspire Shell v2\n\n\
         Uso:\n  \
           aspire-theme apply <preset|dynamic-dark|dynamic-light> [--wallpaper RUTA] [--no-reload] [--no-wall]\n  \
           aspire-theme ensure\n  \
           aspire-theme menu\n  \
           aspire-theme current\n  \
           aspire-theme render-lock [RUTA]\n  \
           aspire-theme sync-zathura"
    );
}

fn cmd_current() {
    let cur = fs::read_to_string(paths::current_theme_file())
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "cozy-night".into());
    println!("{cur}");
}

fn read_last_wallpaper() -> Option<PathBuf> {
    let raw = fs::read_to_string(paths::last_wallpaper_file()).ok()?;
    let p = PathBuf::from(raw.trim());
    if p.is_file() {
        Some(p)
    } else {
        None
    }
}

fn resolve_palette(name: &str, wp_override: Option<&Path>) -> Palette {
    if name == "dynamic-dark" || name == "dynamic-light" || name == "dynamic" {
        let light = name == "dynamic-light";
        let wp = wp_override
            .map(|p| p.to_path_buf())
            .or_else(read_last_wallpaper);
        if let Some(path) = wp {
            match palette::extract_dynamic_palette(&path, light) {
                Ok(p) => return p,
                Err(e) => eprintln!("Aviso OKLab: {e}; usando cozy-night."),
            }
        }
        return palette::preset("cozy-night").unwrap();
    }

    if let Some(p) = palette::preset(name) {
        return p;
    }

    eprintln!("Tema desconocido '{name}'; usando cozy-night.");
    palette::preset("cozy-night").unwrap()
}

fn cmd_apply(args: &[String]) {
    if args.is_empty() {
        print_usage();
        std::process::exit(1);
    }
    let name = &args[0];
    let mut wp_override: Option<PathBuf> = None;
    let mut no_reload = false;
    let mut no_wall = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--wallpaper" => {
                if let Some(v) = args.get(i + 1) {
                    wp_override = Some(PathBuf::from(v));
                    i += 1;
                }
            }
            "--no-reload" => no_reload = true,
            "--no-wall" => no_wall = true,
            _ => {}
        }
        i += 1;
    }

    let pal = resolve_palette(name, wp_override.as_deref());
    if let Err(e) = generate_all(&pal) {
        eprintln!("Error generando configuraciones de tema: {e}");
        std::process::exit(1);
    }

    // Apply paired wallpaper if requested and preset provides one
    let mut active_wall = wp_override.or_else(read_last_wallpaper);
    if !no_wall {
        if let Some(ref wp_name) = pal.default_wallpaper {
            let candidate = paths::wallpapers_dir().join(wp_name);
            if candidate.is_file() {
                active_wall = Some(candidate.clone());
                let _ = paths::write_atomic(
                    &paths::last_wallpaper_file(),
                    &format!("{}\n", candidate.display()),
                );
                if env::var_os("SWAYSOCK").is_some() {
                    let _ = util::run_quiet("pkill", &["-x", "swaybg"]);
                    util::spawn_detached(
                        "swaybg",
                        &["-i", &candidate.to_string_lossy(), "-m", "fill"],
                    );
                }
            }
        }
    }

    // Keep cached lockscreen aligned with active wallpaper + light/dark tint
    if let Some(wp) = active_wall {
        if !no_reload && env::var_os("SWAYSOCK").is_some() {
            let exe = env::current_exe().unwrap_or_else(|_| paths::bin_dir().join("aspire-theme"));
            let wp_str = wp.to_string_lossy().to_string();
            util::spawn_detached(&exe.to_string_lossy(), &["render-lock", &wp_str]);
        } else {
            let _ = render_lockscreen(&wp, pal.is_light);
        }
    }

    if !no_reload {
        reload_session(&pal);
    }
}

fn cmd_ensure() {
    let cache = paths::cache_dir();
    let required = [
        "sway.conf",
        "waybar.css",
        "swaync.css",
        "wlogout.css",
        "foot.ini",
        "fuzzel.ini",
        "swaylock.conf",
        "zathura.conf",
        "nvim-palette.lua",
    ];
    let missing = required.iter().any(|f| !cache.join(f).exists());
    if missing {
        let cur = fs::read_to_string(paths::current_theme_file())
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "cozy-night".into());
        let pal = resolve_palette(&cur, None);
        let _ = generate_all(&pal);
    }
    if !paths::lockscreen_path().exists() {
        if let Some(wp) = read_last_wallpaper() {
            let cur = fs::read_to_string(paths::current_theme_file())
                .ok()
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| "cozy-night".into());
            let pal = resolve_palette(&cur, Some(&wp));
            let _ = render_lockscreen(&wp, pal.is_light);
        }
    }
}

fn cmd_sync_zathura() {
    let cur = fs::read_to_string(paths::current_theme_file())
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "cozy-night".into());
    let pal = resolve_palette(&cur, None);
    let _ = write_zathura_conf(&pal);
}

fn write_zathura_conf(p: &Palette) -> std::io::Result<()> {
    let reading = util::is_reading_mode_active();
    let content = if reading {
        // Warm e-ink / paper mode (zero GPU overhead)
        "# Generado por aspire-theme (Modo Lectura e-ink activo)\n\
         set default-bg              \"#f4ecd8\"\n\
         set default-fg              \"#2b2620\"\n\
         set statusbar-bg            \"#e8dec4\"\n\
         set statusbar-fg            \"#2b2620\"\n\
         set inputbar-bg             \"#e8dec4\"\n\
         set inputbar-fg             \"#8b4a2b\"\n\
         set notification-bg         \"#e8dec4\"\n\
         set notification-fg         \"#2b2620\"\n\
         set recolor-lightcolor      \"#f4ecd8\"\n\
         set recolor-darkcolor       \"#2b2620\"\n\
         set recolor-keephue         true\n"
            .to_string()
    } else {
        format!(
            "# Generado por aspire-theme ({})\n\
             set default-bg              \"{}\"\n\
             set default-fg              \"{}\"\n\
             set statusbar-bg            \"{}\"\n\
             set statusbar-fg            \"{}\"\n\
             set inputbar-bg             \"{}\"\n\
             set inputbar-fg             \"{}\"\n\
             set notification-bg         \"{}\"\n\
             set notification-fg         \"{}\"\n\
             set recolor-lightcolor      \"{}\"\n\
             set recolor-darkcolor       \"{}\"\n\
             set recolor-keephue         true\n",
            p.name,
            p.bg,
            p.fg,
            p.surface,
            p.fg,
            p.surface,
            p.accent2,
            p.surface,
            p.fg,
            p.bg,
            p.fg
        )
    };
    paths::write_atomic(&paths::cache_dir().join("zathura.conf"), &content)
}

fn generate_all(p: &Palette) -> std::io::Result<()> {
    let cache = paths::cache_dir();
    fs::create_dir_all(&cache)?;

    // 1. current + palette.sh
    paths::write_atomic(&paths::current_theme_file(), &format!("{}\n", p.name))?;
    let palette_sh = format!(
        "THEME_NAME=\"{}\"\nTHEME_LABEL=\"{}\"\nIS_LIGHT=\"{}\"\n\
         BG=\"{}\"\nSURFACE=\"{}\"\nSURFACE_ALT=\"{}\"\nFG=\"{}\"\nMUTED=\"{}\"\n\
         ACCENT=\"{}\"\nACCENT2=\"{}\"\nGREEN=\"{}\"\nBLUE=\"{}\"\nRED=\"{}\"\n\
         BORDER=\"{}\"\nSHADOW=\"{}\"\n",
        p.name,
        p.label,
        if p.is_light { "1" } else { "0" },
        p.bg,
        p.surface,
        p.surface_alt,
        p.fg,
        p.muted,
        p.accent,
        p.accent2,
        p.green,
        p.blue,
        p.red,
        p.border,
        p.shadow
    );
    paths::write_atomic(&cache.join("palette.sh"), &palette_sh)?;

    // 2. Sway borders (clean refined 2px)
    let sway_conf = format!(
        "# Generado por aspire-theme ({})\n\
         # class                 border        backgr.       text        indicator     child_border\n\
         client.focused          {} {} {} {} {}\n\
         client.focused_inactive {} {} {} {} {}\n\
         client.unfocused        {} {} {} {} {}\n\
         client.urgent           {} {} {} {} {}\n",
        p.name,
        p.accent,
        p.surface,
        p.fg,
        p.accent2,
        p.accent,
        p.surface_alt,
        p.bg,
        p.muted,
        p.surface_alt,
        p.surface_alt,
        p.surface,
        p.bg,
        p.muted,
        p.surface,
        p.surface,
        p.red,
        p.red,
        p.bg,
        p.red,
        p.red
    );
    paths::write_atomic(&cache.join("sway.conf"), &sway_conf)?;

    // CSS color preamble shared by Waybar, SwayNC, wlogout
    let border_soft = if p.is_light {
        rgba_css(&p.fg, 0.14)
    } else {
        rgba_css(&p.fg, 0.16)
    };
    let surface_glass = rgba_css(&p.surface, if p.is_light { 0.88 } else { 0.84 });
    let bg_glass = rgba_css(&p.bg, if p.is_light { 0.92 } else { 0.88 });
    let hover_bg = rgba_css(&p.surface_alt, 0.92);
    let accent_soft = rgba_css(&p.accent, if p.is_light { 0.18 } else { 0.22 });
    let overlay_bg = rgba_css(&p.bg, if p.is_light { 0.72 } else { 0.76 });
    let on_accent = if p.is_light { "#faf7f0" } else { p.bg.as_str() };

    let css_vars = format!(
        "/* Generado por aspire-theme ({}) */\n\
         @define-color bg            {};\n\
         @define-color bg_glass      {};\n\
         @define-color surface       {};\n\
         @define-color surface_glass {};\n\
         @define-color surface_alt   {};\n\
         @define-color hover_bg      {};\n\
         @define-color fg            {};\n\
         @define-color muted         {};\n\
         @define-color accent        {};\n\
         @define-color accent_soft   {};\n\
         @define-color accent2       {};\n\
         @define-color on_accent     {};\n\
         @define-color green         {};\n\
         @define-color blue          {};\n\
         @define-color red           {};\n\
         @define-color border        {};\n\
         @define-color border_soft   {};\n\
         @define-color shadow        {};\n\
         @define-color overlay_bg    {};\n",
        p.name,
        p.bg,
        bg_glass,
        p.surface,
        surface_glass,
        p.surface_alt,
        hover_bg,
        p.fg,
        p.muted,
        p.accent,
        accent_soft,
        p.accent2,
        on_accent,
        p.green,
        p.blue,
        p.red,
        p.border,
        border_soft,
        p.shadow,
        overlay_bg
    );

    // 3. Waybar CSS
    let wb_base = fs::read_to_string(paths::waybar_base_css()).unwrap_or_default();
    paths::write_atomic(&cache.join("waybar.css"), &format!("{css_vars}\n{wb_base}"))?;

    // 4. SwayNC CSS
    let nc_base = fs::read_to_string(paths::swaync_base_css()).unwrap_or_default();
    paths::write_atomic(&cache.join("swaync.css"), &format!("{css_vars}\n{nc_base}"))?;

    // 5. wlogout CSS + tinted custom SVG icons
    tint_icons(p)?;
    let wl_base = fs::read_to_string(paths::wlogout_base_css()).unwrap_or_default();
    let wl_base = wl_base.replace("__ICONS_DIR__", &paths::cache_icons_dir().to_string_lossy());
    paths::write_atomic(&cache.join("wlogout.css"), &format!("{css_vars}\n{wl_base}"))?;

    // 6. Foot colors (translucent subtle alpha)
    let foot_ini = format!(
        "# Generado por aspire-theme ({})\n\
         [colors]\n\
         alpha={}\n\
         background={}\n\
         foreground={}\n\
         regular0={}\n\
         regular1={}\n\
         regular2={}\n\
         regular3={}\n\
         regular4={}\n\
         regular5={}\n\
         regular6={}\n\
         regular7={}\n\
         bright0={}\n\
         bright1={}\n\
         bright2={}\n\
         bright3={}\n\
         bright4={}\n\
         bright5={}\n\
         bright6={}\n\
         bright7={}\n\
         selection-foreground={}\n\
         selection-background={}\n",
        p.name,
        if p.is_light { "0.96" } else { "0.93" },
        strip_hash(&p.bg),
        strip_hash(&p.fg),
        strip_hash(&p.surface),
        strip_hash(&p.red),
        strip_hash(&p.green),
        strip_hash(&p.accent2),
        strip_hash(&p.blue),
        strip_hash(&mix(&p.accent, &p.blue, 0.45)),
        strip_hash(&mix(&p.green, &p.blue, 0.45)),
        strip_hash(&p.fg),
        strip_hash(&p.muted),
        strip_hash(&p.accent),
        strip_hash(&p.green),
        strip_hash(&p.accent2),
        strip_hash(&p.blue),
        strip_hash(&mix(&p.accent, &p.fg, 0.2)),
        strip_hash(&mix(&p.blue, &p.fg, 0.2)),
        strip_hash(&p.fg),
        strip_hash(on_accent),
        strip_hash(&p.accent2)
    );
    paths::write_atomic(&cache.join("foot.ini"), &foot_ini)?;

    // 7. Fuzzel (modern rounded launcher with Papirus icons)
    let icon_theme = if p.is_light { "Papirus-Light" } else { "Papirus-Dark" };
    let fuzzel_ini = format!(
        "# Generado por aspire-theme ({})\n\
         [main]\n\
         font=JetBrainsMono Nerd Font:size=11\n\
         prompt=\"󰍉  \"\n\
         icon-theme={icon_theme}\n\
         icons-enabled=yes\n\
         lines=10\n\
         width=46\n\
         horizontal-pad=20\n\
         vertical-pad=14\n\
         inner-pad=10\n\
         line-height=24\n\
         terminal=foot -e\n\
         \n\
         [colors]\n\
         background={}ea\n\
         text={}ff\n\
         prompt={}ff\n\
         input={}ff\n\
         match={}ff\n\
         selection={}ee\n\
         selection-text={}ff\n\
         selection-match={}ff\n\
         border={}88\n\
         \n\
         [border]\n\
         width=2\n\
         radius=14\n",
        p.name,
        strip_hash(&p.bg),
        strip_hash(&p.fg),
        strip_hash(&p.accent),
        strip_hash(&p.fg),
        strip_hash(&p.accent2),
        strip_hash(&p.surface_alt),
        strip_hash(&p.fg),
        strip_hash(&p.accent),
        strip_hash(&p.border),
    );
    paths::write_atomic(&cache.join("fuzzel.ini"), &fuzzel_ini)?;

    // 8. Swaylock (uses pre-rendered blurred lockscreen.png -> 0% GPU cost)
    let lock_img = paths::lockscreen_path();
    let swaylock_conf = format!(
        "# Generado por aspire-theme ({})\n\
         image={}\n\
         scaling=fill\n\
         color={}\n\
         inside-color={}bb\n\
         ring-color={}cc\n\
         key-hl-color={}\n\
         bs-hl-color={}\n\
         line-color=00000000\n\
         separator-color=00000000\n\
         text-color={}\n\
         inside-ver-color={}cc\n\
         ring-ver-color={}\n\
         inside-wrong-color={}cc\n\
         ring-wrong-color={}\n\
         inside-clear-color={}cc\n\
         ring-clear-color={}\n\
         font=JetBrainsMono Nerd Font\n\
         font-size=15\n\
         indicator-radius=76\n\
         indicator-thickness=6\n\
         show-failed-attempts\n\
         ignore-empty-password\n",
        p.name,
        lock_img.display(),
        strip_hash(&p.bg),
        strip_hash(&p.surface),
        strip_hash(&p.border),
        strip_hash(&p.accent2),
        strip_hash(&p.red),
        strip_hash(&p.fg),
        strip_hash(&p.blue),
        strip_hash(&p.blue),
        strip_hash(&p.red),
        strip_hash(&p.red),
        strip_hash(&p.green),
        strip_hash(&p.green),
    );
    paths::write_atomic(&cache.join("swaylock.conf"), &swaylock_conf)?;

    // 9. btop theme
    let btop_theme = format!(
        "# Generado por aspire-theme ({})\n\
         theme[main_bg]=\"{}\"\n\
         theme[main_fg]=\"{}\"\n\
         theme[title]=\"{}\"\n\
         theme[hi_fg]=\"{}\"\n\
         theme[selected_bg]=\"{}\"\n\
         theme[selected_fg]=\"{}\"\n\
         theme[inactive_fg]=\"{}\"\n\
         theme[proc_misc]=\"{}\"\n\
         theme[cpu_box]=\"{}\"\n\
         theme[mem_box]=\"{}\"\n\
         theme[net_box]=\"{}\"\n\
         theme[proc_box]=\"{}\"\n\
         theme[div_line]=\"{}\"\n\
         theme[temp_start]=\"{}\"\n\
         theme[temp_mid]=\"{}\"\n\
         theme[temp_end]=\"{}\"\n\
         theme[cpu_start]=\"{}\"\n\
         theme[cpu_mid]=\"{}\"\n\
         theme[cpu_end]=\"{}\"\n\
         theme[free_start]=\"{}\"\n\
         theme[free_mid]=\"{}\"\n\
         theme[free_end]=\"{}\"\n\
         theme[cached_start]=\"{}\"\n\
         theme[cached_mid]=\"{}\"\n\
         theme[cached_end]=\"{}\"\n\
         theme[available_start]=\"{}\"\n\
         theme[available_mid]=\"{}\"\n\
         theme[available_end]=\"{}\"\n\
         theme[used_start]=\"{}\"\n\
         theme[used_mid]=\"{}\"\n\
         theme[used_end]=\"{}\"\n\
         theme[download_start]=\"{}\"\n\
         theme[download_mid]=\"{}\"\n\
         theme[download_end]=\"{}\"\n\
         theme[upload_start]=\"{}\"\n\
         theme[upload_mid]=\"{}\"\n\
         theme[upload_end]=\"{}\"\n",
        p.name,
        p.bg,
        p.fg,
        p.accent2,
        p.accent,
        p.surface_alt,
        p.accent2,
        p.muted,
        p.blue,
        p.border,
        p.blue,
        p.green,
        p.accent,
        p.surface_alt,
        p.green,
        p.accent2,
        p.red,
        p.blue,
        p.accent2,
        p.accent,
        p.green,
        p.green,
        p.blue,
        p.blue,
        p.accent2,
        p.accent2,
        p.green,
        p.green,
        p.accent2,
        p.accent2,
        p.accent,
        p.red,
        p.blue,
        p.green,
        p.green,
        p.accent2,
        p.accent,
        p.red
    );
    paths::write_atomic(&paths::btop_theme_path(), &btop_theme)?;

    // 10. Zathura palette (respects reading mode)
    write_zathura_conf(p)?;

    // 11. Neovim palette bridge
    let nvim_lua = format!(
        "-- Generado por aspire-theme ({})\n\
         return {{\n\
           name = \"{}\",\n\
           is_light = {},\n\
           bg = \"{}\",\n\
           surface = \"{}\",\n\
           fg = \"{}\",\n\
           muted = \"{}\",\n\
           accent = \"{}\",\n\
           accent2 = \"{}\",\n\
           green = \"{}\",\n\
           blue = \"{}\",\n\
           red = \"{}\",\n\
         }}\n",
        p.name,
        p.name,
        if p.is_light { "true" } else { "false" },
        p.bg,
        p.surface,
        p.fg,
        p.muted,
        p.accent,
        p.accent2,
        p.green,
        p.blue,
        p.red
    );
    paths::write_atomic(&cache.join("nvim-palette.lua"), &nvim_lua)?;

    // 12. GTK 3 & GTK 4 synchronization
    write_gtk_configs(p, icon_theme)?;

    Ok(())
}

fn tint_icons(p: &Palette) -> std::io::Result<()> {
    let src_dir = paths::assets_icons_dir();
    let dst_dir = paths::cache_icons_dir();
    fs::create_dir_all(&dst_dir)?;

    let mappings: &[(&str, &str)] = &[
        ("aspire-cat.svg", &p.accent),
        ("lock.svg", &p.fg),
        ("logout.svg", &p.accent2),
        ("suspend.svg", &p.blue),
        ("reboot.svg", &p.green),
        ("shutdown.svg", &p.red),
        ("theme.svg", &p.accent),
        ("wallpaper.svg", &p.blue),
        ("focus.svg", &p.accent2),
        ("reading.svg", &p.green),
        ("notes.svg", &p.fg),
        ("doctor.svg", &p.green),
        ("keys.svg", &p.muted),
    ];
    for (file, color) in mappings {
        let src = src_dir.join(file);
        if let Ok(svg) = fs::read_to_string(&src) {
            let tinted = svg.replace("__COLOR__", color);
            paths::write_atomic(&dst_dir.join(file), &tinted)?;
        }
    }
    Ok(())
}

fn write_gtk_configs(p: &Palette, icon_theme: &str) -> std::io::Result<()> {
    let prefer_dark = if p.is_light { "0" } else { "1" };
    let settings = format!(
        "[Settings]\n\
         gtk-icon-theme-name={icon_theme}\n\
         gtk-font-name=Inter 10\n\
         gtk-application-prefer-dark-theme={prefer_dark}\n\
         gtk-cursor-theme-name=Adwaita\n\
         gtk-button-images=0\n\
         gtk-menu-images=1\n"
    );
    let gtk_css = format!(
        "/* Generado por aspire-theme ({}) */\n\
         @define-color accent_color {};\n\
         @define-color accent_bg_color {};\n\
         @define-color accent_fg_color {};\n\
         @define-color window_bg_color {};\n\
         @define-color window_fg_color {};\n\
         @define-color view_bg_color {};\n\
         @define-color view_fg_color {};\n\
         @define-color headerbar_bg_color {};\n\
         @define-color headerbar_fg_color {};\n",
        p.name,
        p.accent,
        p.accent,
        if p.is_light { "#faf7f0" } else { p.bg.as_str() },
        p.bg,
        p.fg,
        p.surface,
        p.fg,
        p.surface,
        p.fg
    );
    for ver in ["gtk-3.0", "gtk-4.0"] {
        let dir = paths::config_dir().join(ver);
        paths::write_atomic(&dir.join("settings.ini"), &settings)?;
        paths::write_atomic(&dir.join("gtk.css"), &gtk_css)?;
    }
    if util::command_exists("gsettings") {
        let scheme = if p.is_light { "prefer-light" } else { "prefer-dark" };
        let _ = util::run_quiet(
            "gsettings",
            &["set", "org.gnome.desktop.interface", "color-scheme", scheme],
        );
        let _ = util::run_quiet(
            "gsettings",
            &["set", "org.gnome.desktop.interface", "icon-theme", icon_theme],
        );
    }
    Ok(())
}

fn reload_session(p: &Palette) {
    if env::var_os("SWAYSOCK").is_none() {
        return;
    }
    let Some(_guard) = util::acquire_reload_guard() else {
        return;
    };
    let _ = util::run_quiet("swaymsg", &["reload"]);

    // Restart Waybar cleanly
    let start_wb = paths::home().join("Scripts").join("start-waybar.sh");
    if start_wb.exists() {
        util::spawn_detached(&start_wb.to_string_lossy(), &[]);
    }

    // Reload SwayNC CSS/config (fallback to notify)
    if util::command_exists("swaync-client") {
        let _ = util::run_quiet("swaync-client", &["--reload-css"]);
        let _ = util::run_quiet("swaync-client", &["--reload-config"]);
    }

    util::notify("Aspire Theme", &format!("Paleta activa: {}", p.label));
}

fn cmd_menu() {
    let mut entries: Vec<(&str, String, PathBuf)> = Vec::new();
    for &name in PRESET_NAMES {
        if let Some(p) = palette::preset(name) {
            let icon = p
                .default_wallpaper
                .as_ref()
                .map(|w| paths::thumbs_dir().join(w))
                .filter(|path| path.is_file())
                .unwrap_or_else(|| paths::cache_icons_dir().join("theme.svg"));
            let mode_tag = if p.is_light { "Claro" } else { "Oscuro" };
            entries.push((name, format!("{}  ·  {}", p.label, mode_tag), icon));
        }
    }
    entries.push((
        "dynamic-dark",
        "Dinámico Oscuro  ·  desde el fondo actual (OKLab)".into(),
        paths::cache_icons_dir().join("theme.svg"),
    ));
    entries.push((
        "dynamic-light",
        "Dinámico Claro  ·  desde el fondo actual (OKLab)".into(),
        paths::cache_icons_dir().join("theme.svg"),
    ));

    let mut input = String::new();
    for (_, label, icon) in &entries {
        input.push_str(label);
        input.push('\0');
        input.push_str("icon\x1f");
        input.push_str(&icon.to_string_lossy());
        input.push('\n');
    }

    let cfg = paths::cache_dir().join("fuzzel.ini");
    let mut cmd = Command::new("fuzzel");
    cmd.args(["--dmenu", "-p", "󰏘  Tema ▸ ", "--lines", "8", "--width", "50"]);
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
    for (key, label, _) in entries {
        if chosen == label {
            let apply_args = vec![key.to_string()];
            cmd_apply(&apply_args);
            break;
        }
    }
}

fn cmd_render_lock(args: &[String]) {
    let wp = args
        .first()
        .map(PathBuf::from)
        .or_else(read_last_wallpaper);
    let Some(wp_path) = wp else {
        return;
    };
    let cur = fs::read_to_string(paths::current_theme_file())
        .ok()
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "cozy-night".into());
    let pal = resolve_palette(&cur, Some(&wp_path));
    if let Err(e) = render_lockscreen(&wp_path, pal.is_light) {
        eprintln!("Error renderizando lockscreen: {e}");
        std::process::exit(1);
    }
}

fn render_lockscreen(wallpaper: &Path, is_light: bool) -> Result<(), String> {
    if !wallpaper.is_file() {
        return Err(format!("Wallpaper no encontrado: {}", wallpaper.display()));
    }
    let mtime = fs::metadata(wallpaper)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let key = format!("{}|{mtime}|{is_light}", wallpaper.display());

    if paths::lockscreen_path().is_file() {
        if let Ok(existing) = fs::read_to_string(paths::lockscreen_meta_path()) {
            if existing.trim() == key {
                return Ok(());
            }
        }
    }

    let img = image::open(wallpaper).map_err(|e| format!("Error abriendo wallpaper: {e}"))?;
    // Blur at 480x270 (1/4 resolution) for blazing speed on Celeron N4020, then upscale cleanly
    let bw: u32 = 480;
    let bh: u32 = 270;
    let small = img.resize_to_fill(bw, bh, FilterType::Triangle).to_rgb8();
    let blurred = box_blur_3pass(&small, 7);
    let mut final_img = image::DynamicImage::ImageRgb8(blurred)
        .resize_exact(1920, 1080, FilterType::CatmullRom)
        .to_rgb8();

    // Subtle soft tint + gentle vignette for clock/ring legibility
    let (tr, tg, tb, strength): (f32, f32, f32, f32) = if is_light {
        (244.0, 239.0, 230.0, 0.24)
    } else {
        (16.0, 18.0, 28.0, 0.34)
    };
    let cx = 960.0f32;
    let cy = 540.0f32;
    let max_d = (cx * cx + cy * cy).sqrt();
    for (x, y, px) in final_img.enumerate_pixels_mut() {
        let dx = x as f32 - cx;
        let dy = y as f32 - cy;
        let vig = ((dx * dx + dy * dy).sqrt() / max_d).powf(1.8) * 0.22;
        let t = (strength + vig).clamp(0.0, 0.62);
        let r = px[0] as f32 * (1.0 - t) + tr * t;
        let g = px[1] as f32 * (1.0 - t) + tg * t;
        let b = px[2] as f32 * (1.0 - t) + tb * t;
        *px = Rgb([r as u8, g as u8, b as u8]);
    }

    fs::create_dir_all(paths::cache_dir()).map_err(|e| e.to_string())?;
    let tmp = paths::cache_dir().join(".lockscreen.tmp.png");
    final_img
        .save(&tmp)
        .map_err(|e| format!("Error guardando lockscreen: {e}"))?;
    fs::rename(&tmp, paths::lockscreen_path()).map_err(|e| e.to_string())?;
    let _ = paths::write_atomic(&paths::lockscreen_meta_path(), &format!("{key}\n"));
    Ok(())
}

fn box_blur_3pass(src: &RgbImage, radius: usize) -> RgbImage {
    let mut cur = src.clone();
    let mut tmp = RgbImage::new(src.width(), src.height());
    for _ in 0..3 {
        blur_horizontal(&cur, &mut tmp, radius);
        blur_vertical(&tmp, &mut cur, radius);
    }
    cur
}

fn blur_horizontal(src: &RgbImage, dst: &mut RgbImage, radius: usize) {
    let w = src.width() as usize;
    let h = src.height() as usize;
    let win = (radius * 2 + 1) as f32;
    for y in 0..h {
        let mut sr = 0u32;
        let mut sg = 0u32;
        let mut sb = 0u32;
        let first = src.get_pixel(0, y as u32);
        let last = src.get_pixel((w - 1) as u32, y as u32);
        sr += first[0] as u32 * (radius + 1) as u32;
        sg += first[1] as u32 * (radius + 1) as u32;
        sb += first[2] as u32 * (radius + 1) as u32;
        for x in 1..=radius {
            let p = src.get_pixel(x.min(w - 1) as u32, y as u32);
            sr += p[0] as u32;
            sg += p[1] as u32;
            sb += p[2] as u32;
        }
        for x in 0..w {
            dst.put_pixel(
                x as u32,
                y as u32,
                Rgb([
                    (sr as f32 / win) as u8,
                    (sg as f32 / win) as u8,
                    (sb as f32 / win) as u8,
                ]),
            );
            let out_p = if x >= radius {
                src.get_pixel((x - radius) as u32, y as u32)
            } else {
                first
            };
            let in_p = if x + radius + 1 < w {
                src.get_pixel((x + radius + 1) as u32, y as u32)
            } else {
                last
            };
            sr = sr + in_p[0] as u32 - out_p[0] as u32;
            sg = sg + in_p[1] as u32 - out_p[1] as u32;
            sb = sb + in_p[2] as u32 - out_p[2] as u32;
        }
    }
}

fn blur_vertical(src: &RgbImage, dst: &mut RgbImage, radius: usize) {
    let w = src.width() as usize;
    let h = src.height() as usize;
    let win = (radius * 2 + 1) as f32;
    for x in 0..w {
        let mut sr = 0u32;
        let mut sg = 0u32;
        let mut sb = 0u32;
        let first = src.get_pixel(x as u32, 0);
        let last = src.get_pixel(x as u32, (h - 1) as u32);
        sr += first[0] as u32 * (radius + 1) as u32;
        sg += first[1] as u32 * (radius + 1) as u32;
        sb += first[2] as u32 * (radius + 1) as u32;
        for y in 1..=radius {
            let p = src.get_pixel(x as u32, y.min(h - 1) as u32);
            sr += p[0] as u32;
            sg += p[1] as u32;
            sb += p[2] as u32;
        }
        for y in 0..h {
            dst.put_pixel(
                x as u32,
                y as u32,
                Rgb([
                    (sr as f32 / win) as u8,
                    (sg as f32 / win) as u8,
                    (sb as f32 / win) as u8,
                ]),
            );
            let out_p = if y >= radius {
                src.get_pixel(x as u32, (y - radius) as u32)
            } else {
                first
            };
            let in_p = if y + radius + 1 < h {
                src.get_pixel(x as u32, (y + radius + 1) as u32)
            } else {
                last
            };
            sr = sr + in_p[0] as u32 - out_p[0] as u32;
            sg = sg + in_p[1] as u32 - out_p[1] as u32;
            sb = sb + in_p[2] as u32 - out_p[2] as u32;
        }
    }
}

#[allow(dead_code)]
fn _unused_keep_hex(s: &str) -> (u8, u8, u8) {
    hex_to_rgb(s)
}
