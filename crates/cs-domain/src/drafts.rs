//! Local draft journal for crash-safe editing.
//!
//! Every pending edit is written to `.pretty-converter/drafts/` shortly after
//! it happens and removed once the document is saved. If the app closes before
//! autosave runs, the draft is restored the next time the chapter is opened.

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::history::sha256_hex;
use crate::project::META_DIR;
use crate::{DomainError, atomic_write, io_err};

/// One pending, unsaved document snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    /// Document path relative to the notebook root (slash-separated).
    pub document: String,
    /// Full composed source (frontmatter + body) at draft time.
    pub content: String,
    /// Draft timestamp in Unix milliseconds.
    pub saved_at_ms: i64,
}

/// Store for per-document drafts inside a notebook's metadata directory.
#[derive(Debug, Clone)]
pub struct DraftStore {
    dir: PathBuf,
}

impl DraftStore {
    /// Create a store rooted at an explicit drafts directory.
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Store inside `<project_root>/.pretty-converter/drafts`.
    pub fn for_project(project_root: &Path) -> Self {
        Self::new(project_root.join(META_DIR).join("drafts"))
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path_for_relative(&self, relative: &str) -> PathBuf {
        self.dir
            .join(format!("{}.draft.json", sha256_hex(relative.as_bytes())))
    }

    fn relative_document(project_root: &Path, document_path: &Path) -> Result<String, DomainError> {
        let root = normalize_lexical(project_root);
        let absolute = if document_path.is_absolute() {
            normalize_lexical(document_path)
        } else {
            normalize_lexical(&root.join(document_path))
        };
        let relative = absolute.strip_prefix(&root).map_err(|_| {
            DomainError::Invalid(format!(
                "draft path is outside the project: {}",
                document_path.display()
            ))
        })?;
        let mut parts = Vec::new();
        for component in relative.components() {
            match component {
                Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
                Component::CurDir => {},
                _ => {
                    return Err(DomainError::Invalid(format!(
                        "draft path is outside the project: {}",
                        document_path.display()
                    )));
                },
            }
        }
        if parts.is_empty() {
            return Err(DomainError::Invalid(
                "draft path must point to a document".to_owned(),
            ));
        }
        Ok(parts.join("/"))
    }

    /// Save a draft snapshot for `document_path`.
    pub fn write(
        &self,
        project_root: &Path,
        document_path: &Path,
        content: &str,
    ) -> Result<Draft, DomainError> {
        let document = Self::relative_document(project_root, document_path)?;
        let draft = Draft {
            document,
            content: content.to_owned(),
            saved_at_ms: now_millis(),
        };
        let json =
            serde_json::to_string_pretty(&draft).map_err(|e| DomainError::Parse(e.to_string()))?;
        let path = self.path_for_relative(&draft.document);
        atomic_write(&path, json.as_bytes())?;
        Ok(draft)
    }

    /// Read the draft for `document_path`, if one exists.
    pub fn read(
        &self,
        project_root: &Path,
        document_path: &Path,
    ) -> Result<Option<Draft>, DomainError> {
        let document = Self::relative_document(project_root, document_path)?;
        let path = self.path_for_relative(&document);
        match std::fs::read_to_string(&path) {
            Ok(raw) => {
                let draft: Draft =
                    serde_json::from_str(&raw).map_err(|e| DomainError::Parse(e.to_string()))?;
                Ok(Some(draft))
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(io_err(path)(err)),
        }
    }

    /// Remove the draft for `document_path` (no-op when absent).
    pub fn remove(&self, project_root: &Path, document_path: &Path) -> Result<(), DomainError> {
        let document = Self::relative_document(project_root, document_path)?;
        let path = self.path_for_relative(&document);
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(io_err(path)(err)),
        }
    }

    /// List readable drafts, newest first.
    pub fn list(&self) -> Vec<Draft> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut drafts = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if !path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| name.ends_with(".draft.json"))
            {
                continue;
            }
            if let Ok(raw) = std::fs::read_to_string(&path)
                && let Ok(draft) = serde_json::from_str::<Draft>(&raw)
            {
                drafts.push(draft);
            }
        }
        drafts.sort_by_key(|draft| std::cmp::Reverse(draft.saved_at_ms));
        drafts
    }

    /// Number of readable pending drafts.
    pub fn count(&self) -> usize {
        self.list().len()
    }

    /// Delete every draft file, returning how many were removed.
    pub fn clear(&self) -> Result<usize, DomainError> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return Ok(0);
        };
        let mut removed = 0;
        for entry in entries {
            let entry = entry.map_err(io_err(&self.dir))?;
            let path = entry.path();
            if !path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| name.ends_with(".draft.json"))
            {
                continue;
            }
            match std::fs::remove_file(&path) {
                Ok(()) => removed += 1,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {},
                Err(err) => return Err(io_err(path)(err)),
            }
        }
        Ok(removed)
    }
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {},
            Component::ParentDir => {
                out.pop();
            },
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn now_millis() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp_nanos() as i64 / 1_000_000
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn writes_reads_lists_and_removes_drafts() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let doc = root.join("book/01-intro.mdx");
        let store = DraftStore::for_project(root);
        assert!(store.read(root, &doc).unwrap().is_none());

        let draft = store.write(root, &doc, "---\nid: x\n---\nBody").unwrap();
        assert_eq!(draft.document, "book/01-intro.mdx");
        let loaded = store.read(root, &doc).unwrap().unwrap();
        assert_eq!(loaded.content, "---\nid: x\n---\nBody");
        assert_eq!(store.list().len(), 1);
        assert_eq!(store.count(), 1);

        store.remove(root, &doc).unwrap();
        assert!(store.read(root, &doc).unwrap().is_none());
        assert_eq!(store.count(), 0);
        // Removing an absent draft is a no-op.
        store.remove(root, &doc).unwrap();
    }

    #[test]
    fn drafts_survive_store_reopen_and_clear() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let first = root.join("book/a.mdx");
        let second = root.join("book/b.mdx");
        DraftStore::for_project(root)
            .write(root, &first, "A")
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
        DraftStore::for_project(root)
            .write(root, &second, "B")
            .unwrap();

        let reopened = DraftStore::for_project(root);
        let drafts = reopened.list();
        assert_eq!(drafts.len(), 2);
        assert_eq!(drafts[0].document, "book/b.mdx");
        assert_eq!(reopened.clear().unwrap(), 2);
        assert_eq!(reopened.count(), 0);
    }

    #[test]
    fn rejects_document_paths_outside_project() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("book");
        let store = DraftStore::for_project(&root);
        let outside = dir.path().join("outside.mdx");
        assert!(store.write(&root, &outside, "x").is_err());
        assert!(store.read(&root, &outside).is_err());
        assert!(store.remove(&root, &outside).is_err());
    }

    #[test]
    fn ignores_corrupt_draft_files() {
        let dir = tempfile::tempdir().unwrap();
        let store = DraftStore::for_project(dir.path());
        std::fs::create_dir_all(store.dir()).unwrap();
        std::fs::write(store.dir().join("broken.draft.json"), "{oops").unwrap();
        assert!(store.list().is_empty());
        assert_eq!(store.count(), 0);
    }
}
