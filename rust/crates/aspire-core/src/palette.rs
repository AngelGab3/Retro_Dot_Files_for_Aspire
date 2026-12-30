use image::imageops::FilterType;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    pub label: String,
    pub is_light: bool,
    pub bg: String,
    pub surface: String,
    pub surface_alt: String,
    pub fg: String,
    pub muted: String,
    pub accent: String,
    pub accent2: String,
    pub green: String,
    pub blue: String,
    pub red: String,
    pub border: String,
    pub shadow: String,
    pub default_wallpaper: Option<String>,
}

pub const PRESET_NAMES: &[&str] = &[
    "cozy-night",
    "golden-study",
    "sequoia-slate",
    "washi-day",
    "pixel-twilight",
    "sakura-dusk",
];

pub fn preset(name: &str) -> Option<Palette> {
    let p = match name {
        "cozy-night" => Palette {
            name: "cozy-night".into(),
            label: "Cozy Kyoto Rain".into(),
            is_light: false,
            bg: "#161824".into(),
            surface: "#202336".into(),
            surface_alt: "#2c314a".into(),
            fg: "#f3ede2".into(),
            muted: "#959cb8".into(),
            accent: "#e87a90".into(),
            accent2: "#f0be6f".into(),
            green: "#7ec49c".into(),
            blue: "#7fb4e8".into(),
            red: "#e66c7c".into(),
            border: "#e87a90".into(),
            shadow: "#0c0d14".into(),
            default_wallpaper: Some("01-cozy-kyoto-rain.png".into()),
        },
        "golden-study" => Palette {
            name: "golden-study".into(),
            label: "Golden Study Room".into(),
            is_light: false,
            bg: "#1b1714".into(),
            surface: "#28221d".into(),
            surface_alt: "#372f28".into(),
            fg: "#f4eadb".into(),
            muted: "#ab9d8d".into(),
            accent: "#e5a657".into(),
            accent2: "#d97757".into(),
            green: "#8cb88a".into(),
            blue: "#7ea8be".into(),
            red: "#d96b6b".into(),
            border: "#e5a657".into(),
            shadow: "#0f0d0b".into(),
            default_wallpaper: Some("02-golden-study-room.png".into()),
        },
        "sequoia-slate" => Palette {
            name: "sequoia-slate".into(),
            label: "Sequoia Mist Night".into(),
            is_light: false,
            bg: "#131820".into(),
            surface: "#1c2430".into(),
            surface_alt: "#273344".into(),
            fg: "#eaf0f6".into(),
            muted: "#8ea0b5".into(),
            accent: "#7cc4d9".into(),
            accent2: "#9cb2d9".into(),
            green: "#7bc7a0".into(),
            blue: "#7aa8e8".into(),
            red: "#e06c75".into(),
            border: "#7cc4d9".into(),
            shadow: "#0a0d12".into(),
            default_wallpaper: Some("03-sequoia-mist-night.png".into()),
        },
        "washi-day" => Palette {
            name: "washi-day".into(),
            label: "Washi Morning Zen".into(),
            is_light: true,
            bg: "#f3efe6".into(),
            surface: "#e8e2d5".into(),
            surface_alt: "#dad2c0".into(),
            fg: "#232629".into(),
            muted: "#646159".into(),
            accent: "#c85a48".into(),
            accent2: "#b07d2b".into(),
            green: "#4a7a58".into(),
            blue: "#426e8c".into(),
            red: "#b84646".into(),
            border: "#c85a48".into(),
            shadow: "#c9c1af".into(),
            default_wallpaper: Some("04-washi-morning-zen.png".into()),
        },
        "pixel-twilight" => Palette {
            name: "pixel-twilight".into(),
            label: "Pixel Starry Shrine".into(),
            is_light: false,
            bg: "#181628".into(),
            surface: "#24213b".into(),
            surface_alt: "#322e50".into(),
            fg: "#f5eedc".into(),
            muted: "#9a94b8".into(),
            accent: "#eb6f92".into(),
            accent2: "#f6c177".into(),
            green: "#9ccfd8".into(),
            blue: "#89b4fa".into(),
            red: "#e36482".into(),
            border: "#eb6f92".into(),
            shadow: "#0e0c18".into(),
            default_wallpaper: Some("05-pixel-starry-shrine.png".into()),
        },
        "sakura-dusk" => Palette {
            name: "sakura-dusk".into(),
            label: "Sakura Pixel Terrace".into(),
            is_light: false,
            bg: "#1e1724".into(),
            surface: "#2c2235".into(),
            surface_alt: "#3c2f48".into(),
            fg: "#f7e8e4".into(),
            muted: "#b099a8".into(),
            accent: "#f29cb8".into(),
            accent2: "#f4c373".into(),
            green: "#95c997".into(),
            blue: "#8ec5dc".into(),
            red: "#e5738a".into(),
            border: "#f29cb8".into(),
            shadow: "#110d14".into(),
            default_wallpaper: Some("06-pixel-lofi-terrace.png".into()),
        },
        _ => return None,
    };
    Some(p)
}

pub fn hex_to_rgb(hex: &str) -> (u8, u8, u8) {
    let h = hex.trim_start_matches('#');
    if h.len() < 6 {
        return (22, 24, 36);
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(22);
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(24);
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(36);
    (r, g, b)
}

pub fn strip_hash(hex: &str) -> &str {
    hex.trim_start_matches('#')
}

pub fn rgb_to_hex(r: f32, g: f32, b: f32) -> String {
    let ri = r.round().clamp(0.0, 255.0) as u8;
    let gi = g.round().clamp(0.0, 255.0) as u8;
    let bi = b.round().clamp(0.0, 255.0) as u8;
    format!("#{ri:02x}{gi:02x}{bi:02x}")
}

pub fn rgba_css(hex: &str, alpha: f32) -> String {
    let (r, g, b) = hex_to_rgb(hex);
    format!("rgba({r}, {g}, {b}, {alpha:.2})")
}

pub fn mix(c1: &str, c2: &str, t: f32) -> String {
    let a = hex_to_rgb(c1);
    let b = hex_to_rgb(c2);
    let t = t.clamp(0.0, 1.0);
    rgb_to_hex(
        a.0 as f32 * (1.0 - t) + b.0 as f32 * t,
        a.1 as f32 * (1.0 - t) + b.1 as f32 * t,
        a.2 as f32 * (1.0 - t) + b.2 as f32 * t,
    )
}

pub fn rel_luminance(hex: &str) -> f32 {
    let (r, g, b) = hex_to_rgb(hex);
    0.2126 * srgb_to_linear(r as f32 / 255.0)
        + 0.7152 * srgb_to_linear(g as f32 / 255.0)
        + 0.0722 * srgb_to_linear(b as f32 / 255.0)
}

pub fn contrast_ratio(c1: &str, c2: &str) -> f32 {
    let l1 = rel_luminance(c1);
    let l2 = rel_luminance(c2);
    let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

// ---------- Perceptual OKLab color space helpers ----------

#[derive(Debug, Clone, Copy)]
struct OkLab {
    l: f32,
    a: f32,
    b: f32,
}

impl OkLab {
    fn chroma(self) -> f32 {
        (self.a * self.a + self.b * self.b).sqrt()
    }
    fn hue(self) -> f32 {
        self.b.atan2(self.a)
    }
    fn dist2(self, o: OkLab) -> f32 {
        let dl = self.l - o.l;
        let da = self.a - o.a;
        let db = self.b - o.b;
        dl * dl + da * da + db * db
    }
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn rgb_to_oklab(r: u8, g: u8, b: u8) -> OkLab {
    let lr = srgb_to_linear(r as f32 / 255.0);
    let lg = srgb_to_linear(g as f32 / 255.0);
    let lb = srgb_to_linear(b as f32 / 255.0);

    let l = (0.41222146 * lr + 0.53633255 * lg + 0.051445995 * lb).cbrt();
    let m = (0.2119035 * lr + 0.6806995 * lg + 0.10739696 * lb).cbrt();
    let s = (0.08830246 * lr + 0.28171885 * lg + 0.6299787 * lb).cbrt();

    OkLab {
        l: 0.21045426 * l + 0.7936178 * m - 0.004072047 * s,
        a: 1.9779985 * l - 2.4285922 * m + 0.4505937 * s,
        b: 0.025904037 * l + 0.78277177 * m - 0.80867577 * s,
    }
}

fn oklab_to_hex(c: OkLab) -> String {
    let l_ = c.l + 0.39633778 * c.a + 0.21580376 * c.b;
    let m_ = c.l - 0.105561346 * c.a - 0.06385417 * c.b;
    let s_ = c.l - 0.08948418 * c.a - 1.2914855 * c.b;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    let r = linear_to_srgb(4.0767417 * l - 3.3077116 * m + 0.23096994 * s) * 255.0;
    let g = linear_to_srgb(-1.268438 * l + 2.6097574 * m - 0.34131938 * s) * 255.0;
    let b = linear_to_srgb(-0.0041960863 * l - 0.7034186 * m + 1.7076147 * s) * 255.0;
    rgb_to_hex(r, g, b)
}

fn hue_diff(a: f32, b: f32) -> f32 {
    let mut d = (a - b).abs();
    if d > std::f32::consts::PI {
        d = 2.0 * std::f32::consts::PI - d;
    }
    d
}

fn ensure_contrast(mut c: OkLab, bg: &str, light_theme: bool, min_ratio: f32) -> String {
    for _ in 0..16 {
        let hex = oklab_to_hex(c);
        if contrast_ratio(&hex, bg) >= min_ratio {
            return hex;
        }
        if light_theme {
            c.l = (c.l - 0.04).clamp(0.25, 0.90);
        } else {
            c.l = (c.l + 0.04).clamp(0.30, 0.92);
        }
    }
    oklab_to_hex(c)
}

/// Extract a perceptually balanced OKLab palette from a wallpaper image.
pub fn extract_dynamic_palette(wallpaper: &Path, light: bool) -> Result<Palette, String> {
    let img = image::open(wallpaper)
        .map_err(|e| format!("No se pudo abrir {}: {e}", wallpaper.display()))?;
    let small = img.resize_exact(160, 90, FilterType::Triangle).to_rgb8();

    let samples: Vec<OkLab> = small
        .pixels()
        .step_by(2)
        .map(|p| rgb_to_oklab(p[0], p[1], p[2]))
        .collect();
    if samples.is_empty() {
        return Err("Imagen vacía".into());
    }

    // Deterministic k-means (k = 8, 12 iterations) in OKLab
    const K: usize = 8;
    let step = (samples.len() / K).max(1);
    let mut centroids: Vec<OkLab> = (0..K).map(|i| samples[(i * step).min(samples.len() - 1)]).collect();
    let mut counts = [0usize; K];

    for _ in 0..12 {
        let mut sums = [OkLab { l: 0.0, a: 0.0, b: 0.0 }; K];
        counts = [0usize; K];
        for &s in &samples {
            let mut best = 0;
            let mut best_d = f32::MAX;
            for (i, c) in centroids.iter().enumerate() {
                let d = s.dist2(*c);
                if d < best_d {
                    best_d = d;
                    best = i;
                }
            }
            sums[best].l += s.l;
            sums[best].a += s.a;
            sums[best].b += s.b;
            counts[best] += 1;
        }
        for i in 0..K {
            if counts[i] > 0 {
                let inv = 1.0 / counts[i] as f32;
                centroids[i] = OkLab {
                    l: sums[i].l * inv,
                    a: sums[i].a * inv,
                    b: sums[i].b * inv,
                };
            }
        }
    }

    let mut ranked: Vec<(OkLab, usize)> = centroids
        .into_iter()
        .zip(counts)
        .filter(|(_, c)| *c > 0)
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));

    // Base hue from most dominant cluster (clamped saturation so UI stays calm)
    let dom = ranked[0].0;
    let dom_hue = dom.hue();
    let dom_c = dom.chroma().clamp(0.01, 0.032);

    // Pick vivid accents separated by hue
    let mut by_chroma = ranked.clone();
    by_chroma.sort_by(|a, b| {
        let sa = a.0.chroma() * (0.45 + a.0.l.clamp(0.0, 1.0));
        let sb = b.0.chroma() * (0.45 + b.0.l.clamp(0.0, 1.0));
        sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut accent_lab = by_chroma[0].0;
    if accent_lab.chroma() < 0.06 {
        accent_lab = OkLab {
            l: if light { 0.52 } else { 0.72 },
            a: 0.13 * dom_hue.cos(),
            b: 0.13 * dom_hue.sin(),
        };
    }
    let accent_hue = accent_lab.hue();
    let accent2_lab = by_chroma
        .iter()
        .skip(1)
        .find(|(c, _)| hue_diff(c.hue(), accent_hue) > 0.65 && c.chroma() > 0.04)
        .map(|(c, _)| *c)
        .unwrap_or_else(|| {
            let h2 = accent_hue + 0.9;
            OkLab {
                l: if light { 0.54 } else { 0.78 },
                a: 0.12 * h2.cos(),
                b: 0.12 * h2.sin(),
            }
        });

    let (bg, surface, surface_alt, fg, muted, shadow, green, blue, red) = if light {
        let bg = oklab_to_hex(OkLab {
            l: 0.955,
            a: dom_c * 0.45 * dom_hue.cos(),
            b: dom_c * 0.45 * dom_hue.sin(),
        });
        let surface = oklab_to_hex(OkLab {
            l: 0.915,
            a: dom_c * 0.55 * dom_hue.cos(),
            b: dom_c * 0.55 * dom_hue.sin(),
        });
        let surface_alt = oklab_to_hex(OkLab {
            l: 0.865,
            a: dom_c * 0.65 * dom_hue.cos(),
            b: dom_c * 0.65 * dom_hue.sin(),
        });
        let fg = oklab_to_hex(OkLab {
            l: 0.24,
            a: dom_c * 0.35 * dom_hue.cos(),
            b: dom_c * 0.35 * dom_hue.sin(),
        });
        let muted = mix(&fg, &bg, 0.40);
        let shadow = mix(&bg, "#000000", 0.16);
        (
            bg,
            surface,
            surface_alt,
            fg,
            muted,
            shadow,
            "#467a56".into(),
            "#3e6d8f".into(),
            "#b84a4a".into(),
        )
    } else {
        let bg = oklab_to_hex(OkLab {
            l: 0.20,
            a: dom_c * dom_hue.cos(),
            b: dom_c * dom_hue.sin(),
        });
        let surface = oklab_to_hex(OkLab {
            l: 0.26,
            a: dom_c * 1.15 * dom_hue.cos(),
            b: dom_c * 1.15 * dom_hue.sin(),
        });
        let surface_alt = oklab_to_hex(OkLab {
            l: 0.32,
            a: dom_c * 1.2 * dom_hue.cos(),
            b: dom_c * 1.2 * dom_hue.sin(),
        });
        let fg = oklab_to_hex(OkLab {
            l: 0.94,
            a: dom_c * 0.28 * dom_hue.cos(),
            b: dom_c * 0.28 * dom_hue.sin(),
        });
        let muted = mix(&bg, &fg, 0.56);
        let shadow = mix(&bg, "#000000", 0.52);
        (
            bg,
            surface,
            surface_alt,
            fg,
            muted,
            shadow,
            "#7ec49c".into(),
            "#7fb4e8".into(),
            "#e06c75".into(),
        )
    };

    let target_l = if light { 0.52 } else { 0.74 };
    let clamp_c = |lab: OkLab| {
        let c = lab.chroma().clamp(0.09, 0.16);
        let h = lab.hue();
        OkLab {
            l: target_l,
            a: c * h.cos(),
            b: c * h.sin(),
        }
    };

    let accent = ensure_contrast(clamp_c(accent_lab), &bg, light, 3.8);
    let accent2 = ensure_contrast(clamp_c(accent2_lab), &bg, light, 3.6);
    let file_label = wallpaper
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("wallpaper");

    Ok(Palette {
        name: if light { "dynamic-light".into() } else { "dynamic-dark".into() },
        label: format!(
            "Dinámico {} ({})",
            if light { "Claro" } else { "Oscuro" },
            file_label
        ),
        is_light: light,
        bg,
        surface,
        surface_alt,
        fg,
        muted,
        accent: accent.clone(),
        accent2,
        green,
        blue,
        red,
        border: accent,
        shadow,
        default_wallpaper: None,
    })
}
