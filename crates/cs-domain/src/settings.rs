//! App-wide persisted settings and platform directories.

use std::path::{Path, PathBuf};

use cs_i18n::Locale;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::{DomainError, atomic_write, io_err};

const QUALIFIER: &str = "dev";
const ORGANIZATION: &str = "sazardev";
const APPLICATION: &str = "converter-studio";

/// Return the platform config directory for Converter Studio.
pub fn user_config_dir() -> Result<PathBuf, DomainError> {
    ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION)
        .map(|dirs| dirs.config_dir().to_path_buf())
        .ok_or_else(|| {
            DomainError::Invalid("could not resolve the user config directory".to_owned())
        })
}

/// Return the platform data directory for Converter Studio.
pub fn user_data_dir() -> Result<PathBuf, DomainError> {
    ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION)
        .map(|dirs| dirs.data_dir().to_path_buf())
        .ok_or_else(|| DomainError::Invalid("could not resolve the user data directory".to_owned()))
}

/// Directory for user-created app themes.
pub fn user_themes_dir() -> Result<PathBuf, DomainError> {
    Ok(user_config_dir()?.join("themes"))
}

/// Return the user's home directory, when it can be resolved.
pub fn user_home_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf())
}

/// Persisted user settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// UI language tag (`en`, `es`).
    pub language: String,
    /// App theme id (`paper`, `ink`, or a custom theme name).
    pub app_theme: String,
    /// Save documents automatically after a short pause.
    pub autosave: bool,
    /// Writer editor text size in pixels (clamped by the app).
    pub editor_font_size: u32,
    /// Maximum unpinned revisions kept per project.
    pub history_max_versions: u32,
    /// Override path for the pretty-converter engine binary.
    pub engine_path: String,
    /// Override path for Chrome/Chromium.
    pub chrome_path: String,
    /// Override path for Calibre's ebook-convert.
    pub calibre_path: String,
    /// Whether the workspace drawer is collapsed.
    pub sidebar_collapsed: bool,
    /// Most recently opened project folders, newest first.
    pub recent_projects: Vec<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Locale::detect().code().to_owned(),
            app_theme: "paper".to_owned(),
            autosave: true,
            editor_font_size: 17,
            history_max_versions: 30,
            engine_path: String::new(),
            chrome_path: String::new(),
            calibre_path: String::new(),
            sidebar_collapsed: false,
            recent_projects: Vec::new(),
        }
    }
}

impl Settings {
    /// Resolve the persisted language.
    pub fn locale(&self) -> Locale {
        Locale::from_code(&self.language).unwrap_or_default()
    }

    /// Set the language from a locale.
    pub fn set_locale(&mut self, locale: Locale) {
        self.language = locale.code().to_owned();
    }

    /// Default settings file path.
    pub fn default_path() -> Result<PathBuf, DomainError> {
        Ok(user_config_dir()?.join("settings.json"))
    }

    /// Load settings from the default path, falling back to defaults.
    pub fn load() -> Self {
        match Self::default_path() {
            Ok(path) => Self::load_from(&path).unwrap_or_else(|err| {
                eprintln!("settings: failed to load {}: {err}", path.display());
                Self::default()
            }),
            Err(err) => {
                eprintln!("settings: {err}");
                Self::default()
            },
        }
    }

    /// Load settings from an explicit path.
    ///
    /// A corrupt file is backed up as `<name>.bak` and defaults are returned,
    /// so a bad edit never locks the user out of the app.
    pub fn load_from(path: &Path) -> Result<Self, DomainError> {
        match std::fs::read_to_string(path) {
            Ok(raw) => match serde_json::from_str::<Self>(&raw) {
                Ok(settings) => Ok(settings),
                Err(_) => {
                    let backup = path.with_extension("json.bak");
                    let _ = std::fs::copy(path, backup);
                    Ok(Self::default())
                },
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(io_err(path)(err)),
        }
    }

    /// Save to the default path.
    pub fn save(&self) -> Result<(), DomainError> {
        let path = Self::default_path()?;
        self.save_to(&path)
    }

    /// Save atomically to an explicit path.
    pub fn save_to(&self, path: &Path) -> Result<(), DomainError> {
        let json =
            serde_json::to_string_pretty(self).map_err(|e| DomainError::Parse(e.to_string()))?;
        atomic_write(path, json.as_bytes())
    }

    /// Record a project as most recently used.
    pub fn touch_recent(&mut self, root: &Path) {
        let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
        self.recent_projects.retain(|p| p != &root);
        self.recent_projects.insert(0, root);
        self.recent_projects.truncate(10);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn defaults_are_sensible() {
        let settings = Settings::default();
        assert!(["en", "es"].contains(&settings.language.as_str()));
        assert_eq!(settings.app_theme, "paper");
        assert!(settings.autosave);
        assert_eq!(settings.editor_font_size, 17);
        assert_eq!(settings.history_max_versions, 30);
        assert!(!settings.sidebar_collapsed);
        assert!(settings.recent_projects.is_empty());
    }

    #[test]
    fn roundtrips_and_formats_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut settings = Settings::default();
        settings.set_locale(Locale::Es);
        settings.app_theme = "ink".to_owned();
        settings.autosave = true;
        settings.history_max_versions = 5;
        settings.save_to(&path).unwrap();
        let loaded = Settings::load_from(&path).unwrap();
        assert_eq!(loaded, settings);
        assert_eq!(loaded.locale(), Locale::Es);
    }

    #[test]
    fn corrupt_file_returns_defaults_and_creates_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{not json").unwrap();
        let loaded = Settings::load_from(&path).unwrap();
        assert_eq!(loaded, Settings::default());
        assert!(path.with_extension("json.bak").exists());
    }

    #[test]
    fn missing_file_returns_defaults() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            Settings::load_from(&dir.path().join("nope.json")).unwrap(),
            Settings::default()
        );
    }

    #[test]
    fn recent_projects_dedup_and_cap() {
        let dir = tempfile::tempdir().unwrap();
        let mut settings = Settings::default();
        for i in 0..12 {
            let path = dir.path().join(format!("p{i}"));
            std::fs::create_dir_all(&path).unwrap();
            settings.touch_recent(&path);
        }
        assert_eq!(settings.recent_projects.len(), 10);
        let last = dir.path().join("p5");
        settings.touch_recent(&last);
        assert_eq!(
            settings.recent_projects[0],
            std::fs::canonicalize(last).unwrap()
        );
        assert_eq!(settings.recent_projects.len(), 10);
    }
}
