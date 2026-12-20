//! Serializable request/response types for the `pretty-converter` CLI.
//!
//! Shapes mirror the engine's `--json` output exactly (v0.12.1). Contract
//! tests parse real engine output so drift is caught before the app breaks.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Supported output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Pdf,
    Epub,
    Kindle,
}

impl Format {
    pub const ALL: [Self; 3] = [Self::Pdf, Self::Epub, Self::Kindle];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Epub => "epub",
            Self::Kindle => "kindle",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pdf" => Some(Self::Pdf),
            "epub" => Some(Self::Epub),
            "kindle" | "mobi" | "azw3" => Some(Self::Kindle),
            _ => None,
        }
    }
}

/// Overrides for a single conversion request.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConvertRequest {
    /// Selected output formats.
    pub formats: Vec<Format>,
    /// Output path, used to derive per-format paths like the engine does.
    pub output: Option<String>,
    /// Override output directory for all outputs.
    pub output_dir: Option<PathBuf>,
    /// Override file extension for Kindle output (`.mobi` or `.azw3`).
    pub kindle_extension: Option<String>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub author: Option<String>,
    pub theme: Option<String>,
    pub css: Option<String>,
    pub template: Option<String>,
    pub cover_image: Option<String>,
    pub timeout: Option<String>,
    pub language: Option<String>,
    pub fast: bool,
    pub no_cover: bool,
    pub no_toc: bool,
    pub no_page_numbers: bool,
    pub no_header: bool,
    pub no_outline: bool,
    pub no_tagged_pdf: bool,
    pub color_primary: Option<String>,
    pub color_accent: Option<String>,
    pub color_text: Option<String>,
    pub color_muted: Option<String>,
    pub color_bg: Option<String>,
    pub font_heading: Option<String>,
    pub font_body: Option<String>,
    pub font_code: Option<String>,
    pub density: Option<String>,
    pub allow_network_fonts: bool,
    pub chrome_path: Option<String>,
    pub calibre_path: Option<String>,
    pub verbose: bool,
}

/// Parsed `build --json` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildResult {
    pub documents: usize,
    pub outputs: Vec<BuildOutput>,
    pub duration_ms: u64,
    pub theme: String,
    pub warnings: Vec<BuildWarning>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildOutput {
    pub format: String,
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildWarning {
    pub check: String,
    pub message: String,
}

/// Parsed `analyze --json` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyzeReport {
    pub documents: usize,
    pub errors: usize,
    pub warnings: usize,
    pub info: usize,
    pub issues: Vec<AnalyzeIssue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyzeIssue {
    pub file: String,
    pub doc_id: String,
    pub doc_title: String,
    pub check: String,
    pub severity: String,
    pub message: String,
}

/// Options for `analyze`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AnalyzeOptions {
    pub strict: bool,
    pub max_table_columns: Option<u32>,
    pub max_code_line_length: Option<u32>,
    pub max_list_depth: Option<u32>,
    pub long_chapter_words: Option<u32>,
}

/// Parsed `check` output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckReport {
    pub files: Vec<CheckFile>,
    pub passed: usize,
    pub warnings: usize,
    pub errors: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckFile {
    pub path: String,
    pub status: CheckStatus,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Passed,
    Warning,
    Failed,
}

/// Parsed `format --json` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatResult {
    pub out_dir: String,
    pub documents: Vec<FormatDocument>,
    pub total_headings: usize,
    pub total_lists: usize,
    pub total_code_blocks: usize,
    pub total_paragraphs: usize,
    #[serde(default)]
    pub suggested_theme: String,
    #[serde(default)]
    pub suggested_category: String,
    #[serde(default)]
    pub verify_issues: Vec<AnalyzeIssue>,
    #[serde(default)]
    pub verify_errors: usize,
    #[serde(default)]
    pub verify_warnings: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatDocument {
    pub id: String,
    pub title: String,
    pub filename: String,
    pub headings: usize,
    pub lists: usize,
    pub code_blocks: usize,
    pub paragraphs: usize,
}

/// Request for `format` (raw `.txt` -> structured `.mdx`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatRequest {
    pub input: PathBuf,
    pub out_dir: PathBuf,
    pub title: String,
    pub author: String,
    pub force: bool,
    pub verify: bool,
}

/// Parsed `init --bare --json` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InitResult {
    pub directory: String,
    pub book_title: String,
    pub author: String,
    pub theme: String,
    pub source: String,
}

/// Custom theme discovered from disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomTheme {
    pub name: String,
    pub path: String,
    pub global: bool,
}

/// Parsed `theme list` output merged with builtin metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeList {
    pub builtin: Vec<ThemeSummary>,
    pub custom: Vec<CustomTheme>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeSummary {
    pub name: String,
    pub description: String,
    pub category: String,
    pub swatch: ThemeSwatch,
    pub sections: ThemeSections,
}

/// RGB colors used for flat gallery previews of engine themes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeSwatch {
    pub background: String,
    pub text: String,
    pub primary: String,
    pub accent: String,
    pub dark: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeSections {
    pub cover: bool,
    pub toc: bool,
    pub page_numbers: bool,
    pub header: bool,
}

/// Events emitted while a conversion runs.
#[derive(Debug, Clone)]
pub enum ConvertEvent {
    FormatStarted {
        format: Format,
        index: usize,
        total: usize,
        output_path: PathBuf,
    },
    FormatLog {
        format: Format,
        stream: StreamKind,
        line: String,
    },
    FormatFinished {
        format: Format,
        output_path: PathBuf,
        result: Result<BuildResult, String>,
        duration_ms: u64,
    },
    Finished {
        cancelled: bool,
    },
}

/// Outcome of a multi-format conversion.
#[derive(Debug, Clone)]
pub struct ConvertOutcome {
    pub outputs: Vec<FormatOutcome>,
    pub cancelled: bool,
}

#[derive(Debug, Clone)]
pub struct FormatOutcome {
    pub format: Format,
    pub output_path: PathBuf,
    pub result: Result<BuildResult, String>,
    pub duration_ms: u64,
}

/// Which stream a log line came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamKind {
    Stdout,
    Stderr,
}
