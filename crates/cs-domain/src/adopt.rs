//! Turning ordinary document folders into Converter Studio notebooks and
//! importing their documents into fresh projects.

use std::path::{Path, PathBuf};

use crate::config::{CONFIG_FILE, Config};
use crate::frontmatter::humanize_title;
use crate::project::Project;
use crate::{DomainError, atomic_write, io_err};

const MAX_SCAN_DEPTH: usize = 6;
const MAX_SCAN_FILES: usize = 500;

/// Result of adopting a folder in place.
#[derive(Debug, Clone)]
pub struct AdoptResult {
    pub project: Project,
    pub created_config: bool,
    pub documents: usize,
}

/// Result of copying a folder into a brand-new notebook.
#[derive(Debug, Clone)]
pub struct ImportResult {
    pub project: Project,
    pub copied: usize,
}

/// Whether a file extension is one of the supported document formats.
pub fn is_document_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("md" | "mdx" | "txt")
    )
}

/// Recursively find `.md`, `.mdx`, and `.txt` documents (deterministic order,
/// skipping hidden folders/files and bounded for large home directories).
pub fn find_documents(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut visited = 0_usize;
    collect(dir, 0, &mut visited, &mut out);
    out.sort();
    out
}

fn collect(dir: &Path, depth: usize, visited: &mut usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_SCAN_DEPTH || out.len() >= MAX_SCAN_FILES || *visited >= 2000 {
        return;
    }
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    *visited += 1;
    let mut entries: Vec<_> = read.flatten().collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        if out.len() >= MAX_SCAN_FILES {
            return;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() {
            collect(&path, depth + 1, visited, out);
        } else if file_type.is_file() && is_document_file(&path) {
            out.push(path);
        }
    }
}

/// Title suggestion derived from a folder name (`my-book` → `My Book`).
pub fn folder_title(dir: &Path) -> String {
    dir.file_name()
        .and_then(|name| name.to_str())
        .map_or_else(|| "Untitled".to_owned(), humanize_title)
}

/// Adopt a folder in place: write `go-pretty-converter.yml` with `source: .`
/// when absent, leaving every document untouched.
pub fn adopt_folder(dir: &Path, title: Option<&str>) -> Result<AdoptResult, DomainError> {
    let canonical = std::fs::canonicalize(dir).map_err(io_err(dir))?;
    if !canonical.is_dir() {
        return Err(DomainError::Invalid(format!(
            "not a folder: {}",
            dir.display()
        )));
    }
    let config_path = canonical.join(CONFIG_FILE);
    if config_path.exists() {
        let project = Project::open(&canonical)?;
        let documents = project.list_documents()?.len();
        return Ok(AdoptResult {
            project,
            created_config: false,
            documents,
        });
    }

    let documents = find_documents(&canonical).len();
    if documents == 0 {
        return Err(DomainError::Invalid(
            "no .md, .mdx, or .txt documents found in this folder".to_owned(),
        ));
    }
    let title = title
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map_or_else(|| folder_title(&canonical), str::to_owned);
    let config = Config {
        title,
        source: ".".to_owned(),
        ..Config::default()
    };
    config.save(&config_path)?;
    let project = Project::open(&canonical)?;
    Ok(AdoptResult {
        project,
        created_config: true,
        documents,
    })
}

/// Copy a folder's documents into a brand-new sibling notebook named
/// `<folder>-notebook` (with a numeric suffix when that name is taken).
pub fn import_into_new_project(
    source_dir: &Path,
    title: Option<&str>,
) -> Result<ImportResult, DomainError> {
    let source = std::fs::canonicalize(source_dir).map_err(io_err(source_dir))?;
    if !source.is_dir() {
        return Err(DomainError::Invalid(format!(
            "not a folder: {}",
            source_dir.display()
        )));
    }
    let documents = find_documents(&source);
    if documents.is_empty() {
        return Err(DomainError::Invalid(
            "no .md, .mdx, or .txt documents found in this folder".to_owned(),
        ));
    }
    let parent = source.parent().ok_or_else(|| {
        DomainError::Invalid("cannot create a sibling notebook for a filesystem root".to_owned())
    })?;
    let source_name = source
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("documents");
    let base = format!("{source_name}-notebook");
    let target = unique_directory(parent, &base).ok_or_else(|| {
        DomainError::Invalid("could not find a free folder name for the new notebook".to_owned())
    })?;

    let result = (|| -> Result<Project, DomainError> {
        let book_dir = target.join("book");
        std::fs::create_dir_all(&book_dir).map_err(io_err(&book_dir))?;
        let title = title
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map_or_else(|| folder_title(&source), str::to_owned);
        let config = Config {
            title,
            source: "book".to_owned(),
            ..Config::default()
        };
        config.save(&target.join(CONFIG_FILE))?;
        for document in &documents {
            let relative = document.strip_prefix(&source).map_err(|_| {
                DomainError::Invalid(format!(
                    "document is outside the source folder: {}",
                    document.display()
                ))
            })?;
            let destination = book_dir.join(relative);
            let parent = destination.parent().unwrap_or(&book_dir);
            std::fs::create_dir_all(parent).map_err(io_err(parent))?;
            let bytes = std::fs::read(document).map_err(io_err(document))?;
            atomic_write(&destination, &bytes)?;
        }
        Project::open(&target)
    })();

    match result {
        Ok(project) => Ok(ImportResult {
            project,
            copied: documents.len(),
        }),
        Err(err) => {
            let _ = std::fs::remove_dir_all(&target);
            Err(err)
        },
    }
}

fn unique_directory(parent: &Path, base: &str) -> Option<PathBuf> {
    let first = parent.join(base);
    if !first.exists() {
        return Some(first);
    }
    for n in 2..10_000 {
        let candidate = parent.join(format!("{base}-{n}"));
        if !candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn finds_documents_recursively_and_skips_hidden_and_other_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("notes")).unwrap();
        std::fs::create_dir_all(root.join(".hidden")).unwrap();
        std::fs::write(root.join("01-intro.mdx"), "# Intro\n").unwrap();
        std::fs::write(root.join("notes/extra.md"), "# Extra\n").unwrap();
        std::fs::write(root.join("raw.txt"), "Raw\n").unwrap();
        std::fs::write(root.join("cover.png"), "x").unwrap();
        std::fs::write(root.join(".hidden/secret.md"), "# no\n").unwrap();
        let found = find_documents(root);
        assert_eq!(found.len(), 3);
        assert!(found.iter().any(|p| p.ends_with("01-intro.mdx")));
        assert!(found.iter().any(|p| p.ends_with("notes/extra.md")));
        assert!(found.iter().any(|p| p.ends_with("raw.txt")));
    }

    #[test]
    fn adopts_folder_in_place_and_preserves_documents() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("my-book");
        std::fs::create_dir_all(root.join("extra")).unwrap();
        std::fs::write(root.join("01-intro.md"), "# Intro\n").unwrap();
        std::fs::write(root.join("extra/02-more.mdx"), "# More\n").unwrap();

        let result = adopt_folder(&root, None).unwrap();
        assert!(result.created_config);
        assert_eq!(result.documents, 2);
        let config_text = std::fs::read_to_string(root.join(CONFIG_FILE)).unwrap();
        assert!(config_text.contains("title: My Book"));
        assert!(config_text.contains("source: ."));
        // Documents stay in place.
        assert!(root.join("01-intro.md").is_file());
        assert!(root.join("extra/02-more.mdx").is_file());
        let docs = result.project.list_documents().unwrap();
        assert_eq!(docs.len(), 2);
    }

    #[test]
    fn adopting_existing_project_keeps_its_config() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("book");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("a.md"), "# A\n").unwrap();
        Config {
            title: "Original".to_owned(),
            source: ".".to_owned(),
            ..Config::default()
        }
        .save(&root.join(CONFIG_FILE))
        .unwrap();
        let result = adopt_folder(&root, Some("Ignored")).unwrap();
        assert!(!result.created_config);
        assert_eq!(result.project.config().title, "Original");
    }

    #[test]
    fn adopt_requires_documents_and_folder() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("cover.png"), "x").unwrap();
        assert!(adopt_folder(dir.path(), None).is_err());
        assert!(adopt_folder(&dir.path().join("missing"), None).is_err());
    }

    #[test]
    fn imports_documents_into_sibling_notebook_with_unique_names() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("shared-notes");
        std::fs::create_dir_all(source.join("nested")).unwrap();
        std::fs::write(source.join("01-intro.md"), "# Intro\n").unwrap();
        std::fs::write(source.join("nested/02-next.mdx"), "# Next\n").unwrap();
        std::fs::write(source.join("ignore.png"), "x").unwrap();

        let first = import_into_new_project(&source, None).unwrap();
        assert_eq!(first.copied, 2);
        let target = dir.path().join("shared-notes-notebook");
        assert_eq!(
            first.project.root(),
            std::fs::canonicalize(&target).unwrap()
        );
        assert_eq!(first.project.config().title, "Shared Notes");
        assert!(target.join("book/01-intro.md").is_file());
        assert!(target.join("book/nested/02-next.mdx").is_file());
        assert!(!target.join("book/ignore.png").exists());
        // Source is untouched.
        assert!(source.join("01-intro.md").is_file());
        assert_eq!(first.project.list_documents().unwrap().len(), 2);

        let second = import_into_new_project(&source, Some("Copy")).unwrap();
        assert_eq!(second.project.config().title, "Copy");
        assert!(
            dir.path()
                .join("shared-notes-notebook-2")
                .join(CONFIG_FILE)
                .is_file()
        );
    }

    #[test]
    fn import_requires_documents() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("empty");
        std::fs::create_dir_all(&source).unwrap();
        assert!(import_into_new_project(&source, None).is_err());
        assert!(!dir.path().join("empty-notebook").exists());
    }
}
