//! A Converter Studio project: a folder with `go-pretty-converter.yml`,
//! source documents, themes, and local history metadata.

use std::path::{Path, PathBuf};

use cs_i18n::Locale;

use crate::config::{CONFIG_FILE, Config};
use crate::frontmatter::{
    DocumentEntry, DocumentId, Frontmatter, new_document_source, scan_documents, split_source,
    update_frontmatter,
};
use crate::templates::{self, TemplateKind};
use crate::{DomainError, atomic_write, io_err};

/// Directory holding app-managed project metadata (history, artifacts, trash).
pub const META_DIR: &str = ".pretty-converter";

/// An open project rooted at a directory.
#[derive(Debug, Clone)]
pub struct Project {
    root: PathBuf,
    config_path: PathBuf,
    config: Config,
}

impl Project {
    /// Open a project folder, loading its config (or defaults if absent).
    pub fn open(root: impl AsRef<Path>) -> Result<Self, DomainError> {
        let root = root.as_ref();
        if !root.is_dir() {
            return Err(DomainError::Invalid(format!(
                "project folder does not exist: {}",
                root.display()
            )));
        }
        let root = std::fs::canonicalize(root).map_err(io_err(root))?;
        let config_path = root.join(CONFIG_FILE);
        let config = Config::load_or_default(&config_path)?;
        Ok(Self {
            root,
            config_path,
            config,
        })
    }

    /// Create a project handle for a directory that may not have a config yet.
    pub fn open_or_init_default(root: impl AsRef<Path>) -> Result<Self, DomainError> {
        let root = root.as_ref();
        if !root.exists() {
            std::fs::create_dir_all(root).map_err(io_err(root))?;
        }
        let root = std::fs::canonicalize(root).map_err(io_err(root))?;
        let config_path = root.join(CONFIG_FILE);
        let config = Config::load_or_default(&config_path)?;
        if !config_path.exists() {
            config.save(&config_path)?;
        }
        Ok(Self {
            root,
            config_path,
            config,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn config_path(&self) -> &Path {
        &self.config_path
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Mutable config access for edit forms. Call [`Self::save_config`] to persist.
    pub fn config_mut(&mut self) -> &mut Config {
        &mut self.config
    }

    /// Persist the current config atomically.
    pub fn save_config(&self) -> Result<(), DomainError> {
        self.config.save(&self.config_path)
    }

    /// Reload config from disk.
    pub fn reload_config(&mut self) -> Result<(), DomainError> {
        self.config = Config::load_or_default(&self.config_path)?;
        Ok(())
    }

    /// Resolved source directory.
    pub fn source_dir(&self) -> PathBuf {
        self.config.resolve_source(&self.root)
    }

    /// Metadata directory (`.pretty-converter`).
    pub fn meta_dir(&self) -> PathBuf {
        self.root.join(META_DIR)
    }

    /// Scan source documents sorted by frontmatter ID.
    pub fn list_documents(&self) -> Result<Vec<DocumentEntry>, DomainError> {
        let source = self.source_dir();
        if !source.exists() {
            return Ok(Vec::new());
        }
        scan_documents(&source)
    }

    /// Read a document from disk.
    pub fn read_document(&self, path: &Path) -> Result<String, DomainError> {
        self.ensure_inside_source(path)?;
        validate_doc_extension(path)?;
        std::fs::read_to_string(path).map_err(io_err(path))
    }

    /// Atomically write a document, refusing paths outside the project.
    pub fn write_document(&self, path: &Path, content: &str) -> Result<(), DomainError> {
        self.ensure_document_path(path)?;
        atomic_write(path, content.as_bytes())
    }

    /// Update only the frontmatter block of a document.
    pub fn update_frontmatter(&self, path: &Path, fm: &Frontmatter) -> Result<String, DomainError> {
        let raw = self.read_document(path)?;
        let updated = crate::frontmatter::update_frontmatter(&raw, fm)?;
        self.write_document(path, &updated)?;
        Ok(updated)
    }

    /// Return the next free major ID (`[N.0.0]`).
    pub fn next_id(&self) -> Result<DocumentId, DomainError> {
        let max_major = self
            .list_documents()?
            .iter()
            .filter_map(|d| DocumentId::parse(&d.id))
            .map(|id| id.major)
            .max()
            .unwrap_or(0);
        Ok(DocumentId {
            major: max_major + 1,
            minor: 0,
            patch: 0,
        })
    }

    /// Create a new MDX document inside the source directory.
    pub fn create_document(&self, title: &str) -> Result<DocumentEntry, DomainError> {
        let source = self.source_dir();
        std::fs::create_dir_all(&source).map_err(io_err(&source))?;
        let title = if title.trim().is_empty() {
            "Untitled"
        } else {
            title.trim()
        };
        let id = self.next_id()?;
        let slug = slugify(title);
        let file_name = unique_file_name(&source, &slug, "mdx");
        let path = source.join(file_name);
        let fm = Frontmatter {
            id: id.bracket(),
            title: title.to_owned(),
            status: "Draft".to_owned(),
            ..Frontmatter::default()
        };
        let body = format!("# {title}\n");
        let content = new_document_source(&fm, &body)?;
        self.write_document(&path, &content)?;
        Ok(DocumentEntry {
            path: path.clone(),
            file_name: path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_owned(),
            id: id.bracket(),
            title: title.to_owned(),
            subtitle: String::new(),
            tags: Vec::new(),
            difficulty: String::new(),
            status: "Draft".to_owned(),
            completeness: 0,
            depends_on: Vec::new(),
            auto: false,
            parse_error: None,
            words: title.split_whitespace().count(),
            modified_ms: 0,
        })
    }

    /// Create a new chapter from a localized starter template.
    pub fn create_chapter(
        &self,
        title: &str,
        template: TemplateKind,
        locale: Locale,
    ) -> Result<DocumentEntry, DomainError> {
        let source = self.source_dir();
        std::fs::create_dir_all(&source).map_err(io_err(&source))?;
        let title = if title.trim().is_empty() {
            "Untitled"
        } else {
            title.trim()
        };
        let id = self.next_id()?;
        let slug = slugify(title);
        let file_name = unique_file_name(&source, &slug, "mdx");
        let path = source.join(file_name);
        let fm = Frontmatter {
            id: id.bracket(),
            title: title.to_owned(),
            status: "Draft".to_owned(),
            ..Frontmatter::default()
        };
        let body = templates::body(locale, template, title);
        let content = new_document_source(&fm, &body)?;
        self.write_document(&path, &content)?;
        let words = crate::frontmatter::word_count(&body);
        Ok(DocumentEntry {
            path: path.clone(),
            file_name: path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_owned(),
            id: id.bracket(),
            title: title.to_owned(),
            subtitle: String::new(),
            tags: Vec::new(),
            difficulty: String::new(),
            status: "Draft".to_owned(),
            completeness: 0,
            depends_on: Vec::new(),
            auto: false,
            parse_error: None,
            words,
            modified_ms: 0,
        })
    }

    /// Move a document one position earlier (`delta = -1`) or later (`delta = 1`)
    /// by swapping its `[X.Y.Z]` ID with its neighbor.
    ///
    /// Swapping IDs instead of renaming files keeps filenames and links stable
    /// while preserving the engine's canonical ID-based ordering. Documents
    /// without frontmatter get one materialized with the borrowed ID.
    pub fn move_document(
        &self,
        path: &Path,
        delta: i32,
    ) -> Result<Vec<DocumentEntry>, DomainError> {
        if delta != -1 && delta != 1 {
            return Err(DomainError::Invalid(
                "chapter move delta must be -1 or 1".to_owned(),
            ));
        }
        let docs = self.list_documents()?;
        let Some(index) = docs.iter().position(|doc| doc.path == path) else {
            return Err(DomainError::Invalid(format!(
                "document not found: {}",
                path.display()
            )));
        };
        let target_index = if delta < 0 {
            if index == 0 {
                return Ok(docs);
            }
            index - 1
        } else {
            if index + 1 >= docs.len() {
                return Ok(docs);
            }
            index + 1
        };
        let current = &docs[index];
        let neighbor = &docs[target_index];
        let current_id = DocumentId::parse(&current.id)
            .ok_or_else(|| DomainError::Invalid(format!("invalid document id: {}", current.id)))?;
        let neighbor_id = DocumentId::parse(&neighbor.id)
            .ok_or_else(|| DomainError::Invalid(format!("invalid document id: {}", neighbor.id)))?;
        self.set_document_id(current, &neighbor_id)?;
        self.set_document_id(neighbor, &current_id)?;
        self.list_documents()
    }

    fn set_document_id(&self, entry: &DocumentEntry, id: &DocumentId) -> Result<(), DomainError> {
        let raw = self.read_document(&entry.path)?;
        let split = split_source(&raw)?;
        let updated = if let Some(mut fm) = split.frontmatter {
            fm.id = id.bracket();
            update_frontmatter(&raw, &fm)?
        } else {
            let fm = Frontmatter {
                id: id.bracket(),
                title: entry.title.clone(),
                status: entry.status.clone(),
                ..Frontmatter::default()
            };
            new_document_source(&fm, split.body)?
        };
        self.write_document(&entry.path, &updated)
    }

    /// Rename a document file (keeps content and frontmatter untouched).
    ///
    /// Only the final path component can change; it must keep a supported
    /// extension and stay inside the project.
    pub fn rename_document(
        &self,
        path: &Path,
        new_file_name: &str,
    ) -> Result<PathBuf, DomainError> {
        self.ensure_inside_source(path)?;
        validate_doc_extension(path)?;
        if new_file_name.contains(['/', '\\']) || new_file_name.contains("..") {
            return Err(DomainError::Invalid("invalid file name".to_owned()));
        }
        let lower = new_file_name.to_ascii_lowercase();
        if !(lower.ends_with(".mdx") || lower.ends_with(".md") || lower.ends_with(".txt")) {
            return Err(DomainError::Invalid(
                "documents must use .md, .mdx, or .txt".to_owned(),
            ));
        }
        if !path.is_file() {
            return Err(DomainError::Invalid(format!(
                "not a file: {}",
                path.display()
            )));
        }
        let target = path.with_file_name(new_file_name);
        if target.exists() && target != path {
            return Err(DomainError::Invalid(format!(
                "a file named {new_file_name} already exists"
            )));
        }
        std::fs::rename(path, &target).map_err(io_err(&target))?;
        Ok(target)
    }

    /// Move a document to `.pretty-converter/trash/` (never hard-deletes).
    pub fn delete_document(&self, path: &Path) -> Result<PathBuf, DomainError> {
        self.ensure_inside_source(path)?;
        if !path.is_file() {
            return Err(DomainError::Invalid(format!(
                "not a file: {}",
                path.display()
            )));
        }
        let trash = self.meta_dir().join("trash");
        std::fs::create_dir_all(&trash).map_err(io_err(&trash))?;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("document");
        let target = trash.join(format!("{nanos}-{file_name}"));
        std::fs::rename(path, &target).map_err(io_err(&target))?;
        Ok(target)
    }

    /// Frontmatter + body of an existing source file.
    pub fn parse_document(
        &self,
        path: &Path,
    ) -> Result<(Option<Frontmatter>, String), DomainError> {
        let raw = self.read_document(path)?;
        let split = split_source(&raw)?;
        Ok((split.frontmatter, split.body.to_owned()))
    }

    /// Resolve the project-local themes directory.
    pub fn themes_dir(&self) -> PathBuf {
        self.root.join("themes")
    }

    fn ensure_document_path(&self, path: &Path) -> Result<(), DomainError> {
        self.ensure_inside_source(path)?;
        let parent = path
            .parent()
            .ok_or_else(|| DomainError::Invalid("document path has no parent".to_owned()))?;
        if !parent.exists() {
            return Err(DomainError::Invalid(format!(
                "parent directory does not exist: {}",
                parent.display()
            )));
        }
        validate_doc_extension(path)
    }

    fn ensure_inside_source(&self, path: &Path) -> Result<(), DomainError> {
        let absolute = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.root.join(path)
        };
        let normalized = normalize_lexical(&absolute);
        let source = normalize_lexical(&self.source_dir());
        if !normalized.starts_with(&source) {
            return Err(DomainError::Invalid(format!(
                "path is outside the source directory: {}",
                path.display()
            )));
        }
        Ok(())
    }

    /// Ensure a path is inside the project root (used by project-scoped files).
    pub fn ensure_inside_project(&self, path: &Path) -> Result<(), DomainError> {
        let absolute = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.root.join(path)
        };
        let normalized = normalize_lexical(&absolute);
        if !normalized.starts_with(&self.root) {
            return Err(DomainError::Invalid(format!(
                "path is outside the project: {}",
                path.display()
            )));
        }
        Ok(())
    }
}

fn validate_doc_extension(path: &Path) -> Result<(), DomainError> {
    let lower = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(lower.as_str(), "md" | "mdx" | "txt") {
        return Err(DomainError::Invalid(
            "documents must use .md, .mdx, or .txt".to_owned(),
        ));
    }
    Ok(())
}

fn normalize_lexical(path: &Path) -> PathBuf {
    use std::path::Component;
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

/// Lowercase, hyphen-separated filename slug limited to ASCII alphanumerics.
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = true;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        "untitled".to_owned()
    } else {
        slug.to_owned()
    }
}

fn unique_file_name(dir: &Path, slug: &str, ext: &str) -> String {
    let candidate = format!("{slug}.{ext}");
    if !dir.join(&candidate).exists() {
        return candidate;
    }
    for n in 2..10_000 {
        let candidate = format!("{slug}-{n}.{ext}");
        if !dir.join(&candidate).exists() {
            return candidate;
        }
    }
    format!("{slug}-{}.{ext}", std::process::id())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn setup() -> (tempfile::TempDir, Project) {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open_or_init_default(dir.path()).unwrap();
        std::fs::create_dir_all(project.source_dir()).unwrap();
        (dir, project)
    }

    #[test]
    fn creates_project_scaffold_when_missing() {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open_or_init_default(dir.path()).unwrap();
        assert!(dir.path().join(CONFIG_FILE).is_file());
        assert_eq!(project.config().source, "book");
        assert_eq!(project.root(), std::fs::canonicalize(dir.path()).unwrap());
    }

    #[test]
    fn slugifies_titles() {
        assert_eq!(slugify("My First Book!"), "my-first-book");
        assert_eq!(slugify("  "), "untitled");
        assert_eq!(slugify("A--B"), "a-b");
        assert_eq!(slugify("Ñandú práctico"), "and-pr-ctico");
    }

    #[test]
    fn creates_lists_updates_and_renames_documents() {
        let (_dir, project) = setup();
        let first = project.create_document("Introduction").unwrap();
        assert_eq!(first.id, "[1.0.0]");
        assert_eq!(first.file_name, "introduction.mdx");
        let second = project.create_document("Getting Started").unwrap();
        assert_eq!(second.id, "[2.0.0]");

        let docs = project.list_documents().unwrap();
        assert_eq!(docs.len(), 2);
        assert_eq!(docs[0].title, "Introduction");

        let mut fm = project.parse_document(&first.path).unwrap().0.unwrap();
        fm.title = "Welcome".to_owned();
        let updated = project.update_frontmatter(&first.path, &fm).unwrap();
        assert!(updated.contains("title: Welcome"));
        let docs = project.list_documents().unwrap();
        assert_eq!(docs[0].title, "Welcome");

        let renamed = project
            .rename_document(&first.path, "01-welcome.mdx")
            .unwrap();
        assert_eq!(
            renamed.file_name().unwrap().to_str().unwrap(),
            "01-welcome.mdx"
        );
        assert!(!first.path.exists());
        assert!(renamed.exists());

        let trashed = project.delete_document(&renamed).unwrap();
        assert!(!renamed.exists());
        assert!(trashed.exists());
        assert!(trashed.starts_with(project.meta_dir().join("trash")));
    }

    #[test]
    fn refuses_paths_outside_project_and_bad_extensions() {
        let (dir, project) = setup();
        let outside = dir.path().join("outside.mdx");
        std::fs::write(&outside, "x").unwrap();
        assert!(project.read_document(&outside).is_err());
        assert!(project.write_document(&outside, "y").is_err());
        let bad = project.source_dir().join("bad.exe");
        std::fs::write(&bad, "x").unwrap();
        assert!(project.read_document(&bad).is_err());
        assert!(project.rename_document(&bad, "bad.mdx").is_err());
    }

    #[test]
    fn duplicate_titles_get_unique_file_names() {
        let (_dir, project) = setup();
        let first = project.create_document("Notes").unwrap();
        let second = project.create_document("Notes").unwrap();
        assert_eq!(first.file_name, "notes.mdx");
        assert_eq!(second.file_name, "notes-2.mdx");
        assert_ne!(first.id, second.id);
    }

    #[test]
    fn list_documents_handles_missing_source_dir() {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::open_or_init_default(dir.path()).unwrap();
        assert!(project.list_documents().unwrap().is_empty());
        let created = project.create_document("First").unwrap();
        assert!(created.path.exists());
    }

    #[test]
    fn config_save_and_reload() {
        let (_dir, mut project) = setup();
        project.config_mut().title = "Changed".to_owned();
        project.save_config().unwrap();
        project.reload_config().unwrap();
        assert_eq!(project.config().title, "Changed");
    }

    #[test]
    fn creates_chapters_with_localized_templates() {
        let (_dir, project) = setup();
        let chapter = project
            .create_chapter("First Steps", TemplateKind::Chapter, Locale::En)
            .unwrap();
        assert_eq!(chapter.id, "[1.0.0]");
        assert_eq!(chapter.status, "Draft");
        let raw = std::fs::read_to_string(&chapter.path).unwrap();
        assert!(raw.contains("# First Steps"));
        assert!(raw.contains("## Key ideas"));
        let es = project
            .create_chapter("Primeros pasos", TemplateKind::Notes, Locale::Es)
            .unwrap();
        assert_eq!(es.id, "[2.0.0]");
        let raw = std::fs::read_to_string(&es.path).unwrap();
        assert!(raw.contains("## Ideas clave"));
    }

    #[test]
    fn moves_chapters_by_swapping_ids_and_preserves_content() {
        let (_dir, project) = setup();
        let one = project.create_document("One").unwrap();
        let two = project.create_document("Two").unwrap();
        let three = project.create_document("Three").unwrap();
        // Give the middle document an extra key to check preservation.
        let raw = std::fs::read_to_string(&two.path).unwrap();
        let with_extra = raw.replace("status: Draft", "status: Draft\ncustom: keep");
        std::fs::write(&two.path, with_extra).unwrap();

        let docs = project.move_document(&two.path, -1).unwrap();
        let titles: Vec<&str> = docs.iter().map(|d| d.title.as_str()).collect();
        assert_eq!(titles, ["Two", "One", "Three"]);
        assert_eq!(docs[0].path, two.path);
        assert_eq!(docs[0].id, "[1.0.0]");
        assert_eq!(docs[1].id, "[2.0.0]");
        let moved_two = std::fs::read_to_string(&two.path).unwrap();
        assert!(moved_two.contains("custom: keep"));
        assert!(moved_two.contains("# Two"));
        assert!(
            std::fs::read_to_string(&one.path)
                .unwrap()
                .contains("# One")
        );

        let docs = project.move_document(&one.path, 1).unwrap();
        let titles: Vec<&str> = docs.iter().map(|d| d.title.as_str()).collect();
        assert_eq!(titles, ["Two", "Three", "One"]);
        let _ = three;

        // Boundary moves are a no-op.
        let docs = project.move_document(&two.path, -1).unwrap();
        assert_eq!(docs[0].title, "Two");
        assert!(project.move_document(&two.path, 2).is_err());
    }

    #[test]
    fn moving_documents_without_frontmatter_materializes_ids() {
        let (_dir, project) = setup();
        let source = project.source_dir();
        std::fs::create_dir_all(&source).unwrap();
        let first = source.join("01-alpha.md");
        let second = source.join("02-beta.md");
        std::fs::write(&first, "# Alpha\n").unwrap();
        std::fs::write(&second, "# Beta\n").unwrap();
        let docs = project.list_documents().unwrap();
        assert_eq!(docs[0].title, "Alpha");
        let moved = project.move_document(&first, 1).unwrap();
        assert_eq!(moved[0].title, "Beta");
        assert_eq!(moved[0].id, "[1.0.0]");
        assert_eq!(moved[1].title, "Alpha");
        assert_eq!(moved[1].id, "[2.0.0]");
        let raw = std::fs::read_to_string(&first).unwrap();
        let split = split_source(&raw).unwrap();
        let fm = split.frontmatter.expect("frontmatter materialized");
        assert_eq!(fm.id, "[2.0.0]");
        assert_eq!(fm.title, "Alpha");
        assert!(raw.contains("# Alpha"));
    }
}
