//! Local session memory: remembers the last notebook, chapter and view so the
//! workspace resumes where the writer left it.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::settings::user_config_dir;
use crate::{DomainError, atomic_write, io_err};

/// Persisted workspace session (local memory).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    /// Last opened notebook root.
    pub last_project: Option<PathBuf>,
    /// Last active chapter path, relative to the notebook root (slash-separated).
    pub last_document: Option<String>,
    /// Last active primary view id (`documents`, `convert`, `history`, `themes`, `doctor`, `settings`).
    pub last_view: String,
    /// Last settings sub-page id when the settings view was active.
    pub last_settings_page: String,
    /// Whether the notebook overview (rather than a chapter) was visible.
    pub show_overview: bool,
    /// Last folder browsed in the custom file explorer.
    pub last_explorer_dir: Option<PathBuf>,
}

impl Session {
    /// Default session file path.
    pub fn default_path() -> Result<PathBuf, DomainError> {
        Ok(user_config_dir()?.join("session.json"))
    }

    /// Load the session from the default path, falling back to defaults.
    pub fn load() -> Self {
        match Self::default_path() {
            Ok(path) => Self::load_from(&path).unwrap_or_else(|err| {
                eprintln!("session: failed to load {}: {err}", path.display());
                Self::default()
            }),
            Err(err) => {
                eprintln!("session: {err}");
                Self::default()
            },
        }
    }

    /// Load from an explicit path. A corrupt file is backed up as `<name>.bak`
    /// and an empty session is returned so local memory never blocks startup.
    pub fn load_from(path: &Path) -> Result<Self, DomainError> {
        match std::fs::read_to_string(path) {
            Ok(raw) => match serde_json::from_str::<Self>(&raw) {
                Ok(session) => Ok(session),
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

    /// Save atomically to the default path.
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

    /// Forget the active notebook (used when returning to the welcome screen).
    pub fn forget_project(&mut self) {
        self.last_project = None;
        self.last_document = None;
        self.last_view.clear();
        self.show_overview = false;
        self.last_settings_page.clear();
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn defaults_are_empty() {
        let session = Session::default();
        assert!(session.last_project.is_none());
        assert!(session.last_document.is_none());
        assert!(session.last_view.is_empty());
    }

    #[test]
    fn roundtrips_session_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.json");
        let session = Session {
            last_project: Some(PathBuf::from("/tmp/book")),
            last_document: Some("book/01-intro.mdx".to_owned()),
            last_view: "settings".to_owned(),
            last_settings_page: "appearance".to_owned(),
            show_overview: true,
            last_explorer_dir: Some(PathBuf::from("/tmp")),
        };
        session.save_to(&path).unwrap();
        let loaded = Session::load_from(&path).unwrap();
        assert_eq!(loaded, session);
    }

    #[test]
    fn corrupt_file_returns_defaults_and_backs_up() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.json");
        std::fs::write(&path, "{oops").unwrap();
        assert_eq!(Session::load_from(&path).unwrap(), Session::default());
        assert!(path.with_extension("json.bak").exists());
    }

    #[test]
    fn missing_file_returns_defaults() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            Session::load_from(&dir.path().join("missing.json")).unwrap(),
            Session::default()
        );
    }

    #[test]
    fn forget_project_clears_navigation() {
        let mut session = Session {
            last_project: Some(PathBuf::from("/tmp/book")),
            last_document: Some("book/a.mdx".to_owned()),
            last_view: "convert".to_owned(),
            show_overview: true,
            ..Session::default()
        };
        session.forget_project();
        assert!(session.last_project.is_none());
        assert!(session.last_document.is_none());
        assert!(session.last_view.is_empty());
        assert!(!session.show_overview);
    }
}
