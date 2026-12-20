//! `go-pretty-converter.yml` model mirroring the engine's config schema.
//!
//! Unknown keys are preserved in `extra` maps so saving a config from the app
//! never silently drops fields added by a newer engine.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;

use crate::{DomainError, atomic_write, io_err};

/// Default config file name discovered by the engine.
pub const CONFIG_FILE: &str = "go-pretty-converter.yml";

fn default_source() -> String {
    "book".to_owned()
}

fn default_output() -> String {
    "out.pdf".to_owned()
}

fn default_title() -> String {
    "Document".to_owned()
}

fn default_author() -> String {
    "go-pretty-converter".to_owned()
}

fn default_require_frontmatter() -> Vec<String> {
    vec!["id".to_owned(), "title".to_owned()]
}

fn default_true() -> bool {
    true
}

fn default_max_heading_depth() -> u32 {
    5
}

fn default_density() -> String {
    "normal".to_owned()
}

/// Engine configuration (`go-pretty-converter.yml`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    /// Book title.
    #[serde(default = "default_title")]
    pub title: String,
    /// Book subtitle.
    #[serde(default)]
    pub subtitle: String,
    /// Book author.
    #[serde(default = "default_author")]
    pub author: String,
    /// Source directory (relative to the project root unless absolute).
    #[serde(default = "default_source")]
    pub source: String,
    /// Default output path.
    #[serde(default = "default_output")]
    pub output: String,
    /// Builtin, custom, or `.theme.yml`/`.css` theme.
    #[serde(default)]
    pub theme: String,
    /// Custom CSS override path.
    #[serde(default)]
    pub css: String,
    /// Custom HTML template override path.
    #[serde(default)]
    pub template: String,
    /// Template variables for `{{key}}` substitution.
    #[serde(default)]
    pub vars: BTreeMap<String, String>,
    /// Lint options.
    #[serde(default)]
    pub lint: LintConfig,
    /// Render options.
    #[serde(default)]
    pub render: RenderConfig,
    /// Theme customization options.
    #[serde(default, rename = "theme_options")]
    pub theme_options: ThemeOptions,
    /// Unknown top-level keys preserved on save.
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            title: default_title(),
            subtitle: String::new(),
            author: default_author(),
            source: default_source(),
            output: default_output(),
            theme: String::new(),
            css: String::new(),
            template: String::new(),
            vars: BTreeMap::new(),
            lint: LintConfig::default(),
            render: RenderConfig::default(),
            theme_options: ThemeOptions::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// Lint configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LintConfig {
    #[serde(default = "default_require_frontmatter")]
    pub require_frontmatter: Vec<String>,
    #[serde(default = "default_true")]
    pub no_duplicate_ids: bool,
    #[serde(default = "default_max_heading_depth")]
    pub max_heading_depth: u32,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for LintConfig {
    fn default() -> Self {
        Self {
            require_frontmatter: default_require_frontmatter(),
            no_duplicate_ids: true,
            max_heading_depth: default_max_heading_depth(),
            extra: BTreeMap::new(),
        }
    }
}

/// Render configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct RenderConfig {
    #[serde(default)]
    pub timeout: String,
    #[serde(default)]
    pub paper: String,
    #[serde(default)]
    pub margin_top: String,
    #[serde(default)]
    pub margin_bottom: String,
    #[serde(default)]
    pub margin_left: String,
    #[serde(default)]
    pub margin_right: String,
    #[serde(default)]
    pub header_title: String,
    #[serde(default)]
    pub cover_image: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Theme customization options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeOptions {
    #[serde(default)]
    pub colors: ColorsConfig,
    #[serde(default)]
    pub fonts: FontsConfig,
    #[serde(default)]
    pub sections: SectionsConfig,
    #[serde(default = "default_density")]
    pub density: String,
    #[serde(default)]
    pub allow_network_fonts: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Default for ThemeOptions {
    fn default() -> Self {
        Self {
            colors: ColorsConfig::default(),
            fonts: FontsConfig::default(),
            sections: SectionsConfig::default(),
            density: default_density(),
            allow_network_fonts: false,
            extra: BTreeMap::new(),
        }
    }
}

/// Theme color overrides.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ColorsConfig {
    #[serde(default)]
    pub primary: String,
    #[serde(default)]
    pub accent: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub muted: String,
    #[serde(default, rename = "background")]
    pub bg: String,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Theme font overrides.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct FontsConfig {
    #[serde(default)]
    pub heading: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub google_fonts: Vec<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Section visibility overrides.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SectionsConfig {
    #[serde(default)]
    pub cover: Option<bool>,
    #[serde(default)]
    pub toc: Option<bool>,
    #[serde(default)]
    pub page_numbers: Option<bool>,
    #[serde(default)]
    pub header: Option<bool>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Config {
    /// Read a config from disk. Missing optional fields use engine defaults.
    pub fn load(path: &Path) -> Result<Self, DomainError> {
        let raw = std::fs::read_to_string(path).map_err(io_err(path))?;
        Self::from_yaml(&raw)
    }

    /// Read a config, returning defaults when the file does not exist.
    ///
    /// Malformed YAML is still an error.
    pub fn load_or_default(path: &Path) -> Result<Self, DomainError> {
        match std::fs::read_to_string(path) {
            Ok(raw) => Self::from_yaml(&raw),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(io_err(path)(err)),
        }
    }

    /// Parse YAML config text.
    pub fn from_yaml(yaml: &str) -> Result<Self, DomainError> {
        let mut cfg: Self =
            serde_yaml_ng::from_str(yaml).map_err(|e| DomainError::Parse(e.to_string()))?;
        if cfg.extra.is_empty() && cfg.source.is_empty() && cfg.title.is_empty() {
            // Completely empty YAML (`---` only or empty file) -> defaults.
            cfg = Self::default();
        }
        Ok(cfg)
    }

    /// Serialize the config to YAML.
    pub fn to_yaml(&self) -> Result<String, DomainError> {
        serde_yaml_ng::to_string(self).map_err(|e| DomainError::Parse(e.to_string()))
    }

    /// Save the config atomically.
    pub fn save(&self, path: &Path) -> Result<(), DomainError> {
        let yaml = self.to_yaml()?;
        atomic_write(path, yaml.as_bytes())
    }

    /// Resolve the source directory relative to the project root.
    pub fn resolve_source(&self, root: &Path) -> PathBuf {
        resolve_relative(root, &self.source)
    }

    /// Resolve the default output path relative to the project root.
    pub fn resolve_output(&self, root: &Path) -> PathBuf {
        resolve_relative(root, &self.output)
    }
}

/// Join relative paths against the root; absolute paths pass through.
pub fn resolve_relative(root: &Path, path: &str) -> PathBuf {
    let candidate = Path::new(path);
    if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn defaults_match_engine_defaults() {
        let cfg = Config::default();
        assert_eq!(cfg.source, "book");
        assert_eq!(cfg.output, "out.pdf");
        assert_eq!(cfg.title, "Document");
        assert_eq!(cfg.author, "go-pretty-converter");
        assert_eq!(cfg.lint.require_frontmatter, vec!["id", "title"]);
        assert!(cfg.lint.no_duplicate_ids);
        assert_eq!(cfg.lint.max_heading_depth, 5);
        assert_eq!(cfg.theme_options.density, "normal");
    }

    #[test]
    fn parses_partial_config_and_preserves_unknown_keys() {
        let yaml = r##"
title: "My Book"
source: docs
custom_future_field:
  enabled: true
theme_options:
  colors:
    primary: "#1a56db"
    unknown_color: "#fff"
  sections:
    cover: false
lint:
  max_heading_depth: 3
"##;
        let cfg = Config::from_yaml(yaml).unwrap();
        assert_eq!(cfg.title, "My Book");
        assert_eq!(cfg.author, "go-pretty-converter");
        assert_eq!(cfg.source, "docs");
        assert_eq!(cfg.theme_options.colors.primary, "#1a56db");
        assert_eq!(cfg.theme_options.sections.cover, Some(false));
        assert_eq!(cfg.lint.max_heading_depth, 3);
        assert!(cfg.lint.no_duplicate_ids);
        assert!(cfg.extra.contains_key("custom_future_field"));
        assert!(cfg.theme_options.colors.extra.contains_key("unknown_color"));

        let roundtrip = cfg.to_yaml().unwrap();
        let cfg2 = Config::from_yaml(&roundtrip).unwrap();
        assert_eq!(cfg, cfg2);
        assert!(roundtrip.contains("custom_future_field"));
        assert!(roundtrip.contains("unknown_color"));
    }

    #[test]
    fn empty_yaml_gives_defaults() {
        let cfg = Config::from_yaml("---\n").unwrap();
        assert_eq!(cfg, Config::default());
    }

    #[test]
    fn invalid_yaml_is_reported() {
        let err = Config::from_yaml("title: [unterminated").unwrap_err();
        assert!(matches!(err, DomainError::Parse(_)));
    }

    #[test]
    fn resolves_relative_and_absolute_paths() {
        let root = Path::new("/tmp/book");
        let mut cfg = Config::default();
        assert_eq!(cfg.resolve_source(root), PathBuf::from("/tmp/book/book"));
        assert_eq!(cfg.resolve_output(root), PathBuf::from("/tmp/book/out.pdf"));
        cfg.source = "/abs/src".to_owned();
        cfg.output = "dist/book.epub".to_owned();
        assert_eq!(cfg.resolve_source(root), PathBuf::from("/abs/src"));
        assert_eq!(
            cfg.resolve_output(root),
            PathBuf::from("/tmp/book/dist/book.epub")
        );
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(CONFIG_FILE);
        let cfg = Config {
            title: "Saved".to_owned(),
            vars: [("version".to_owned(), "1.0".to_owned())]
                .into_iter()
                .collect(),
            ..Config::default()
        };
        cfg.save(&path).unwrap();
        assert_eq!(Config::load(&path).unwrap(), cfg);
        assert_eq!(
            Config::load_or_default(&dir.path().join("missing.yml")).unwrap(),
            Config::default()
        );
    }
}
