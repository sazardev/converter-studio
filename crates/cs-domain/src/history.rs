//! Export history backed by SQLite plus a content-addressed artifact store.
//!
//! Each conversion becomes a numbered revision in `.pretty-converter/`:
//! metadata + config snapshot + source manifest live in SQLite, output files
//! live under `artifacts/<sha256>.<ext>` so identical outputs are stored once.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::project::META_DIR;
use crate::{DomainError, io_err};

/// Directory name for content-addressed artifacts.
pub const ARTIFACTS_DIR: &str = "artifacts";
/// SQLite database file name.
pub const HISTORY_DB: &str = "history.sqlite";

/// Outcome of a conversion revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RevisionStatus {
    Success,
    Failed,
    Cancelled,
}

impl RevisionStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw {
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            _ => Self::Success,
        }
    }
}

/// A quality warning captured from the engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryWarning {
    pub check: String,
    pub message: String,
}

/// An artifact row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Artifact {
    pub format: String,
    pub original_path: String,
    pub blob_hash: String,
    pub blob_name: String,
    pub size_bytes: u64,
}

/// A stored conversion revision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    pub id: i64,
    pub version: u32,
    pub created_at_ms: i64,
    pub status: RevisionStatus,
    pub formats: Vec<String>,
    pub documents: u32,
    pub duration_ms: u64,
    pub theme: String,
    pub config_snapshot: String,
    pub source_manifest: String,
    pub warnings: Vec<HistoryWarning>,
    pub engine_version: String,
    pub note: String,
    pub pinned: bool,
    pub artifacts: Vec<Artifact>,
}

/// Artifact to copy into the content-addressed store while recording.
#[derive(Debug, Clone)]
pub struct NewArtifact {
    pub format: String,
    pub original_path: PathBuf,
    pub source_path: PathBuf,
}

/// Data needed to record a new revision.
#[derive(Debug, Clone)]
pub struct NewRevision {
    pub status: RevisionStatus,
    pub formats: Vec<String>,
    pub documents: u32,
    pub duration_ms: u64,
    pub theme: String,
    pub config_snapshot: String,
    pub source_manifest: String,
    pub warnings: Vec<HistoryWarning>,
    pub engine_version: String,
    pub note: String,
    pub artifacts: Vec<NewArtifact>,
}

/// Project history store.
#[derive(Debug)]
pub struct HistoryStore {
    root: PathBuf,
    conn: Connection,
}

impl HistoryStore {
    /// Open (and migrate) the history database for a project root.
    pub fn open(project_root: &Path) -> Result<Self, DomainError> {
        let meta = project_root.join(META_DIR);
        std::fs::create_dir_all(meta.join(ARTIFACTS_DIR)).map_err(io_err(&meta))?;
        let db_path = meta.join(HISTORY_DB);
        let conn = Connection::open(&db_path).map_err(|e| DomainError::Database(e.to_string()))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;",
        )
        .map_err(|e| DomainError::Database(e.to_string()))?;
        migrate(&conn)?;
        Ok(Self {
            root: project_root.to_path_buf(),
            conn,
        })
    }

    /// Metadata directory.
    pub fn meta_dir(&self) -> PathBuf {
        self.root.join(META_DIR)
    }

    /// Artifacts directory.
    pub fn artifacts_dir(&self) -> PathBuf {
        self.meta_dir().join(ARTIFACTS_DIR)
    }

    /// Absolute path for a stored artifact blob.
    pub fn blob_path(&self, artifact: &Artifact) -> PathBuf {
        self.artifacts_dir().join(&artifact.blob_name)
    }

    /// List revisions, newest first.
    pub fn list_revisions(&self) -> Result<Vec<Revision>, DomainError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, version, created_at, status, formats, documents, duration_ms, theme,
                        config_snapshot, source_manifest, warnings, engine_version, note, pinned
                 FROM revisions ORDER BY version DESC",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(RawRevision {
                    id: row.get(0)?,
                    version: row.get(1)?,
                    created_at_ms: row.get(2)?,
                    status: row.get(3)?,
                    formats: row.get(4)?,
                    documents: row.get(5)?,
                    duration_ms: row.get(6)?,
                    theme: row.get(7)?,
                    config_snapshot: row.get(8)?,
                    source_manifest: row.get(9)?,
                    warnings: row.get(10)?,
                    engine_version: row.get(11)?,
                    note: row.get(12)?,
                    pinned: row.get(13)?,
                })
            })
            .map_err(db_err)?;
        let mut out = Vec::new();
        for row in rows {
            let raw = row.map_err(db_err)?;
            out.push(self.hydrate(raw)?);
        }
        Ok(out)
    }

    /// Fetch a single revision by database id.
    pub fn get_revision(&self, id: i64) -> Result<Option<Revision>, DomainError> {
        let raw = self
            .conn
            .query_row(
                "SELECT id, version, created_at, status, formats, documents, duration_ms, theme,
                        config_snapshot, source_manifest, warnings, engine_version, note, pinned
                 FROM revisions WHERE id = ?1",
                params![id],
                |row| {
                    Ok(RawRevision {
                        id: row.get(0)?,
                        version: row.get(1)?,
                        created_at_ms: row.get(2)?,
                        status: row.get(3)?,
                        formats: row.get(4)?,
                        documents: row.get(5)?,
                        duration_ms: row.get(6)?,
                        theme: row.get(7)?,
                        config_snapshot: row.get(8)?,
                        source_manifest: row.get(9)?,
                        warnings: row.get(10)?,
                        engine_version: row.get(11)?,
                        note: row.get(12)?,
                        pinned: row.get(13)?,
                    })
                },
            )
            .optional()
            .map_err(db_err)?;
        match raw {
            Some(raw) => Ok(Some(self.hydrate(raw)?)),
            None => Ok(None),
        }
    }

    /// Record a conversion revision and copy its artifacts into the store.
    pub fn record_revision(&mut self, new: NewRevision) -> Result<Revision, DomainError> {
        let version: u32 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) + 1 FROM revisions",
                [],
                |row| row.get(0),
            )
            .map_err(db_err)?;
        let created_at_ms = now_millis();

        // Copy artifacts first; if this fails nothing is recorded.
        let mut artifacts = Vec::with_capacity(new.artifacts.len());
        for artifact in &new.artifacts {
            let (blob_hash, blob_name, size_bytes) = store_blob(&self.artifacts_dir(), artifact)?;
            artifacts.push(Artifact {
                format: artifact.format.clone(),
                original_path: artifact.original_path.to_string_lossy().into_owned(),
                blob_hash,
                blob_name,
                size_bytes,
            });
        }

        let formats_json = to_json(&new.formats)?;
        let warnings_json = to_json(&new.warnings)?;

        let tx = self.conn.transaction().map_err(db_err)?;
        tx.execute(
            "INSERT INTO revisions
             (version, created_at, status, formats, documents, duration_ms, theme,
              config_snapshot, source_manifest, warnings, engine_version, note, pinned)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 0)",
            params![
                version,
                created_at_ms,
                new.status.as_str(),
                formats_json,
                new.documents,
                new.duration_ms as i64,
                new.theme,
                new.config_snapshot,
                new.source_manifest,
                warnings_json,
                new.engine_version,
                new.note,
            ],
        )
        .map_err(db_err)?;
        let revision_id = tx.last_insert_rowid();
        for artifact in &artifacts {
            tx.execute(
                "INSERT INTO artifacts (revision_id, format, original_path, blob_hash, blob_name, size_bytes)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    revision_id,
                    artifact.format,
                    artifact.original_path,
                    artifact.blob_hash,
                    artifact.blob_name,
                    artifact.size_bytes as i64,
                ],
            )
            .map_err(db_err)?;
        }
        tx.commit().map_err(db_err)?;

        Ok(Revision {
            id: revision_id,
            version,
            created_at_ms,
            status: new.status,
            formats: new.formats,
            documents: new.documents,
            duration_ms: new.duration_ms,
            theme: new.theme,
            config_snapshot: new.config_snapshot,
            source_manifest: new.source_manifest,
            warnings: new.warnings,
            engine_version: new.engine_version,
            note: new.note,
            pinned: false,
            artifacts,
        })
    }

    /// Pin or unpin a revision so pruning never removes it.
    pub fn set_pinned(&mut self, id: i64, pinned: bool) -> Result<(), DomainError> {
        self.conn
            .execute(
                "UPDATE revisions SET pinned = ?1 WHERE id = ?2",
                params![i64::from(pinned), id],
            )
            .map_err(db_err)?;
        Ok(())
    }

    /// Update the note attached to a revision.
    pub fn set_note(&mut self, id: i64, note: &str) -> Result<(), DomainError> {
        self.conn
            .execute(
                "UPDATE revisions SET note = ?1 WHERE id = ?2",
                params![note, id],
            )
            .map_err(db_err)?;
        Ok(())
    }

    /// Copy an artifact back to `destination`.
    pub fn restore_artifact(
        &self,
        artifact: &Artifact,
        destination: &Path,
    ) -> Result<(), DomainError> {
        let source = self.blob_path(artifact);
        if !source.is_file() {
            return Err(DomainError::Invalid(format!(
                "artifact blob is missing: {}",
                source.display()
            )));
        }
        if let Some(parent) = destination.parent()
            && !parent.exists()
        {
            std::fs::create_dir_all(parent).map_err(io_err(parent))?;
        }
        let bytes = std::fs::read(&source).map_err(io_err(&source))?;
        crate::atomic_write(destination, &bytes)
    }

    /// Delete a revision and any artifact blobs no longer referenced.
    pub fn delete_revision(&mut self, id: i64) -> Result<(), DomainError> {
        let removed = self
            .conn
            .execute("DELETE FROM revisions WHERE id = ?1", params![id])
            .map_err(db_err)?;
        if removed > 0 {
            self.cleanup_unreferenced_blobs()?;
        }
        Ok(())
    }

    /// Keep at most `max_versions` revisions (pinned ones always survive).
    ///
    /// Returns the number of deleted revisions.
    pub fn prune(&mut self, max_versions: u32) -> Result<usize, DomainError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id FROM revisions WHERE pinned = 0 ORDER BY version DESC LIMIT -1 OFFSET ?1")
            .map_err(db_err)?;
        let ids: Vec<i64> = stmt
            .query_map(params![i64::from(max_versions)], |row| row.get(0))
            .map_err(db_err)?
            .collect::<Result<_, _>>()
            .map_err(db_err)?;
        drop(stmt);
        for id in &ids {
            self.conn
                .execute("DELETE FROM revisions WHERE id = ?1", params![id])
                .map_err(db_err)?;
        }
        if !ids.is_empty() {
            self.cleanup_unreferenced_blobs()?;
        }
        Ok(ids.len())
    }

    fn hydrate(&self, raw: RawRevision) -> Result<Revision, DomainError> {
        let formats: Vec<String> =
            serde_json::from_str(&raw.formats).map_err(|e| DomainError::Parse(e.to_string()))?;
        let warnings: Vec<HistoryWarning> =
            serde_json::from_str(&raw.warnings).map_err(|e| DomainError::Parse(e.to_string()))?;
        let artifacts = self.artifacts_for(raw.id)?;
        Ok(Revision {
            id: raw.id,
            version: raw.version,
            created_at_ms: raw.created_at_ms,
            status: RevisionStatus::parse(&raw.status),
            formats,
            documents: raw.documents,
            duration_ms: u64::try_from(raw.duration_ms).unwrap_or(0),
            theme: raw.theme,
            config_snapshot: raw.config_snapshot,
            source_manifest: raw.source_manifest,
            warnings,
            engine_version: raw.engine_version,
            note: raw.note,
            pinned: raw.pinned != 0,
            artifacts,
        })
    }

    fn artifacts_for(&self, revision_id: i64) -> Result<Vec<Artifact>, DomainError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT format, original_path, blob_hash, blob_name, size_bytes
                 FROM artifacts WHERE revision_id = ?1 ORDER BY id",
            )
            .map_err(db_err)?;
        let rows = stmt
            .query_map(params![revision_id], |row| {
                Ok(Artifact {
                    format: row.get(0)?,
                    original_path: row.get(1)?,
                    blob_hash: row.get(2)?,
                    blob_name: row.get(3)?,
                    size_bytes: u64::try_from(row.get::<_, i64>(4)?).unwrap_or(0),
                })
            })
            .map_err(db_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(db_err)?);
        }
        Ok(out)
    }

    fn cleanup_unreferenced_blobs(&self) -> Result<(), DomainError> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT blob_name FROM artifacts")
            .map_err(db_err)?;
        let referenced: std::collections::HashSet<String> = stmt
            .query_map([], |row| row.get(0))
            .map_err(db_err)?
            .collect::<Result<_, _>>()
            .map_err(db_err)?;
        let dir = self.artifacts_dir();
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Ok(());
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".tmp") || !referenced.contains(&name) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
        Ok(())
    }
}

struct RawRevision {
    id: i64,
    version: u32,
    created_at_ms: i64,
    status: String,
    formats: String,
    documents: u32,
    duration_ms: i64,
    theme: String,
    config_snapshot: String,
    source_manifest: String,
    warnings: String,
    engine_version: String,
    note: String,
    pinned: i64,
}

fn migrate(conn: &Connection) -> Result<(), DomainError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS revisions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            version INTEGER NOT NULL UNIQUE,
            created_at INTEGER NOT NULL,
            status TEXT NOT NULL,
            formats TEXT NOT NULL,
            documents INTEGER NOT NULL,
            duration_ms INTEGER NOT NULL,
            theme TEXT NOT NULL,
            config_snapshot TEXT NOT NULL,
            source_manifest TEXT NOT NULL,
            warnings TEXT NOT NULL,
            engine_version TEXT NOT NULL,
            note TEXT NOT NULL DEFAULT '',
            pinned INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS artifacts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            revision_id INTEGER NOT NULL REFERENCES revisions(id) ON DELETE CASCADE,
            format TEXT NOT NULL,
            original_path TEXT NOT NULL,
            blob_hash TEXT NOT NULL,
            blob_name TEXT NOT NULL,
            size_bytes INTEGER NOT NULL,
            UNIQUE(revision_id, format)
        );
        CREATE INDEX IF NOT EXISTS idx_artifacts_revision ON artifacts(revision_id);
        PRAGMA user_version = 1;",
    )
    .map_err(db_err)
}

fn db_err(err: rusqlite::Error) -> DomainError {
    DomainError::Database(err.to_string())
}

fn to_json<T: Serialize>(value: &T) -> Result<String, DomainError> {
    serde_json::to_string(value).map_err(|e| DomainError::Parse(e.to_string()))
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Copy a file into the content-addressed store and return its metadata.
fn store_blob(
    artifacts_dir: &Path,
    artifact: &NewArtifact,
) -> Result<(String, String, u64), DomainError> {
    let bytes = std::fs::read(&artifact.source_path).map_err(io_err(&artifact.source_path))?;
    let hash = sha256_hex(&bytes);
    let ext = artifact
        .source_path
        .extension()
        .and_then(|e| e.to_str())
        .map_or_else(|| artifact.format.clone(), str::to_ascii_lowercase);
    let blob_name = format!("{hash}.{ext}");
    let blob_path = artifacts_dir.join(&blob_name);
    if !blob_path.exists() {
        crate::atomic_write(&blob_path, &bytes)?;
    }
    Ok((hash, blob_name, bytes.len() as u64))
}

/// Lowercase hex SHA-256.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Compute the fingerprint of a source directory for history manifests.
pub fn source_manifest(root: &Path, source_dir: &Path) -> String {
    let mut lines = Vec::new();
    collect_manifest(source_dir, root, &mut lines);
    lines.sort();
    lines.join("\n")
}

fn collect_manifest(dir: &Path, root: &Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let hidden = entry.file_name().to_string_lossy().starts_with('.');
            if !hidden {
                collect_manifest(&path, root, out);
            }
        } else if path.is_file()
            && let Ok(bytes) = std::fs::read(&path)
        {
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy();
            out.push(format!("{rel}\t{}\t{}", bytes.len(), sha256_hex(&bytes)));
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn new_revision(source: &Path, format: &str, content: &str) -> NewRevision {
        let src = source.join(format!("out.{format}"));
        std::fs::write(&src, content).unwrap();
        NewRevision {
            status: RevisionStatus::Success,
            formats: vec![format.to_owned()],
            documents: 3,
            duration_ms: 250,
            theme: "modern".to_owned(),
            config_snapshot: "title: Test".to_owned(),
            source_manifest: "book/a.mdx\t10\tabc".to_owned(),
            warnings: vec![HistoryWarning {
                check: "low-contrast".to_owned(),
                message: "meh".to_owned(),
            }],
            engine_version: "0.12.1".to_owned(),
            note: String::new(),
            artifacts: vec![NewArtifact {
                format: format.to_owned(),
                original_path: PathBuf::from(format!("out.{format}")),
                source_path: src,
            }],
        }
    }

    #[test]
    fn records_lists_and_restores_revisions() {
        let dir = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        let mut store = HistoryStore::open(dir.path()).unwrap();

        let rev1 = store
            .record_revision(new_revision(src.path(), "pdf", "pdf-bytes"))
            .unwrap();
        assert_eq!(rev1.version, 1);
        assert_eq!(rev1.artifacts.len(), 1);
        assert_eq!(rev1.artifacts[0].size_bytes, 9);
        assert!(store.blob_path(&rev1.artifacts[0]).is_file());

        let rev2 = store
            .record_revision(new_revision(src.path(), "epub", "epub-bytes"))
            .unwrap();
        assert_eq!(rev2.version, 2);
        let listed = store.list_revisions().unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].version, 2);
        assert_eq!(listed[0].formats, vec!["epub"]);
        assert_eq!(listed[1].warnings[0].check, "low-contrast");

        let restored = src.path().join("restored.pdf");
        store
            .restore_artifact(&rev1.artifacts[0], &restored)
            .unwrap();
        assert_eq!(std::fs::read_to_string(&restored).unwrap(), "pdf-bytes");
    }

    #[test]
    fn deduplicates_identical_artifacts() {
        let dir = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        let mut store = HistoryStore::open(dir.path()).unwrap();
        let rev1 = store
            .record_revision(new_revision(src.path(), "pdf", "same"))
            .unwrap();
        let rev2 = store
            .record_revision(new_revision(src.path(), "pdf", "same"))
            .unwrap();
        assert_eq!(rev1.artifacts[0].blob_hash, rev2.artifacts[0].blob_hash);
        assert_eq!(std::fs::read_dir(store.artifacts_dir()).unwrap().count(), 1);
    }

    #[test]
    fn pins_notes_and_prunes_without_touching_pinned() {
        let dir = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        let mut store = HistoryStore::open(dir.path()).unwrap();
        let rev1 = store
            .record_revision(new_revision(src.path(), "pdf", "one"))
            .unwrap();
        let _rev2 = store
            .record_revision(new_revision(src.path(), "pdf", "two"))
            .unwrap();
        let rev3 = store
            .record_revision(new_revision(src.path(), "pdf", "three"))
            .unwrap();
        store.set_pinned(rev1.id, true).unwrap();
        store.set_note(rev3.id, "Release copy").unwrap();

        let removed = store.prune(1).unwrap();
        assert_eq!(removed, 1); // rev2 removed; rev1 pinned, rev3 newest
        let listed = store.list_revisions().unwrap();
        let versions: Vec<u32> = listed.iter().map(|r| r.version).collect();
        assert_eq!(versions, vec![3, 1]);
        assert_eq!(listed[0].note, "Release copy");
        assert!(listed[1].pinned);
        // Blob of deleted rev2 is gone, others remain.
        assert_eq!(std::fs::read_dir(store.artifacts_dir()).unwrap().count(), 2);

        store.delete_revision(rev3.id).unwrap();
        assert_eq!(store.list_revisions().unwrap().len(), 1);
    }

    #[test]
    fn sha256_matches_known_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn manifest_is_stable_and_sensitive_to_content() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("book");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("a.mdx"), "one").unwrap();
        let m1 = source_manifest(dir.path(), &src);
        let m2 = source_manifest(dir.path(), &src);
        assert_eq!(m1, m2);
        std::fs::write(src.join("a.mdx"), "two").unwrap();
        assert_ne!(m1, source_manifest(dir.path(), &src));
    }

    #[test]
    fn failed_revision_without_artifacts_is_recorded() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = HistoryStore::open(dir.path()).unwrap();
        let rev = store
            .record_revision(NewRevision {
                status: RevisionStatus::Failed,
                formats: vec!["pdf".to_owned()],
                documents: 0,
                duration_ms: 12,
                theme: String::new(),
                config_snapshot: String::new(),
                source_manifest: String::new(),
                warnings: Vec::new(),
                engine_version: "0.12.1".to_owned(),
                note: "disk full".to_owned(),
                artifacts: Vec::new(),
            })
            .unwrap();
        assert_eq!(rev.status, RevisionStatus::Failed);
        assert!(rev.artifacts.is_empty());
    }
}
