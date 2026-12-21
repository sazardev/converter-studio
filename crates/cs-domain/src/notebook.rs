//! Notebook-level view over a project's chapters: status normalization,
//! chapter numbering, and writing progress statistics.

use crate::frontmatter::DocumentEntry;

/// Normalized chapter writing status stored in frontmatter `status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ChapterStatus {
    Draft,
    InProgress,
    Done,
}

impl ChapterStatus {
    /// Parse a frontmatter status value loosely so imported documents work.
    pub fn from_raw(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "done" | "complete" | "completed" | "finished" | "ready" => Self::Done,
            "in progress" | "in-progress" | "progress" | "writing" | "review" => Self::InProgress,
            _ => Self::Draft,
        }
    }

    /// Canonical frontmatter value written back to disk.
    pub const fn canonical(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::InProgress => "In progress",
            Self::Done => "Done",
        }
    }
}

/// Aggregated notebook statistics derived from scanned documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NotebookStats {
    pub chapters: usize,
    pub words: usize,
    pub reading_minutes: u32,
    pub done: usize,
    pub in_progress: usize,
    pub draft: usize,
}

impl NotebookStats {
    /// Integer percentage of chapters marked done.
    pub const fn percent_done(&self) -> u32 {
        if self.chapters == 0 {
            return 0;
        }
        ((self.done as u64 * 100) / self.chapters as u64) as u32
    }
}

/// Visible chapter number for the writer-facing notebook.
///
/// Chapters are shown in their canonical engine order and numbered `01`, `02`,
/// … by position, even when legacy IDs use sub-chapters like `[1.1.0]`.
pub fn chapter_number(_entry: &DocumentEntry, index: usize) -> u32 {
    u32::try_from(index + 1).unwrap_or(u32::MAX)
}

/// Compute notebook statistics. Reading time assumes ~200 words per minute.
pub fn notebook_stats(docs: &[DocumentEntry]) -> NotebookStats {
    let mut stats = NotebookStats {
        chapters: docs.len(),
        ..NotebookStats::default()
    };
    for doc in docs {
        stats.words += doc.words;
        match ChapterStatus::from_raw(&doc.status) {
            ChapterStatus::Draft => stats.draft += 1,
            ChapterStatus::InProgress => stats.in_progress += 1,
            ChapterStatus::Done => stats.done += 1,
        }
    }
    stats.reading_minutes = if stats.words == 0 {
        0
    } else {
        u32::try_from(stats.words.div_ceil(200)).unwrap_or(u32::MAX)
    };
    stats
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::path::PathBuf;

    use super::*;

    fn entry(id: &str, status: &str, words: usize) -> DocumentEntry {
        DocumentEntry {
            path: PathBuf::from("/tmp/doc.mdx"),
            file_name: "doc.mdx".into(),
            id: id.into(),
            title: "Doc".into(),
            subtitle: String::new(),
            tags: Vec::new(),
            difficulty: String::new(),
            status: status.into(),
            completeness: 0,
            depends_on: Vec::new(),
            auto: false,
            parse_error: None,
            words,
            modified_ms: 0,
        }
    }

    #[test]
    fn normalizes_known_status_values() {
        assert_eq!(ChapterStatus::from_raw("Done"), ChapterStatus::Done);
        assert_eq!(ChapterStatus::from_raw("complete"), ChapterStatus::Done);
        assert_eq!(
            ChapterStatus::from_raw("in progress"),
            ChapterStatus::InProgress
        );
        assert_eq!(
            ChapterStatus::from_raw("Writing"),
            ChapterStatus::InProgress
        );
        assert_eq!(ChapterStatus::from_raw("Draft"), ChapterStatus::Draft);
        assert_eq!(ChapterStatus::from_raw(""), ChapterStatus::Draft);
        assert_eq!(ChapterStatus::Done.canonical(), "Done");
    }

    #[test]
    fn computes_stats_and_progress() {
        let docs = vec![
            entry("[1.0.0]", "Done", 250),
            entry("[2.0.0]", "In progress", 120),
            entry("[3.0.0]", "Draft", 130),
            entry("[4.0.0]", "", 0),
        ];
        let stats = notebook_stats(&docs);
        assert_eq!(stats.chapters, 4);
        assert_eq!(stats.words, 500);
        assert_eq!(stats.reading_minutes, 3);
        assert_eq!(stats.done, 1);
        assert_eq!(stats.in_progress, 1);
        assert_eq!(stats.draft, 2);
        assert_eq!(stats.percent_done(), 25);
        let empty = notebook_stats(&[]);
        assert_eq!(empty.percent_done(), 0);
        assert_eq!(empty.reading_minutes, 0);
    }

    #[test]
    fn numbers_chapters_by_position() {
        assert_eq!(chapter_number(&entry("[1.0.0]", "", 0), 0), 1);
        assert_eq!(chapter_number(&entry("[1.1.0]", "", 0), 1), 2);
        assert_eq!(chapter_number(&entry("", "", 0), 4), 5);
    }
}
