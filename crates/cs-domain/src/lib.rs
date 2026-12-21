//! Domain model for Converter Studio: projects, config, MDX frontmatter,
//! export history, and persisted settings.
//!
//! This crate is UI-agnostic and has no GPUI dependency, so it can be unit
//! tested and reused by the CLI, tests, or future tools.

#![allow(
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::module_name_repetitions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

pub mod adopt;
pub mod blocks;
pub mod config;
pub mod doctor;
pub mod drafts;
pub mod frontmatter;
pub mod history;
pub mod markdown_edit;
pub mod markdown_render;
pub mod memory;
pub mod notebook;
pub mod project;
pub mod settings;
pub mod templates;

/// Errors produced by the domain layer.
#[derive(Debug)]
pub enum DomainError {
    /// Filesystem failure.
    Io {
        /// The path involved.
        path: std::path::PathBuf,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// YAML or JSON parsing failure.
    Parse(String),
    /// SQLite failure.
    Database(String),
    /// Invalid user input or project state.
    Invalid(String),
}

impl std::fmt::Display for DomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Parse(message) | Self::Database(message) | Self::Invalid(message) => {
                f.write_str(message)
            },
        }
    }
}

impl std::error::Error for DomainError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for DomainError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Database(value.to_string())
    }
}

/// Helper to attach a path to an I/O error.
pub(crate) fn io_err(
    path: impl Into<std::path::PathBuf>,
) -> impl FnOnce(std::io::Error) -> DomainError {
    let path = path.into();
    move |source| DomainError::Io { path, source }
}

/// Write a file atomically: create a sibling temp file, flush it, then rename.
///
/// On POSIX the rename is atomic within the same directory. On Windows
/// `std::fs::rename` replaces an existing destination, giving the same
/// crash-safe property for config, documents, and settings.
pub fn atomic_write(path: &std::path::Path, bytes: &[u8]) -> Result<(), DomainError> {
    use std::io::Write as _;

    let parent = path.parent().unwrap_or_else(|| std::path::Path::new("."));
    std::fs::create_dir_all(parent).map_err(io_err(parent))?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| DomainError::Invalid(format!("invalid path: {}", path.display())))?;
    let nanos = time::OffsetDateTime::now_utc().unix_timestamp_nanos();
    let tmp = parent.join(format!(".{file_name}.{}.{nanos}.tmp", std::process::id()));
    let write_result = (|| -> std::io::Result<()> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, path)?;
        Ok(())
    })();
    if write_result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    write_result.map_err(io_err(path))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn atomic_write_creates_and_replaces_content() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("nested/hello.txt");
        atomic_write(&file, b"first").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "first");
        atomic_write(&file, b"second").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "second");
        let leftovers: Vec<_> = std::fs::read_dir(file.parent().unwrap())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty());
    }
}
