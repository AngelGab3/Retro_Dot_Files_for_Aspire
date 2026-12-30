use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub fn home() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn cache_dir() -> PathBuf {
    home().join(".cache").join("aspire-theme")
}

pub fn cache_icons_dir() -> PathBuf {
    cache_dir().join("icons")
}

pub fn thumbs_dir() -> PathBuf {
    cache_dir().join("thumbs")
}

pub fn current_theme_file() -> PathBuf {
    cache_dir().join("current")
}

pub fn last_wallpaper_file() -> PathBuf {
    home().join(".last_wallpaper")
}

pub fn wallpapers_dir() -> PathBuf {
    home().join("Pictures").join("wallpapers")
}

pub fn assets_dir() -> PathBuf {
    home().join(".local").join("share").join("aspire")
}

pub fn assets_icons_dir() -> PathBuf {
    assets_dir().join("icons")
}

pub fn reading_marker_file() -> PathBuf {
    cache_dir().join("reading_mode")
}

pub fn pomodoro_state_file() -> PathBuf {
    cache_dir().join("pomodoro.json")
}

pub fn lockscreen_path() -> PathBuf {
    cache_dir().join("lockscreen.png")
}

pub fn lockscreen_meta_path() -> PathBuf {
    cache_dir().join("lockscreen.meta")
}

pub fn config_dir() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"))
}

pub fn waybar_base_css() -> PathBuf {
    config_dir().join("waybar").join("style.base.css")
}

pub fn swaync_base_css() -> PathBuf {
    config_dir().join("swaync").join("style.base.css")
}

pub fn wlogout_base_css() -> PathBuf {
    config_dir().join("wlogout").join("style.base.css")
}

pub fn btop_theme_path() -> PathBuf {
    config_dir().join("btop").join("themes").join("aspire.theme")
}

pub fn bin_dir() -> PathBuf {
    home().join(".local").join("bin")
}

/// Write a file atomically via a temporary sibling file and rename.
pub fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_name = format!(
        ".{}.tmp.{}",
        path.file_name().and_then(|s| s.to_str()).unwrap_or("file"),
        std::process::id()
    );
    let tmp_path = path.with_file_name(tmp_name);
    fs::write(&tmp_path, content.as_bytes())?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

pub fn write_atomic_bytes(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_name = format!(
        ".{}.tmp.{}",
        path.file_name().and_then(|s| s.to_str()).unwrap_or("file"),
        std::process::id()
    );
    let tmp_path = path.with_file_name(tmp_name);
    fs::write(&tmp_path, bytes)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}
