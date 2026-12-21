//! Converter Studio visual system: flat design tokens, builtin app themes,
//! custom theme storage, and accessibility checks.
//!
//! The design language is intentionally strict: **no shadows, no gradients,
//! no decorative borders, no 3D**. Hierarchy comes from tonal surface steps,
//! spacing, typography, and a single accent. Focus rings remain for keyboard
//! accessibility.

#![allow(
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::module_name_repetitions
)]

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use cs_domain::{DomainError, atomic_write};

pub mod omarchy;

/// Current theme file schema version.
pub const THEME_SCHEMA_VERSION: u32 = 1;
/// File extension for custom app themes.
pub const THEME_EXTENSION: &str = "theme.json";

/// Complete flat palette for the application chrome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppColors {
    /// Window background behind all content.
    pub canvas: String,
    /// Primary content panels (sidebar, main sheet).
    pub surface: String,
    /// Secondary tonal blocks (selected rows, inputs, chips).
    pub surface_alt: String,
    /// Editable field background (flat, no border).
    pub field: String,
    /// Hover background.
    pub hover: String,
    /// Selection background.
    pub selection: String,
    /// Primary text.
    pub text: String,
    /// Secondary text (must stay AA on canvas/surface).
    pub text_muted: String,
    /// Decorative/tertiary text (large or non-essential).
    pub text_faint: String,
    /// Primary accent fill.
    pub accent: String,
    /// Accent hover fill.
    pub accent_hover: String,
    /// Text on accent fills.
    pub accent_text: String,
    /// Success semantics.
    pub success: String,
    /// Warning semantics.
    pub warning: String,
    /// Danger/error semantics.
    pub danger: String,
    /// Informational semantics.
    pub info: String,
    /// Keyboard focus ring.
    pub focus: String,
}

/// A flat application theme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppTheme {
    /// File-selection identifier (slug).
    pub name: String,
    /// Human label shown in the picker.
    pub label: String,
    /// Whether the theme is dark.
    pub dark: bool,
    /// Corner radius in logical pixels. Flat design still allows a small
    /// radius for controls; set to 0 for square corners.
    pub radius: u8,
    /// Flat color tokens.
    pub colors: AppColors,
}

impl AppTheme {
    /// Builtin light theme: warm paper, ink text, terracotta accent.
    pub fn paper() -> Self {
        Self {
            name: "paper".to_owned(),
            label: "Paper".to_owned(),
            dark: false,
            radius: 6,
            colors: AppColors {
                canvas: "#F4F1EA".to_owned(),
                surface: "#FBF9F4".to_owned(),
                surface_alt: "#ECE8DF".to_owned(),
                field: "#F0ECE4".to_owned(),
                hover: "#E7E2D8".to_owned(),
                selection: "#DDD6C9".to_owned(),
                text: "#1C1B18".to_owned(),
                text_muted: "#57534B".to_owned(),
                text_faint: "#6E685C".to_owned(),
                accent: "#A8402A".to_owned(),
                accent_hover: "#8F3522".to_owned(),
                accent_text: "#FFFFFF".to_owned(),
                success: "#2F6B4F".to_owned(),
                warning: "#8A5200".to_owned(),
                danger: "#A92C24".to_owned(),
                info: "#2C5F98".to_owned(),
                focus: "#1F5FBF".to_owned(),
            },
        }
    }

    /// Builtin dark theme: warm charcoal, bone text, coral accent.
    pub fn ink() -> Self {
        Self {
            name: "ink".to_owned(),
            label: "Ink".to_owned(),
            dark: true,
            radius: 6,
            colors: AppColors {
                canvas: "#141311".to_owned(),
                surface: "#1B1A17".to_owned(),
                surface_alt: "#23211D".to_owned(),
                field: "#201E1A".to_owned(),
                hover: "#2A2823".to_owned(),
                selection: "#35322C".to_owned(),
                text: "#EEEBE3".to_owned(),
                text_muted: "#ABA598".to_owned(),
                text_faint: "#8F897D".to_owned(),
                accent: "#D96C4F".to_owned(),
                accent_hover: "#E58267".to_owned(),
                accent_text: "#17120F".to_owned(),
                success: "#6FBF91".to_owned(),
                warning: "#E0A050".to_owned(),
                danger: "#F08A7E".to_owned(),
                info: "#7FB2E5".to_owned(),
                focus: "#8FB8FF".to_owned(),
            },
        }
    }

    /// All builtin app themes in picker order.
    pub fn builtin() -> Vec<Self> {
        vec![Self::paper(), Self::ink()]
    }

    /// Find a builtin theme by name.
    pub fn builtin_by_name(name: &str) -> Option<Self> {
        match name {
            "paper" => Some(Self::paper()),
            "ink" => Some(Self::ink()),
            _ => None,
        }
    }

    /// Whether a theme id is reserved (builtin or the inherited Omarchy slot).
    pub fn is_reserved_name(name: &str) -> bool {
        matches!(name, "paper" | "ink" | omarchy::OMARCHY_THEME_NAME)
    }

    /// Validate identifiers and every color token.
    pub fn validate(&self) -> Result<(), ThemeError> {
        if self.name.trim().is_empty()
            || !self
                .name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        {
            return Err(ThemeError::Invalid("theme name must be a slug".to_owned()));
        }
        if self.label.trim().is_empty() {
            return Err(ThemeError::Invalid("theme label is required".to_owned()));
        }
        for (token, value) in self.color_tokens() {
            parse_hex(value).map_err(|err| ThemeError::Invalid(format!("{token}: {err}")))?;
        }
        Ok(())
    }

    /// Iterate over `(token_name, hex)` pairs.
    pub fn color_tokens(&self) -> [(&'static str, &str); 17] {
        let c = &self.colors;
        [
            ("canvas", &c.canvas),
            ("surface", &c.surface),
            ("surface_alt", &c.surface_alt),
            ("field", &c.field),
            ("hover", &c.hover),
            ("selection", &c.selection),
            ("text", &c.text),
            ("text_muted", &c.text_muted),
            ("text_faint", &c.text_faint),
            ("accent", &c.accent),
            ("accent_hover", &c.accent_hover),
            ("accent_text", &c.accent_text),
            ("success", &c.success),
            ("warning", &c.warning),
            ("danger", &c.danger),
            ("info", &c.info),
            ("focus", &c.focus),
        ]
    }

    /// Parse a token to linearized sRGB components `[0..1]` for GPUI.
    pub fn rgb(&self, hex: &str) -> Result<[f32; 3], ThemeError> {
        let [r, g, b] = parse_hex(hex).map_err(ThemeError::Invalid)?;
        Ok([
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
        ])
    }

    /// WCAG contrast checks for key text/surface pairs.
    pub fn contrast_issues(&self) -> Vec<ContrastIssue> {
        let c = &self.colors;
        let pairs = [
            ("text on canvas", &c.text, &c.canvas, 4.5),
            ("text on surface", &c.text, &c.surface, 4.5),
            ("text on surface_alt", &c.text, &c.surface_alt, 4.5),
            ("muted text on canvas", &c.text_muted, &c.canvas, 4.5),
            ("muted text on surface", &c.text_muted, &c.surface, 4.5),
            (
                "muted text on surface_alt",
                &c.text_muted,
                &c.surface_alt,
                4.5,
            ),
            ("accent text on accent", &c.accent_text, &c.accent, 4.5),
            ("danger on surface", &c.danger, &c.surface, 3.0),
            ("success on surface", &c.success, &c.surface, 3.0),
            ("warning on surface", &c.warning, &c.surface, 3.0),
            ("focus on canvas", &c.focus, &c.canvas, 3.0),
        ];
        let mut issues = Vec::new();
        for (label, fg, bg, minimum) in pairs {
            if let (Ok(fg), Ok(bg)) = (parse_hex(fg), parse_hex(bg)) {
                let ratio = contrast_ratio(fg, bg);
                if ratio < minimum {
                    issues.push(ContrastIssue {
                        pair: label.to_owned(),
                        ratio,
                        minimum,
                    });
                }
            }
        }
        issues
    }

    /// Serialize as pretty JSON.
    pub fn to_json(&self) -> Result<String, ThemeError> {
        self.validate()?;
        serde_json::to_string_pretty(self).map_err(|e| ThemeError::Invalid(e.to_string()))
    }

    /// Parse JSON theme file.
    pub fn from_json(raw: &str) -> Result<Self, ThemeError> {
        #[derive(Deserialize)]
        struct File {
            #[serde(default)]
            schema_version: Option<u32>,
            #[serde(flatten)]
            theme: AppTheme,
        }
        let file: File =
            serde_json::from_str(raw).map_err(|e| ThemeError::Invalid(e.to_string()))?;
        if let Some(version) = file.schema_version
            && version != THEME_SCHEMA_VERSION
        {
            return Err(ThemeError::Invalid(format!(
                "unsupported theme schema version {version}"
            )));
        }
        file.theme.validate()?;
        Ok(file.theme)
    }
}

/// Contrast check failure.
#[derive(Debug, Clone, PartialEq)]
pub struct ContrastIssue {
    pub pair: String,
    pub ratio: f32,
    pub minimum: f32,
}

/// Theme errors.
#[derive(Debug)]
pub enum ThemeError {
    Invalid(String),
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl std::fmt::Display for ThemeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(message) => f.write_str(message),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl std::error::Error for ThemeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<DomainError> for ThemeError {
    fn from(value: DomainError) -> Self {
        match value {
            DomainError::Io { path, source } => Self::Io { path, source },
            other => Self::Invalid(other.to_string()),
        }
    }
}

/// Parse `#RGB` or `#RRGGBB`.
pub fn parse_hex(raw: &str) -> Result<[u8; 3], String> {
    let hex = raw.trim().trim_start_matches('#');
    let expanded = match hex.len() {
        3 => hex.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 => hex.to_owned(),
        _ => return Err(format!("invalid color `{raw}` (expected #RRGGBB)")),
    };
    let parse = |range: std::ops::Range<usize>| {
        u8::from_str_radix(&expanded[range], 16).map_err(|_| format!("invalid color `{raw}`"))
    };
    Ok([parse(0..2)?, parse(2..4)?, parse(4..6)?])
}

/// WCAG relative luminance.
pub fn relative_luminance(rgb: [u8; 3]) -> f32 {
    fn channel(v: u8) -> f32 {
        let s = f32::from(v) / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(rgb[0]) + 0.7152 * channel(rgb[1]) + 0.0722 * channel(rgb[2])
}

/// WCAG contrast ratio between two colors.
pub fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (light, dark) = if la >= lb { (la, lb) } else { (lb, la) };
    (light + 0.05) / (dark + 0.05)
}

/// Store for custom app themes.
#[derive(Debug, Clone)]
pub struct ThemeStore {
    dir: PathBuf,
}

impl ThemeStore {
    /// Create a store rooted at `dir` (created on first save).
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Store using the platform user config directory.
    pub fn platform() -> Result<Self, ThemeError> {
        Ok(Self::new(cs_domain::settings::user_themes_dir()?))
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path_for(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{name}.{THEME_EXTENSION}"))
    }

    /// List custom themes sorted by name.
    pub fn list_custom(&self) -> Vec<AppTheme> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut themes = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json")
                || !path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.ends_with(&format!(".{THEME_EXTENSION}")))
            {
                continue;
            }
            if let Ok(raw) = std::fs::read_to_string(&path)
                && let Ok(theme) = AppTheme::from_json(&raw)
                && !AppTheme::is_reserved_name(&theme.name)
            {
                themes.push(theme);
            }
        }
        themes.sort_by(|a, b| a.name.cmp(&b.name));
        themes
    }

    /// Every available theme: Paper, Ink, the live Omarchy slot, then custom.
    pub fn list_all(&self) -> Vec<AppTheme> {
        let mut all = AppTheme::builtin();
        all.push(omarchy::current_app_theme());
        all.extend(self.list_custom());
        all
    }

    /// Resolve a theme id, falling back to `paper`.
    pub fn resolve(&self, name: &str) -> AppTheme {
        if name == omarchy::OMARCHY_THEME_NAME {
            return omarchy::current_app_theme();
        }
        if let Some(theme) = AppTheme::builtin_by_name(name) {
            return theme;
        }
        self.list_custom()
            .into_iter()
            .find(|t| t.name == name)
            .unwrap_or_else(AppTheme::paper)
    }

    /// Save a custom theme atomically.
    pub fn save_custom(&self, theme: &AppTheme) -> Result<PathBuf, ThemeError> {
        if AppTheme::is_reserved_name(&theme.name) {
            return Err(ThemeError::Invalid(format!(
                "`{}` is a reserved theme name",
                theme.name
            )));
        }
        let json = theme.to_json()?;
        let wrapped = format!(
            "{{\n  \"schema_version\": {THEME_SCHEMA_VERSION},\n{}\n",
            &json[1..]
        );
        let path = self.path_for(&theme.name);
        atomic_write(&path, wrapped.as_bytes()).map_err(ThemeError::from)?;
        Ok(path)
    }

    /// Delete a custom theme.
    pub fn delete_custom(&self, name: &str) -> Result<(), ThemeError> {
        let path = self.path_for(name);
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(source) => Err(ThemeError::Io { path, source }),
        }
    }

    /// Import a `.theme.json` file, renaming on conflicts unless `overwrite`.
    pub fn import(&self, source: &Path, overwrite: bool) -> Result<AppTheme, ThemeError> {
        let raw = std::fs::read_to_string(source).map_err(|source_err| ThemeError::Io {
            path: source.to_path_buf(),
            source: source_err,
        })?;
        let theme = AppTheme::from_json(&raw)?;
        if !overwrite && self.path_for(&theme.name).exists() {
            return Err(ThemeError::Invalid(format!(
                "theme `{}` already exists",
                theme.name
            )));
        }
        self.save_custom(&theme)?;
        Ok(theme)
    }

    /// Export a theme (builtin or custom) to a JSON file.
    pub fn export(&self, name: &str, destination: &Path) -> Result<(), ThemeError> {
        let theme = self.resolve(name);
        let body = format!(
            "{{\n  \"schema_version\": {THEME_SCHEMA_VERSION},\n{}\n",
            &theme.to_json()?[1..]
        );
        atomic_write(destination, body.as_bytes()).map_err(ThemeError::from)
    }
}

/// Read a theme file from disk.
pub fn read_theme_file(path: &Path) -> Result<AppTheme, ThemeError> {
    let raw = std::fs::read_to_string(path).map_err(|source| ThemeError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    AppTheme::from_json(&raw)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn builtins_are_valid_and_accessible() {
        let mut themes = AppTheme::builtin();
        let omarchy = omarchy::current_app_theme();
        assert_eq!(omarchy.name, omarchy::OMARCHY_THEME_NAME);
        themes.push(omarchy);
        for theme in themes {
            theme.validate().unwrap();
            let issues = theme.contrast_issues();
            assert!(
                issues.is_empty(),
                "{:?} has contrast issues: {issues:?}",
                theme.name
            );
        }
        assert!(AppTheme::is_reserved_name("omarchy"));
    }

    #[test]
    fn parses_hex_colors() {
        assert_eq!(parse_hex("#fff").unwrap(), [255, 255, 255]);
        assert_eq!(parse_hex("1a56db").unwrap(), [0x1a, 0x56, 0xdb]);
        assert!(parse_hex("#12345").is_err());
        assert!(parse_hex("xyz").is_err());
    }

    #[test]
    fn contrast_ratio_matches_wcag_extremes() {
        assert!((contrast_ratio([0, 0, 0], [255, 255, 255]) - 21.0).abs() < 0.01);
        assert!((contrast_ratio([10, 20, 30], [10, 20, 30]) - 1.0).abs() < 0.001);
    }

    #[test]
    fn roundtrips_theme_json() {
        let mut theme = AppTheme::paper();
        theme.name = "brand".to_owned();
        theme.label = "Brand".to_owned();
        let json = theme.to_json().unwrap();
        assert_eq!(AppTheme::from_json(&json).unwrap(), theme);
    }

    #[test]
    fn rejects_invalid_theme_files() {
        assert!(AppTheme::from_json("{").is_err());
        let mut theme = AppTheme::paper();
        theme.name = "bad name!".to_owned();
        assert!(theme.to_json().is_err());
    }

    #[test]
    fn store_lists_saves_imports_exports_and_deletes() {
        let dir = tempfile::tempdir().unwrap();
        let store = ThemeStore::new(dir.path().join("themes"));
        let all = store.list_all();
        assert_eq!(all.len(), 3);
        assert_eq!(store.resolve("ink").name, "ink");
        assert_eq!(store.resolve("omarchy").name, "omarchy");
        assert_eq!(store.resolve("unknown").name, "paper");

        let mut custom = AppTheme::paper();
        custom.name = "sunset".to_owned();
        custom.label = "Sunset".to_owned();
        custom.colors.accent = "#8F3D1F".to_owned();
        let saved = store.save_custom(&custom).unwrap();
        assert!(saved.is_file());
        let loaded = store.resolve("sunset");
        assert_eq!(loaded, custom);

        // Builtin and reserved names cannot be shadowed.
        assert!(store.save_custom(&AppTheme::paper()).is_err());
        let mut reserved = AppTheme::paper();
        reserved.name = "omarchy".to_owned();
        assert!(store.save_custom(&reserved).is_err());

        let exported = dir.path().join("exported.theme.json");
        store.export("sunset", &exported).unwrap();
        let parsed = read_theme_file(&exported).unwrap();
        assert_eq!(parsed, custom);

        // Import under a new name.
        let mut renamed = custom.clone();
        renamed.name = "sunset-copy".to_owned();
        let imported_src = dir.path().join("copy.theme.json");
        std::fs::write(&imported_src, renamed.to_json().unwrap()).unwrap();
        let imported = store.import(&imported_src, false).unwrap();
        assert_eq!(imported.name, "sunset-copy");
        assert!(store.import(&imported_src, false).is_err());
        assert!(store.import(&imported_src, true).is_ok());

        store.delete_custom("sunset-copy").unwrap();
        store.delete_custom("sunset").unwrap();
        assert!(store.list_custom().is_empty());
    }
}
