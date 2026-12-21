//! MDX frontmatter parsing, sorting, and filename-derived fallbacks.
//!
//! The rules mirror `go-pretty-converter/mdx` so the editor and the engine
//! agree on document order, auto-generated IDs, and titles.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;

use crate::DomainError;

/// Parsed `[major.minor.patch]` document identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DocumentId {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl DocumentId {
    /// Parse the strict `[X.Y.Z]` format used by the engine.
    pub fn parse(raw: &str) -> Option<Self> {
        let inner = raw.trim().strip_prefix('[')?.strip_suffix(']')?;
        let mut parts = inner.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
        })
    }

    /// Render as `[X.Y.Z]`.
    pub fn bracket(self) -> String {
        format!("[{}.{}.{}]", self.major, self.minor, self.patch)
    }
}

impl std::fmt::Display for DocumentId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}.{}.{}]", self.major, self.minor, self.patch)
    }
}

/// Typed view over a document's YAML frontmatter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Frontmatter {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub subtitle: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub difficulty: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub completeness: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

impl Frontmatter {
    /// Validated document ID, if the frontmatter carries a valid one.
    pub fn doc_id(&self) -> Option<DocumentId> {
        DocumentId::parse(&self.id)
    }
}

/// Source split into an optional frontmatter block and body.
#[derive(Debug, Clone, PartialEq)]
pub struct SplitSource<'a> {
    /// Parsed frontmatter, when the file starts with a `---` block.
    pub frontmatter: Option<Frontmatter>,
    /// Byte range of the entire frontmatter block including delimiters.
    pub frontmatter_range: Option<std::ops::Range<usize>>,
    /// Body after the frontmatter block (or the whole source).
    pub body: &'a str,
}

/// Split raw MDX source into frontmatter and body.
///
/// A file with no leading `---` has no frontmatter. A block that starts but
/// fails to parse is a hard error, matching the engine.
pub fn split_source(raw: &str) -> Result<SplitSource<'_>, DomainError> {
    let raw = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let Some(first_line_end) = raw.find('\n') else {
        return Ok(SplitSource {
            frontmatter: None,
            frontmatter_range: None,
            body: raw,
        });
    };
    let first_line = raw[..first_line_end].trim_end_matches('\r');
    if first_line != "---" {
        return Ok(SplitSource {
            frontmatter: None,
            frontmatter_range: None,
            body: raw,
        });
    }

    let mut cursor = first_line_end + 1;
    let yaml_start = cursor;
    let mut closing: Option<(usize, usize, usize)> = None; // (delim start, delim end, body start)
    for line in raw[cursor..].split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed == "---" {
            let delim_start = cursor;
            let delim_end = cursor + line.len();
            closing = Some((delim_start, delim_end, delim_end));
            break;
        }
        cursor += line.len();
    }
    let Some((delim_start, delim_end, body_start)) = closing else {
        return Err(DomainError::Parse(
            "frontmatter block starts with `---` but has no closing `---`".to_owned(),
        ));
    };
    let yaml = &raw[yaml_start..delim_start];
    let frontmatter: Frontmatter =
        serde_yaml_ng::from_str(yaml).map_err(|e| DomainError::Parse(e.to_string()))?;
    Ok(SplitSource {
        frontmatter: Some(frontmatter),
        frontmatter_range: Some(0..delim_end),
        body: &raw[body_start..],
    })
}

/// Parse frontmatter from a full source string (used by tests and form views).
pub fn parse_frontmatter(raw: &str) -> Result<Option<Frontmatter>, DomainError> {
    Ok(split_source(raw)?.frontmatter)
}

/// Serialize frontmatter as a YAML document with delimiters.
pub fn render_frontmatter(fm: &Frontmatter) -> Result<String, DomainError> {
    let yaml = serde_yaml_ng::to_string(fm).map_err(|e| DomainError::Parse(e.to_string()))?;
    Ok(format!("---\n{yaml}---\n"))
}

/// Replace (or prepend) the frontmatter block while preserving the body.
pub fn update_frontmatter(raw: &str, fm: &Frontmatter) -> Result<String, DomainError> {
    let split = split_source(raw)?;
    let header = render_frontmatter(fm)?;
    if let Some(range) = split.frontmatter_range {
        let body = raw[range.end..].trim_start_matches(['\r', '\n']);
        let separator = if body.is_empty() { "" } else { "\n" };
        Ok(format!("{header}{separator}{body}"))
    } else {
        let body = raw.trim_start_matches(['\r', '\n']);
        let separator = if body.is_empty() { "" } else { "\n" };
        Ok(format!("{header}{separator}{body}"))
    }
}

/// Build a brand-new MDX document with the given frontmatter and body.
pub fn new_document_source(fm: &Frontmatter, body: &str) -> Result<String, DomainError> {
    let header = render_frontmatter(fm)?;
    let body = body.trim_start_matches(['\r', '\n']);
    let separator = if body.is_empty() { "" } else { "\n" };
    Ok(format!("{header}{separator}{body}"))
}

/// A document split for the writer editor: frontmatter metadata is managed by
/// the app chrome, so the editing surface only sees the clean chapter body.
#[derive(Debug, Clone, PartialEq)]
pub struct EditableSource {
    /// Parsed frontmatter, if the file has a valid block.
    pub frontmatter: Option<Frontmatter>,
    /// Original raw frontmatter block including both `---` delimiters.
    pub header: String,
    /// Chapter body without leading blank lines.
    pub body: String,
}

/// Split raw source into metadata and a clean editing body.
pub fn editable_source(raw: &str) -> Result<EditableSource, DomainError> {
    let split = split_source(raw)?;
    let header = split
        .frontmatter_range
        .clone()
        .and_then(|range| raw.get(..range.end))
        .unwrap_or_default()
        .to_owned();
    Ok(EditableSource {
        frontmatter: split.frontmatter,
        header,
        body: split.body.trim_start_matches(['\r', '\n']).to_owned(),
    })
}

/// Join a frontmatter block (if any) with the edited body.
///
/// The stored header is kept verbatim until metadata changes, so saving a
/// chapter only touches its body and preserves the user's frontmatter quoting
/// and extra keys.
pub fn compose_document(header: &str, body: &str) -> String {
    if header.trim().is_empty() {
        return body.to_owned();
    }
    if body.trim().is_empty() {
        return header.to_owned();
    }
    let header = header.trim_end_matches(['\r', '\n']);
    let body = body.trim_start_matches(['\r', '\n']);
    format!("{header}\n\n{body}")
}

/// Update a leading `# Old title` heading when a chapter is renamed.
///
/// Only the first non-empty line is touched, and only when it matches the old
/// title exactly, so custom intro text is never rewritten.
pub fn rename_heading(body: &str, old_title: &str, new_title: &str) -> String {
    let old_title = old_title.trim();
    let new_title = new_title.trim();
    if old_title.is_empty() || new_title.is_empty() || old_title == new_title {
        return body.to_owned();
    }
    let expected = format!("# {old_title}");
    for (offset, line) in body.split_inclusive('\n').scan(0_usize, |start, line| {
        let at = *start;
        *start += line.len();
        Some((at, line))
    }) {
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.trim().is_empty() {
            continue;
        }
        if trimmed.trim_end() == expected {
            let suffix = &line[trimmed.len()..];
            let mut out = String::with_capacity(body.len() + new_title.len());
            out.push_str(&body[..offset]);
            out.push_str("# ");
            out.push_str(new_title);
            out.push_str(suffix);
            out.push_str(&body[offset + line.len()..]);
            return out;
        }
        break;
    }
    body.to_owned()
}

/// Convert a filename fragment into a title (`getting-started` -> `Getting Started`).
pub fn humanize_title(name: &str) -> String {
    let replaced = name.trim().replace(['-', '_'], " ");
    let mut out = Vec::new();
    for word in replaced.split_whitespace() {
        let mut chars = word.chars();
        let Some(first) = chars.next() else { continue };
        let mut capitalized = first.to_uppercase().collect::<String>();
        capitalized.push_str(chars.as_str());
        out.push(capitalized);
    }
    if out.is_empty() {
        "Untitled".to_owned()
    } else {
        out.join(" ")
    }
}

/// Split a filename stem into an optional numeric major prefix and remaining slug.
pub fn split_numeric_prefix(stem: &str) -> (Option<u32>, &str) {
    let digits_len = stem.chars().take_while(char::is_ascii_digit).count();
    if digits_len == 0 || digits_len == stem.len() {
        return (None, stem);
    }
    let digits = &stem[..digits_len];
    let rest = &stem[digits_len..];
    let Some(separator) = rest.chars().next() else {
        return (None, stem);
    };
    if !matches!(separator, '-' | '_' | '.' | ' ') {
        return (None, stem);
    }
    let slug = rest[separator.len_utf8()..].trim();
    if slug.is_empty() {
        return (None, stem);
    }
    match digits.parse::<u32>() {
        Ok(major) => (Some(major), slug),
        Err(_) => (None, stem),
    }
}

/// Summary of a source document discovered in a project.
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentEntry {
    pub path: PathBuf,
    pub file_name: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub tags: Vec<String>,
    pub difficulty: String,
    pub status: String,
    pub completeness: u32,
    pub depends_on: Vec<String>,
    pub auto: bool,
    pub parse_error: Option<String>,
    pub words: usize,
    pub modified_ms: i64,
}

impl DocumentEntry {
    /// Sort key derived from the bracketed ID.
    pub fn sort_key(&self) -> (u32, u32, u32) {
        DocumentId::parse(&self.id)
            .map(|id| (id.major, id.minor, id.patch))
            .unwrap_or((u32::MAX, u32::MAX, u32::MAX))
    }
}

/// Scan a source directory for `.md`, `.mdx`, and `.txt` documents.
///
/// Results are sorted by frontmatter ID (the engine's canonical order).
pub fn scan_documents(source_dir: &Path) -> Result<Vec<DocumentEntry>, DomainError> {
    let files = collect_source_files(source_dir)?;

    struct Pending {
        path: PathBuf,
        file_name: String,
        entry: Option<DocumentEntry>,
        numeric_major: Option<u32>,
        slug: String,
        words: usize,
        modified_ms: i64,
    }

    let mut pending = Vec::with_capacity(files.len());
    let mut max_major = 0_u32;

    for path in files {
        let raw = std::fs::read_to_string(&path).map_err(crate::io_err(&path))?;
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        let stem = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        let lower = file_name.to_ascii_lowercase();
        let is_plain_text = lower.ends_with(".txt");
        let modified_ms = modified_millis(&path);

        if is_plain_text {
            let (major, slug) = split_numeric_prefix(&stem);
            if let Some(major) = major {
                max_major = max_major.max(major);
            }
            pending.push(Pending {
                path,
                file_name,
                words: word_count(&raw),
                entry: None,
                numeric_major: major,
                slug: slug.to_owned(),
                modified_ms,
            });
            continue;
        }

        match split_source(&raw) {
            Ok(split) => {
                if let Some(fm) = split.frontmatter {
                    if let Some(id) = fm.doc_id() {
                        max_major = max_major.max(id.major);
                    }
                    let words = word_count(split.body);
                    pending.push(Pending {
                        path: path.clone(),
                        file_name: file_name.clone(),
                        words,
                        entry: Some(DocumentEntry {
                            path,
                            file_name,
                            id: fm.id,
                            title: fm.title,
                            subtitle: fm.subtitle,
                            tags: fm.tags,
                            difficulty: fm.difficulty,
                            status: fm.status,
                            completeness: fm.completeness,
                            depends_on: fm.depends_on,
                            auto: false,
                            parse_error: None,
                            words,
                            modified_ms,
                        }),
                        numeric_major: None,
                        slug: String::new(),
                        modified_ms,
                    });
                } else {
                    let (major, slug) = split_numeric_prefix(&stem);
                    if let Some(major) = major {
                        max_major = max_major.max(major);
                    }
                    pending.push(Pending {
                        path,
                        file_name,
                        words: word_count(split.body),
                        entry: None,
                        numeric_major: major,
                        slug: slug.to_owned(),
                        modified_ms,
                    });
                }
            },
            Err(err) => {
                let (major, slug) = split_numeric_prefix(&stem);
                if let Some(major) = major {
                    max_major = max_major.max(major);
                }
                pending.push(Pending {
                    path: path.clone(),
                    file_name: file_name.clone(),
                    words: word_count(&raw),
                    entry: Some(DocumentEntry {
                        path,
                        file_name,
                        id: String::new(),
                        title: humanize_title(slug),
                        subtitle: String::new(),
                        tags: Vec::new(),
                        difficulty: String::new(),
                        status: String::new(),
                        completeness: 0,
                        depends_on: Vec::new(),
                        auto: false,
                        parse_error: Some(err.to_string()),
                        words: word_count(&raw),
                        modified_ms,
                    }),
                    numeric_major: None,
                    slug: String::new(),
                    modified_ms,
                });
            },
        }
    }

    pending.sort_by(|a, b| a.path.cmp(&b.path));
    let mut next_major = max_major + 1;
    let mut entries = Vec::with_capacity(pending.len());
    for item in pending {
        if let Some(entry) = item.entry {
            entries.push(entry);
            continue;
        }
        let (id, title) = if let Some(major) = item.numeric_major {
            (
                DocumentId {
                    major,
                    minor: 0,
                    patch: 0,
                }
                .bracket(),
                humanize_title(&item.slug),
            )
        } else {
            let id = DocumentId {
                major: next_major,
                minor: 0,
                patch: 0,
            }
            .bracket();
            next_major += 1;
            (id, humanize_title(&item.slug))
        };
        entries.push(DocumentEntry {
            path: item.path,
            file_name: item.file_name,
            id,
            title,
            subtitle: String::new(),
            tags: Vec::new(),
            difficulty: String::new(),
            status: String::new(),
            completeness: 0,
            depends_on: Vec::new(),
            auto: true,
            parse_error: None,
            words: item.words,
            modified_ms: item.modified_ms,
        });
    }
    entries.sort_by(|a, b| {
        a.sort_key()
            .cmp(&b.sort_key())
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            .then_with(|| a.path.cmp(&b.path))
    });
    Ok(entries)
}

fn collect_source_files(dir: &Path) -> Result<Vec<PathBuf>, DomainError> {
    let mut out = Vec::new();
    collect_recursive(dir, &mut out)?;
    out.sort();
    Ok(out)
}

fn collect_recursive(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), DomainError> {
    let read = std::fs::read_dir(dir).map_err(crate::io_err(dir))?;
    for entry in read {
        let entry = entry.map_err(crate::io_err(dir))?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(crate::io_err(&path))?;
        if file_type.is_dir() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') {
                continue;
            }
            collect_recursive(&path, out)?;
        } else if file_type.is_file() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if name.ends_with(".mdx") || name.ends_with(".md") || name.ends_with(".txt") {
                out.push(path);
            }
        }
    }
    Ok(())
}

fn modified_millis(path: &Path) -> i64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Approximate word count (Unicode-aware via `split_whitespace`).
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn parses_document_ids() {
        assert_eq!(
            DocumentId::parse("[1.2.3]"),
            Some(DocumentId {
                major: 1,
                minor: 2,
                patch: 3
            })
        );
        assert_eq!(DocumentId::parse("[1.0.0]").unwrap().bracket(), "[1.0.0]");
        assert!(DocumentId::parse("1.0.0").is_none());
        assert!(DocumentId::parse("[1.0]").is_none());
        assert!(DocumentId::parse("[1.0.0.1]").is_none());
        assert!(DocumentId::parse("[a.b.c]").is_none());
        let mut ids = [
            DocumentId {
                major: 1,
                minor: 10,
                patch: 0,
            },
            DocumentId {
                major: 1,
                minor: 2,
                patch: 1,
            },
            DocumentId {
                major: 2,
                minor: 0,
                patch: 0,
            },
        ];
        ids.sort();
        assert_eq!(ids[0].bracket(), "[1.2.1]");
        assert_eq!(ids[1].bracket(), "[1.10.0]");
    }

    #[test]
    fn splits_frontmatter_and_body() {
        let raw = "---\nid: \"[1.0.0]\"\ntitle: Intro\ntags: [a, b]\ncompleteness: 80\ncustom: keep\n---\n\n# Heading\n\nBody";
        let split = split_source(raw).unwrap();
        let fm = split.frontmatter.as_ref().unwrap();
        assert_eq!(fm.id, "[1.0.0]");
        assert_eq!(fm.title, "Intro");
        assert_eq!(fm.tags, vec!["a", "b"]);
        assert_eq!(fm.completeness, 80);
        assert!(fm.extra.contains_key("custom"));
        assert_eq!(split.body, "\n# Heading\n\nBody");
        assert!(split.frontmatter_range.is_some());
    }

    #[test]
    fn file_without_frontmatter_is_all_body() {
        let raw = "# Just markdown\n";
        let split = split_source(raw).unwrap();
        assert!(split.frontmatter.is_none());
        assert_eq!(split.body, raw);
    }

    #[test]
    fn unterminated_frontmatter_is_an_error() {
        let err = split_source("---\nid: \"[1.0.0]\"\n").unwrap_err();
        assert!(err.to_string().contains("no closing"));
    }

    #[test]
    fn invalid_yaml_in_frontmatter_is_an_error() {
        let err = split_source("---\ntitle: [oops\n---\nbody").unwrap_err();
        assert!(matches!(err, DomainError::Parse(_)));
    }

    #[test]
    fn update_frontmatter_preserves_body_and_extra_keys() {
        let raw = "---\nid: \"[1.0.0]\"\ntitle: Old\ncustom: keep\n---\n\n# Body\n";
        let mut fm = parse_frontmatter(raw).unwrap().unwrap();
        fm.title = "New".to_owned();
        let updated = update_frontmatter(raw, &fm).unwrap();
        assert!(updated.contains("title: New"));
        assert!(updated.contains("custom: keep"));
        assert!(updated.ends_with("\n# Body\n"));
        let reparsed = parse_frontmatter(&updated).unwrap().unwrap();
        assert_eq!(reparsed.id, "[1.0.0]");
        assert_eq!(reparsed.title, "New");
        assert_eq!(reparsed.extra.get("custom").unwrap().as_str(), Some("keep"));
    }

    #[test]
    fn prepends_frontmatter_when_missing() {
        let fm = Frontmatter {
            id: "[2.0.0]".to_owned(),
            title: "Notes".to_owned(),
            ..Frontmatter::default()
        };
        let source = new_document_source(&fm, "# Hi\n").unwrap();
        assert!(source.starts_with("---\n"));
        let parsed = parse_frontmatter(&source).unwrap().unwrap();
        assert_eq!(parsed.id, "[2.0.0]");
        assert_eq!(parsed.title, "Notes");
        let updated = update_frontmatter("# Raw", &fm).unwrap();
        assert!(updated.ends_with("\n# Raw"));
    }

    #[test]
    fn humanizes_titles_and_splits_numeric_prefixes() {
        assert_eq!(humanize_title("getting-started"), "Getting Started");
        assert_eq!(humanize_title("field_notes"), "Field Notes");
        assert_eq!(humanize_title("  "), "Untitled");
        assert_eq!(
            split_numeric_prefix("02-getting-started"),
            (Some(2), "getting-started")
        );
        assert_eq!(split_numeric_prefix("10_notes"), (Some(10), "notes"));
        assert_eq!(split_numeric_prefix("intro"), (None, "intro"));
        assert_eq!(split_numeric_prefix("12"), (None, "12"));
        assert_eq!(split_numeric_prefix("3a"), (None, "3a"));
    }

    #[test]
    fn scans_documents_with_frontmatter_and_fallbacks() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("book");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(
            src.join("[1.1.0]-b.mdx"),
            "---\nid: \"[1.1.0]\"\ntitle: Beta\ntags: [x]\n---\n\nhello world",
        )
        .unwrap();
        std::fs::write(src.join("03-alpha.mdx"), "# Alpha\n\nplain markdown").unwrap();
        std::fs::write(src.join("notes.txt"), "one two three").unwrap();

        let docs = scan_documents(&src).unwrap();
        assert_eq!(docs.len(), 3);
        assert_eq!(docs[0].id, "[1.1.0]");
        assert_eq!(docs[0].title, "Beta");
        assert!(!docs[0].auto);
        assert_eq!(docs[0].words, 2);

        assert_eq!(docs[1].id, "[3.0.0]");
        assert_eq!(docs[1].title, "Alpha");
        assert!(docs[1].auto);

        // Auto files are sorted by path: "03-alpha.mdx" then "notes.txt";
        // max major before pending assignment is 3, so notes gets 4.
        assert_eq!(docs[2].id, "[4.0.0]");
        assert_eq!(docs[2].title, "Notes");
        assert_eq!(docs[2].words, 3);
    }

    #[test]
    fn scan_reports_malformed_frontmatter_without_panicking() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("bad.mdx"), "---\ntitle: [oops\n---\nbody").unwrap();
        let docs = scan_documents(dir.path()).unwrap();
        assert_eq!(docs.len(), 1);
        assert!(docs[0].parse_error.is_some());
    }

    #[test]
    fn scans_nested_directories_and_skips_hidden_ones() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("chapters")).unwrap();
        std::fs::create_dir_all(dir.path().join(".hidden")).unwrap();
        std::fs::write(dir.path().join("chapters/01-one.md"), "# One").unwrap();
        std::fs::write(dir.path().join(".hidden/skip.mdx"), "# Skip").unwrap();
        let docs = scan_documents(dir.path()).unwrap();
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].title, "One");
    }

    #[test]
    fn editable_source_separates_header_and_clean_body() {
        let raw = "---\nid: \"[1.0.0]\"\ntitle: Intro\ncustom: keep\n---\n\n# Intro\n\nBody\n";
        let edit = editable_source(raw).unwrap();
        assert_eq!(edit.frontmatter.as_ref().unwrap().title, "Intro");
        assert!(edit.header.starts_with("---\n"));
        assert!(edit.header.ends_with("---\n"));
        assert_eq!(edit.body, "# Intro\n\nBody\n");
        // Unchanged header + body round-trips to the original source.
        assert_eq!(
            compose_document(&edit.header, &edit.body),
            "---\nid: \"[1.0.0]\"\ntitle: Intro\ncustom: keep\n---\n\n# Intro\n\nBody\n"
        );
        let plain = editable_source("# No frontmatter\n").unwrap();
        assert!(plain.frontmatter.is_none());
        assert!(plain.header.is_empty());
        assert_eq!(compose_document("", "# Only body\n"), "# Only body\n");
        assert_eq!(
            compose_document("---\nid: x\n---\n", ""),
            "---\nid: x\n---\n"
        );
    }

    #[test]
    fn rename_heading_only_touches_matching_first_heading() {
        let body = "# Old title\n\nText\n";
        assert_eq!(
            rename_heading(body, "Old title", "New title"),
            "# New title\n\nText\n"
        );
        assert_eq!(rename_heading(body, "Other", "New"), body);
        assert_eq!(
            rename_heading("\n# Old\r\nBody\n", "Old", "New"),
            "\n# New\r\nBody\n"
        );
        assert_eq!(
            rename_heading("Custom intro\n# Old\n", "Old", "New"),
            "Custom intro\n# Old\n"
        );
    }
}
