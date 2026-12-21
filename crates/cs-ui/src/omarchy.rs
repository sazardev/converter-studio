//! Omarchy UI theme inheritance.
//!
//! On Omarchy systems the active desktop theme lives in a flat `colors.toml`
//! at `$XDG_STATE_HOME/omarchy/current/theme/colors.toml` (or the legacy
//! `~/.config/omarchy/current/theme/colors.toml`). This module parses that
//! palette, adapts it into a complete flat [`AppTheme`] for both dark and light
//! themes, and enforces WCAG AA contrast on text, semantic and focus tokens so
//! the inherited theme stays readable and calm instead of copying terminal
//! colors verbatim.

use std::path::{Path, PathBuf};

use directories::BaseDirs;

use crate::{AppColors, AppTheme, ThemeError, contrast_ratio, parse_hex, relative_luminance};

/// Reserved app theme id that follows the current Omarchy theme.
pub const OMARCHY_THEME_NAME: &str = "omarchy";

const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];
const DARK_INK: [u8; 3] = [0x17, 0x12, 0x0F];

/// Raw palette parsed from an Omarchy `colors.toml` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OmarchyPalette {
    /// `"dark"` or `"light"` (inferred from the background when absent).
    pub mode: String,
    pub accent: String,
    pub selection: Option<String>,
    pub muted: Option<String>,
    pub background: String,
    pub dark_background: Option<String>,
    pub darker_background: Option<String>,
    pub lighter_background: Option<String>,
    pub foreground: String,
    pub dark_foreground: Option<String>,
    pub light_foreground: Option<String>,
    pub bright_foreground: Option<String>,
    pub red: Option<String>,
    pub yellow: Option<String>,
    pub orange: Option<String>,
    pub green: Option<String>,
    pub cyan: Option<String>,
    pub blue: Option<String>,
    pub magenta: Option<String>,
    pub brown: Option<String>,
    pub bright_red: Option<String>,
    pub bright_yellow: Option<String>,
    pub bright_green: Option<String>,
    pub bright_cyan: Option<String>,
    pub bright_blue: Option<String>,
    pub bright_magenta: Option<String>,
}

impl OmarchyPalette {
    /// Whether the source theme declares itself dark.
    pub fn is_dark(&self) -> bool {
        self.mode != "light"
    }
}

/// A detected Omarchy theme ready to be adapted into an [`AppTheme`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OmarchyTheme {
    /// Theme slug (`mecha-green`, `flexoki-light`, …).
    pub name: String,
    /// `colors.toml` path that was read.
    pub source: PathBuf,
    /// Parsed desktop palette.
    pub palette: OmarchyPalette,
}

impl OmarchyTheme {
    /// Detect the currently applied Omarchy theme from the standard locations.
    pub fn load_current() -> Result<Self, ThemeError> {
        let dirs = BaseDirs::new().ok_or_else(|| {
            ThemeError::Invalid("could not resolve the home directory".to_owned())
        })?;
        Self::load_from_roots(dirs.state_dir(), Some(dirs.config_dir()))
    }

    /// Detect from explicit state/config roots (used by tests).
    pub fn load_from_roots(
        state_dir: Option<&Path>,
        config_dir: Option<&Path>,
    ) -> Result<Self, ThemeError> {
        let mut candidates = Vec::new();
        for root in [state_dir, config_dir].into_iter().flatten() {
            let omarchy = root.join("omarchy");
            let colors = omarchy.join("current/theme/colors.toml");
            if colors.is_file() {
                let name = read_theme_name(&omarchy).unwrap_or_default();
                candidates.push((colors, name));
            }
        }
        if candidates.is_empty()
            && let Some(root) = state_dir
        {
            // Some setups only keep the name in state and the theme files in
            // `~/.config/omarchy/themes/<name>/colors.toml`.
            let omarchy_state = root.join("omarchy");
            if let Some(name) = read_theme_name(&omarchy_state)
                && let Some(config) = config_dir
            {
                let colors = config
                    .join("omarchy/themes")
                    .join(&name)
                    .join("colors.toml");
                if colors.is_file() {
                    candidates.push((colors, name));
                }
            }
        }
        let Some((colors, name)) = candidates.into_iter().next() else {
            return Err(ThemeError::Invalid(
                "Omarchy theme colors.toml was not found".to_owned(),
            ));
        };
        Self::load_from_colors(&colors, if name.is_empty() { None } else { Some(&name) })
    }

    /// Read a `colors.toml` file directly.
    pub fn load_from_colors(path: &Path, name: Option<&str>) -> Result<Self, ThemeError> {
        let raw = std::fs::read_to_string(path).map_err(|source| ThemeError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        let palette = parse_colors_toml(&raw)?;
        let name = name
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| {
                path.parent()
                    .and_then(Path::file_name)
                    .and_then(|n| n.to_str())
                    .unwrap_or("omarchy")
                    .to_owned()
            });
        Ok(Self {
            name,
            source: path.to_path_buf(),
            palette,
        })
    }

    /// Adapt the desktop palette into a complete flat app theme.
    pub fn app_theme(&self) -> AppTheme {
        AppTheme {
            name: OMARCHY_THEME_NAME.to_owned(),
            label: "Omarchy".to_owned(),
            dark: self.palette.is_dark(),
            radius: 6,
            colors: adapt_palette(&self.palette),
        }
    }
}

/// Resolve the current Omarchy theme into an app theme, falling back to the
/// Paper colors when Omarchy is not installed.
pub fn current_app_theme() -> AppTheme {
    match OmarchyTheme::load_current() {
        Ok(theme) => theme.app_theme(),
        Err(_) => {
            let mut fallback = AppTheme::paper();
            fallback.name = OMARCHY_THEME_NAME.to_owned();
            fallback.label = "Omarchy".to_owned();
            fallback
        },
    }
}

/// Whether an Omarchy theme can currently be detected.
pub fn available() -> bool {
    OmarchyTheme::load_current().is_ok()
}

fn read_theme_name(omarchy_dir: &Path) -> Option<String> {
    for candidate in [
        omarchy_dir.join("current/theme.name"),
        omarchy_dir.join("current/theme/theme.name"),
    ] {
        if let Ok(raw) = std::fs::read_to_string(&candidate) {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_owned());
            }
        }
    }
    None
}

/// Parse the flat `key = "value"` subset used by Omarchy `colors.toml`.
pub fn parse_colors_toml(raw: &str) -> Result<OmarchyPalette, ThemeError> {
    let mut values = std::collections::BTreeMap::<String, String>::new();
    for line in raw.trim_start_matches('\u{feff}').lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let value = parse_toml_value(value.trim());
        if !value.is_empty() {
            values.insert(key.to_owned(), value);
        }
    }

    let required = |key: &str| -> Result<String, ThemeError> {
        let value = values.get(key).ok_or_else(|| {
            ThemeError::Invalid(format!("Omarchy colors.toml is missing `{key}`"))
        })?;
        let normalized = normalized_hex(value).ok_or_else(|| {
            ThemeError::Invalid(format!("Omarchy colors.toml has invalid `{key}`: {value}"))
        })?;
        Ok(normalized)
    };

    let background = required("background")?;
    let foreground = required("foreground")?;
    let accent = required("accent")?;
    let optional =
        |key: &str| -> Option<String> { values.get(key).and_then(|value| normalized_hex(value)) };
    let inferred_dark = parse_hex(&background)
        .map(|rgb| relative_luminance(rgb) < 0.45)
        .unwrap_or(true);
    let mode = match values.get("mode").map(String::as_str) {
        Some("light") => "light".to_owned(),
        Some("dark") => "dark".to_owned(),
        _ if inferred_dark => "dark".to_owned(),
        _ => "light".to_owned(),
    };

    Ok(OmarchyPalette {
        mode,
        accent,
        selection: optional("selection"),
        muted: optional("muted"),
        background,
        dark_background: optional("dark_background"),
        darker_background: optional("darker_background"),
        lighter_background: optional("lighter_background"),
        foreground,
        dark_foreground: optional("dark_foreground"),
        light_foreground: optional("light_foreground"),
        bright_foreground: optional("bright_foreground"),
        red: optional("red"),
        yellow: optional("yellow"),
        orange: optional("orange"),
        green: optional("green"),
        cyan: optional("cyan"),
        blue: optional("blue"),
        magenta: optional("magenta"),
        brown: optional("brown"),
        bright_red: optional("bright_red"),
        bright_yellow: optional("bright_yellow"),
        bright_green: optional("bright_green"),
        bright_cyan: optional("bright_cyan"),
        bright_blue: optional("bright_blue"),
        bright_magenta: optional("bright_magenta"),
    })
}

fn parse_toml_value(raw: &str) -> String {
    let raw = raw.trim();
    if let Some(rest) = raw.strip_prefix('"') {
        return rest.split('"').next().unwrap_or_default().to_owned();
    }
    if let Some(rest) = raw.strip_prefix('\'') {
        return rest.split('\'').next().unwrap_or_default().to_owned();
    }
    raw.split('#').next().unwrap_or_default().trim().to_owned()
}

fn normalized_hex(raw: &str) -> Option<String> {
    let rgb = parse_hex(raw).ok()?;
    Some(to_hex(rgb))
}

fn to_hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

fn color_or(hex: &str, fallback: [u8; 3]) -> [u8; 3] {
    parse_hex(hex).unwrap_or(fallback)
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| -> u8 {
        let value = f32::from(x) * (1.0 - t) + f32::from(y) * t;
        value.round().clamp(0.0, 255.0) as u8
    };
    [
        channel(a[0], b[0]),
        channel(a[1], b[1]),
        channel(a[2], b[2]),
    ]
}

fn lighten(color: [u8; 3], t: f32) -> [u8; 3] {
    mix(color, WHITE, t)
}

fn darken(color: [u8; 3], t: f32) -> [u8; 3] {
    mix(color, BLACK, t)
}

/// Move `fg` toward white or black until it reaches `minimum` contrast on `bg`.
fn ensure_contrast(fg: [u8; 3], bg: [u8; 3], minimum: f32) -> [u8; 3] {
    if contrast_ratio(fg, bg) >= minimum {
        return fg;
    }
    let target = if relative_luminance(bg) < 0.5 {
        WHITE
    } else {
        BLACK
    };
    for step in 1..=50 {
        let candidate = mix(fg, target, step as f32 / 50.0);
        if contrast_ratio(candidate, bg) >= minimum {
            return candidate;
        }
    }
    target
}

fn ensure_against_all(fg: [u8; 3], backgrounds: &[[u8; 3]], minimum: f32) -> [u8; 3] {
    let mut out = fg;
    for _ in 0..6 {
        for bg in backgrounds {
            out = ensure_contrast(out, *bg, minimum);
        }
        if backgrounds
            .iter()
            .all(|bg| contrast_ratio(out, *bg) >= minimum)
        {
            break;
        }
    }
    out
}

fn pick_on(bg: [u8; 3]) -> [u8; 3] {
    if contrast_ratio(WHITE, bg) >= contrast_ratio(BLACK, bg) {
        WHITE
    } else {
        DARK_INK
    }
}

fn distinct_surface(base: [u8; 3], candidate: [u8; 3], fallback_anchor: [u8; 3]) -> [u8; 3] {
    if contrast_ratio(candidate, base) < 1.06 {
        mix(base, fallback_anchor, 0.10)
    } else {
        candidate
    }
}

/// Adapt raw Omarchy colors into a complete, contrast-checked flat palette.
pub fn adapt_palette(palette: &OmarchyPalette) -> AppColors {
    let background = color_or(&palette.background, [0x14, 0x13, 0x11]);
    let foreground = color_or(&palette.foreground, [0xEE, 0xEB, 0xE3]);
    let accent_raw = color_or(&palette.accent, [0xD9, 0x6C, 0x4F]);
    let dark = palette.is_dark();

    if dark {
        let canvas = palette
            .darker_background
            .as_deref()
            .map_or_else(|| darken(background, 0.30), |hex| color_or(hex, background));
        let surface = background;
        let lighter = palette.lighter_background.as_deref().map_or_else(
            || mix(surface, foreground, 0.10),
            |hex| color_or(hex, surface),
        );
        let surface_alt = distinct_surface(surface, lighter, foreground);
        let field = mix(surface, surface_alt, 0.55);
        let hover = mix(surface_alt, foreground, 0.08);
        let selection = palette.selection.as_deref().map_or_else(
            || mix(surface_alt, accent_raw, 0.18),
            |hex| color_or(hex, surface_alt),
        );
        let selection = if relative_luminance(selection) > 0.45 {
            mix(surface_alt, selection, 0.35)
        } else {
            selection
        };
        let plain = palette
            .bright_foreground
            .as_deref()
            .map_or(foreground, |hex| color_or(hex, foreground));
        let text = ensure_against_all(plain, &[canvas, surface, surface_alt], 4.5);
        let muted_source = mix(
            foreground,
            palette
                .muted
                .as_deref()
                .map_or(foreground, |hex| color_or(hex, foreground)),
            0.42,
        );
        let text_muted = ensure_against_all(muted_source, &[canvas, surface, surface_alt], 4.5);
        let faint_source = palette.light_foreground.as_deref().map_or_else(
            || mix(foreground, surface, 0.35),
            |hex| color_or(hex, foreground),
        );
        let text_faint = ensure_against_all(faint_source, &[canvas, surface, surface_alt], 4.0);

        let accent = ensure_contrast(accent_raw, surface, 3.0);
        let accent_hover = lighten(accent, 0.12);
        let accent_text = pick_on(accent);

        let success_base = palette
            .bright_green
            .as_deref()
            .or(palette.green.as_deref())
            .map_or([0x6F, 0xBF, 0x91], |hex| color_or(hex, [0x6F, 0xBF, 0x91]));
        let warning_base = palette
            .bright_yellow
            .as_deref()
            .or(palette.yellow.as_deref())
            .or(palette.orange.as_deref())
            .map_or([0xE0, 0xA0, 0x50], |hex| color_or(hex, [0xE0, 0xA0, 0x50]));
        let danger_base = palette
            .bright_red
            .as_deref()
            .or(palette.red.as_deref())
            .map_or([0xF0, 0x8A, 0x7E], |hex| color_or(hex, [0xF0, 0x8A, 0x7E]));
        let info_base = palette
            .bright_blue
            .as_deref()
            .or(palette.blue.as_deref())
            .or(palette.bright_cyan.as_deref())
            .or(palette.cyan.as_deref())
            .map_or([0x7F, 0xB2, 0xE5], |hex| color_or(hex, [0x7F, 0xB2, 0xE5]));
        let focus_base = palette
            .bright_blue
            .as_deref()
            .or(palette.blue.as_deref())
            .map_or(accent, |hex| color_or(hex, accent));

        AppColors {
            canvas: to_hex(canvas),
            surface: to_hex(surface),
            surface_alt: to_hex(surface_alt),
            field: to_hex(field),
            hover: to_hex(hover),
            selection: to_hex(selection),
            text: to_hex(text),
            text_muted: to_hex(text_muted),
            text_faint: to_hex(text_faint),
            accent: to_hex(accent),
            accent_hover: to_hex(accent_hover),
            accent_text: to_hex(accent_text),
            success: to_hex(ensure_contrast(success_base, surface, 3.0)),
            warning: to_hex(ensure_contrast(warning_base, surface, 3.0)),
            danger: to_hex(ensure_contrast(danger_base, surface, 3.0)),
            info: to_hex(ensure_contrast(info_base, surface, 3.0)),
            focus: to_hex(ensure_contrast(focus_base, canvas, 3.0)),
        }
    } else {
        let canvas_raw = palette.dark_background.as_deref().map_or_else(
            || mix(background, foreground, 0.04),
            |hex| color_or(hex, background),
        );
        let canvas = if contrast_ratio(canvas_raw, background) < 1.03 {
            mix(background, foreground, 0.05)
        } else {
            canvas_raw
        };
        let surface = background;
        let alt_raw = palette
            .darker_background
            .as_deref()
            .or(palette.lighter_background.as_deref())
            .map_or_else(
                || mix(surface, foreground, 0.09),
                |hex| color_or(hex, surface),
            );
        let surface_alt = if contrast_ratio(alt_raw, surface) < 1.08 {
            mix(surface, foreground, 0.11)
        } else {
            alt_raw
        };
        let field = mix(surface, canvas, 0.65);
        let hover = mix(surface_alt, foreground, 0.06);
        let selection = palette.selection.as_deref().map_or_else(
            || mix(surface_alt, accent_raw, 0.16),
            |hex| color_or(hex, surface_alt),
        );
        let plain = palette
            .bright_foreground
            .as_deref()
            .unwrap_or(palette.foreground.as_str());
        let text_source = if relative_luminance(color_or(plain, foreground))
            > relative_luminance(color_or(&palette.foreground, foreground))
        {
            color_or(&palette.foreground, foreground)
        } else {
            color_or(plain, foreground)
        };
        let text = ensure_against_all(text_source, &[canvas, surface, surface_alt], 4.5);
        let muted_source = palette.light_foreground.as_deref().map_or_else(
            || mix(foreground, background, 0.28),
            |hex| mix(color_or(hex, foreground), background, 0.18),
        );
        let text_muted = ensure_against_all(muted_source, &[canvas, surface, surface_alt], 4.5);
        let faint_source = mix(foreground, background, 0.45);
        let text_faint = ensure_against_all(faint_source, &[canvas, surface, surface_alt], 4.0);

        let accent = ensure_contrast(accent_raw, surface, 3.0);
        let accent_hover = darken(accent, 0.12);
        let accent_text = pick_on(accent);

        let success_base = palette
            .green
            .as_deref()
            .or(palette.bright_green.as_deref())
            .map_or([0x2F, 0x6B, 0x4F], |hex| color_or(hex, [0x2F, 0x6B, 0x4F]));
        let warning_base = palette
            .orange
            .as_deref()
            .or(palette.yellow.as_deref())
            .map_or([0x8A, 0x52, 0x00], |hex| color_or(hex, [0x8A, 0x52, 0x00]));
        let danger_base = palette
            .red
            .as_deref()
            .map_or([0xA9, 0x2C, 0x24], |hex| color_or(hex, [0xA9, 0x2C, 0x24]));
        let info_base = palette
            .blue
            .as_deref()
            .or(palette.cyan.as_deref())
            .map_or([0x2C, 0x5F, 0x98], |hex| color_or(hex, [0x2C, 0x5F, 0x98]));
        let focus_base = palette
            .blue
            .as_deref()
            .map_or(accent, |hex| color_or(hex, accent));

        AppColors {
            canvas: to_hex(canvas),
            surface: to_hex(surface),
            surface_alt: to_hex(surface_alt),
            field: to_hex(field),
            hover: to_hex(hover),
            selection: to_hex(selection),
            text: to_hex(text),
            text_muted: to_hex(text_muted),
            text_faint: to_hex(text_faint),
            accent: to_hex(accent),
            accent_hover: to_hex(accent_hover),
            accent_text: to_hex(accent_text),
            success: to_hex(ensure_contrast(success_base, surface, 3.0)),
            warning: to_hex(ensure_contrast(warning_base, surface, 3.0)),
            danger: to_hex(ensure_contrast(danger_base, surface, 3.0)),
            info: to_hex(ensure_contrast(info_base, surface, 3.0)),
            focus: to_hex(ensure_contrast(focus_base, canvas, 3.0)),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    const MECHA_GREEN: &str = r##"
        # Mecha Green — olive drab and amber.
        mode = "dark"
        accent = "#f2c84b"
        selection = "#2e351c"
        muted = "#737c58"
        background = "#0e1009"
        dark_background = "#090b06"
        darker_background = "#050603"
        lighter_background = "#1a1e11"
        foreground = "#d8d9b4"
        dark_foreground = "#7e8662"
        light_foreground = "#bcc09a"
        bright_foreground = "#f2efcf"
        red = "#c85b47"
        yellow = "#e8c35a"
        orange = "#d9923f"
        green = "#9dae5c"
        cyan = "#7fa89a"
        blue = "#6f9099"
        magenta = "#b47e8b"
        bright_red = "#e2725a"
        bright_yellow = "#ffd76b"
        bright_green = "#c3d47c"
        bright_blue = "#97b7bf"
        hyprland_active_border = "rgba(f2c84bee) rgba(9dae5cee) 45deg"
    "##;

    const CATPPUCCIN: &str = r##"
        mode = "dark"
        accent = "#89b4fa"
        selection = "#45475a"
        muted = "#585b70"
        background = "#1e1e2e"
        dark_background = "#161622"
        darker_background = "#101019"
        lighter_background = "#313244"
        foreground = "#cdd6f4"
        light_foreground = "#bac2de"
        bright_foreground = "#cdd6f4"
        red = "#f38ba8"
        yellow = "#f9e2af"
        orange = "#f6b6ab"
        green = "#a6e3a1"
        cyan = "#94e2d5"
        blue = "#89b4fa"
        magenta = "#f5c2e7"
    "##;

    const FLEXOKI_LIGHT: &str = r##"
        mode = "light"
        accent = "#205EA6"
        selection = "#CECDC3"
        muted = "#B7B5AC"
        background = "#FFFCF0"
        dark_background = "#f2efe4"
        darker_background = "#e5e2d8"
        lighter_background = "#E6E4D9"
        foreground = "#100F0F"
        dark_foreground = "#878580"
        light_foreground = "#403E3C"
        bright_foreground = "#100F0F"
        red = "#D14D41"
        yellow = "#D0A215"
        orange = "#d0772b"
        green = "#879A39"
        cyan = "#3AA99F"
        blue = "#205EA6"
    "##;

    const LATTE_LIGHT: &str = r##"
        mode = "light"
        accent = "#1e66f5"
        selection = "#ccd0da"
        muted = "#acb0be"
        background = "#eff1f5"
        dark_background = "#e3e4e8"
        darker_background = "#d7d8dc"
        lighter_background = "#dce0e8"
        foreground = "#4c4f69"
        dark_foreground = "#9ca0b0"
        light_foreground = "#5c5f77"
        bright_foreground = "#4c4f69"
        red = "#d20f39"
        yellow = "#df8e1d"
        orange = "#d84e2b"
        green = "#40a02b"
        cyan = "#179299"
        blue = "#1e66f5"
    "##;

    fn theme_from(raw: &str, name: &str) -> AppTheme {
        let palette = parse_colors_toml(raw).unwrap();
        OmarchyTheme {
            name: name.to_owned(),
            source: PathBuf::from(format!("/tmp/{name}/colors.toml")),
            palette,
        }
        .app_theme()
    }

    #[test]
    fn parses_quoted_values_and_inline_comments() {
        let palette = parse_colors_toml(MECHA_GREEN).unwrap();
        assert_eq!(palette.mode, "dark");
        assert_eq!(palette.accent, "#F2C84B");
        assert_eq!(palette.background, "#0E1009");
        assert!(palette.is_dark());
        assert_eq!(palette.bright_yellow.as_deref(), Some("#FFD76B"));
        assert_eq!(palette.light_foreground.as_deref(), Some("#BCC09A"));
    }

    #[test]
    fn requires_core_colors() {
        assert!(parse_colors_toml("mode = \"dark\"\n").is_err());
        assert!(
            parse_colors_toml("background = \"nope\"\nforeground = \"#fff\"\naccent = \"#fff\"\n")
                .is_err()
        );
    }

    #[test]
    fn adapts_dark_themes_with_accessible_contrast() {
        for (raw, name) in [(MECHA_GREEN, "mecha-green"), (CATPPUCCIN, "catppuccin")] {
            let theme = theme_from(raw, name);
            assert_eq!(theme.name, OMARCHY_THEME_NAME);
            assert!(theme.dark);
            assert_eq!(theme.label, "Omarchy");
            theme.validate().unwrap();
            let issues = theme.contrast_issues();
            assert!(issues.is_empty(), "{name} contrast issues: {issues:?}");
            assert_ne!(theme.colors.canvas, theme.colors.surface);
            assert_ne!(theme.colors.surface, theme.colors.surface_alt);
        }
    }

    #[test]
    fn adapts_light_themes_with_accessible_contrast() {
        for (raw, name) in [
            (FLEXOKI_LIGHT, "flexoki-light"),
            (LATTE_LIGHT, "catppuccin-latte"),
        ] {
            let theme = theme_from(raw, name);
            assert!(!theme.dark);
            theme.validate().unwrap();
            let issues = theme.contrast_issues();
            assert!(issues.is_empty(), "{name} contrast issues: {issues:?}");
            let surface = parse_hex(&theme.colors.surface).unwrap();
            assert!(
                relative_luminance(surface) > 0.6,
                "{name} should stay light"
            );
            assert_ne!(theme.colors.canvas, theme.colors.surface);
            assert_ne!(theme.colors.surface, theme.colors.surface_alt);
        }
    }

    #[test]
    fn detects_current_theme_from_state_root() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state");
        let theme_dir = state.join("omarchy/current/theme");
        std::fs::create_dir_all(&theme_dir).unwrap();
        std::fs::write(theme_dir.join("colors.toml"), MECHA_GREEN).unwrap();
        std::fs::write(state.join("omarchy/current/theme.name"), "mecha-green\n").unwrap();

        let detected = OmarchyTheme::load_from_roots(Some(&state), None).unwrap();
        assert_eq!(detected.name, "mecha-green");
        assert_eq!(detected.palette.accent, "#F2C84B");
        assert!(detected.source.ends_with("colors.toml"));
    }

    #[test]
    fn loads_legacy_config_theme_and_name_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config");
        let theme_dir = config.join("omarchy/current/theme");
        std::fs::create_dir_all(&theme_dir).unwrap();
        std::fs::write(theme_dir.join("colors.toml"), FLEXOKI_LIGHT).unwrap();

        let detected = OmarchyTheme::load_from_roots(None, Some(&config)).unwrap();
        assert!(!detected.palette.is_dark());
        assert_eq!(detected.name, "theme");
        assert!(OmarchyTheme::load_from_roots(None, Some(&dir.path().join("missing"))).is_err());
    }

    #[test]
    fn load_from_colors_uses_explicit_name() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("colors.toml");
        std::fs::write(&path, MECHA_GREEN).unwrap();
        let theme = OmarchyTheme::load_from_colors(&path, Some("mecha-green")).unwrap();
        assert_eq!(theme.name, "mecha-green");
        assert_eq!(theme.app_theme().label, "Omarchy");
    }
}
