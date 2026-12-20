//! Parsers for engine output that does not have a stable JSON mode yet
//! (`check`, `theme list`) plus ANSI/JSON helpers.

use std::collections::HashMap;

use crate::themes::{builtin_theme, builtin_themes};
use crate::types::{CheckFile, CheckReport, CheckStatus, CustomTheme, ThemeList, ThemeSummary};

/// Strip ANSI CSI/OSC escape sequences from CLI output.
pub fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            match chars.next() {
                Some('[') => {
                    for c in chars.by_ref() {
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                },
                Some(']') => {
                    while let Some(c) = chars.next() {
                        if c == '\u{7}' {
                            break;
                        }
                        if c == '\u{1b}' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                },
                Some(_) | None => {},
            }
        } else if ch != '\r' {
            out.push(ch);
        }
    }
    out
}

/// Parse `check --no-color` human output into a structured report.
///
/// Returns `None` when the output contains no recognizable check lines
/// (for example a hard parse failure before the summary).
pub fn parse_check(stdout: &str, stderr: &str) -> Option<CheckReport> {
    let clean = strip_ansi(stdout);
    let stderr_clean = strip_ansi(stderr);
    let mut files: Vec<CheckFile> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut passed = 0_usize;
    let mut warnings_total = 0_usize;
    let mut errors = 0_usize;

    for line in clean.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("✓ ") {
            let path = rest.trim();
            if path.is_empty() || path.starts_with("Found ") {
                continue;
            }
            let entry = entry_for(&mut files, &mut index, path);
            if entry.status != CheckStatus::Failed {
                entry.status = CheckStatus::Passed;
            }
        } else if let Some(rest) = trimmed.strip_prefix("✗ ") {
            let path = rest.trim();
            let entry = entry_for(&mut files, &mut index, path);
            entry.status = CheckStatus::Failed;
        } else if let Some(rest) = trimmed.strip_prefix("⚠ ") {
            let (path, message) = rest.split_once(" — ").unwrap_or((rest, ""));
            let path = path.trim();
            let entry = entry_for(&mut files, &mut index, path);
            if entry.status != CheckStatus::Failed {
                entry.status = CheckStatus::Warning;
            }
            entry.warnings.push(message.trim().to_owned());
        }
    }

    for line in clean.lines().chain(stderr_clean.lines()) {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Files:") {
            let _ = rest;
        } else if let Some(rest) = trimmed.strip_prefix("Passed:") {
            passed = rest.trim().parse().unwrap_or(passed);
        } else if let Some(rest) = trimmed.strip_prefix("Warnings:") {
            warnings_total = rest.trim().parse().unwrap_or(warnings_total);
        } else if let Some(rest) = trimmed.strip_prefix("Errors:") {
            errors = rest.trim().parse().unwrap_or(errors);
        }
    }

    if files.is_empty() && passed == 0 && warnings_total == 0 && errors == 0 {
        return None;
    }
    if passed == 0 && files.iter().any(|f| f.status == CheckStatus::Passed) {
        passed = files
            .iter()
            .filter(|f| f.status == CheckStatus::Passed)
            .count();
    }
    if errors == 0 && files.iter().any(|f| f.status == CheckStatus::Failed) {
        errors = files
            .iter()
            .filter(|f| f.status == CheckStatus::Failed)
            .count();
    }
    if warnings_total == 0 {
        warnings_total = files
            .iter()
            .filter(|f| f.status == CheckStatus::Warning)
            .count();
    }

    Some(CheckReport {
        files,
        passed,
        warnings: warnings_total,
        errors,
    })
}

fn entry_for<'a>(
    files: &'a mut Vec<CheckFile>,
    index: &mut HashMap<String, usize>,
    path: &str,
) -> &'a mut CheckFile {
    if let Some(&i) = index.get(path) {
        return &mut files[i];
    }
    let i = files.len();
    index.insert(path.to_owned(), i);
    files.push(CheckFile {
        path: path.to_owned(),
        status: CheckStatus::Passed,
        warnings: Vec::new(),
    });
    &mut files[i]
}

/// Parse `theme list` output and merge engine descriptions with catalog data.
pub fn parse_theme_list(stdout: &str) -> ThemeList {
    let clean = strip_ansi(stdout);
    let mut section = "";
    let mut builtin = Vec::new();
    let mut custom = Vec::new();

    for line in clean.lines() {
        let trimmed = line.trim();
        if trimmed == "Built-in themes" {
            section = "builtin";
            continue;
        }
        if trimmed == "Custom themes" {
            section = "custom";
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with("✗") {
            continue;
        }
        match section {
            "builtin" => {
                if let Some((name, description)) = split_columns(line) {
                    let mut summary =
                        builtin_theme(&name).unwrap_or_else(|| fallback_summary(&name));
                    summary.description = description;
                    builtin.push(summary);
                }
            },
            "custom" => {
                if trimmed.starts_with("none found") {
                    continue;
                }
                if let Some((name, rest)) = split_columns(line) {
                    let mut global = false;
                    let mut path = rest.clone();
                    if let Some(after) = rest.strip_prefix('(')
                        && let Some((scope, remaining)) = after.split_once(") ")
                    {
                        global = scope.trim() == "global";
                        path = remaining.trim().to_owned();
                    }
                    custom.push(CustomTheme { name, path, global });
                }
            },
            _ => {},
        }
    }

    if builtin.is_empty() {
        builtin = builtin_themes();
    }
    ThemeList { builtin, custom }
}

/// Split a `theme list` row where the name column is padded to 12 chars.
fn split_columns(line: &str) -> Option<(String, String)> {
    let content = line.strip_prefix("  ").unwrap_or(line);
    let content = content.trim_end();
    if content.trim().is_empty() {
        return None;
    }
    let name: String = content
        .chars()
        .take(12)
        .collect::<String>()
        .trim()
        .to_owned();
    if name.is_empty() {
        return None;
    }
    let rest: String = content
        .chars()
        .skip(12)
        .collect::<String>()
        .trim()
        .to_owned();
    Some((name, rest))
}

fn fallback_summary(name: &str) -> ThemeSummary {
    ThemeSummary {
        name: name.to_owned(),
        description: String::new(),
        category: "other".to_owned(),
        swatch: cs_engine_default_swatch(),
        sections: crate::types::ThemeSections {
            cover: true,
            toc: true,
            page_numbers: true,
            header: true,
        },
    }
}

fn cs_engine_default_swatch() -> crate::types::ThemeSwatch {
    crate::types::ThemeSwatch {
        background: "#fafafa".to_owned(),
        text: "#1a1a1a".to_owned(),
        primary: "#4a6cf7".to_owned(),
        accent: "#f7a84a".to_owned(),
        dark: false,
    }
}

/// Extract the engine's plain `version` output (`pretty-converter 0.12.1`).
pub fn parse_version(stdout: &str) -> String {
    let clean = strip_ansi(stdout);
    let trimmed = clean.trim();
    trimmed
        .rsplit(|c: char| c.is_whitespace())
        .next()
        .unwrap_or(trimmed)
        .trim_start_matches('v')
        .to_owned()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn strips_ansi_sequences() {
        let raw = "\u{1b}[K  ✓ Found 3 document(s)\n\u{1b}[1;32mok\u{1b}[0m\r\n";
        let clean = strip_ansi(raw);
        assert_eq!(clean, "  ✓ Found 3 document(s)\nok\n");
    }

    #[test]
    fn parses_check_with_errors_and_warnings() {
        let stdout = "  Source: ./book\n\n\u{1b}[K  ✓ Found 3 document(s)\n\n  ✓ book/a.mdx\n  ⚠ book/b.mdx — content warning one\n  ⚠ book/b.mdx — content warning two\n  ✗ book/c.mdx\n\n╭─╮\n│  Files: 3       │\n│  Passed: 1      │\n│  Warnings: 1    │\n│  Errors: 1      │\n╰─╯\n";
        let report = parse_check(stdout, "").expect("report");
        assert_eq!(report.files.len(), 3);
        assert_eq!(report.passed, 1);
        assert_eq!(report.warnings, 1);
        assert_eq!(report.errors, 1);
        assert_eq!(report.files[0].status, CheckStatus::Passed);
        assert_eq!(report.files[1].status, CheckStatus::Warning);
        assert_eq!(report.files[1].warnings.len(), 2);
        assert_eq!(report.files[2].status, CheckStatus::Failed);
    }

    #[test]
    fn check_with_no_output_is_none() {
        assert!(parse_check("Error: could not load config\n", "").is_none());
    }

    #[test]
    fn parses_theme_list_fixture() {
        let stdout = r#"

  Built-in themes

  default      Clean, professional look that fits any technical document.
  minimal      Stripped down: smaller type, no borders, maximum simplicity.
  resume       Clean, ATS-friendly sans-serif for CVs and one-pagers — no cover or TOC.

  Custom themes

  brand        (project) themes/brand.theme.yml
  global-one   (global) /home/u/.config/pretty-converter/themes/global-one.theme.yml
"#;
        let list = parse_theme_list(stdout);
        assert_eq!(list.builtin.len(), 3);
        assert_eq!(list.builtin[0].name, "default");
        assert_eq!(
            list.builtin[0].description,
            "Clean, professional look that fits any technical document."
        );
        assert_eq!(list.builtin[2].name, "resume");
        assert!(!list.builtin[2].sections.cover);
        assert_eq!(list.custom.len(), 2);
        assert_eq!(list.custom[0].name, "brand");
        assert!(!list.custom[0].global);
        assert_eq!(list.custom[0].path, "themes/brand.theme.yml");
        assert!(list.custom[1].global);
    }

    #[test]
    fn empty_theme_list_falls_back_to_catalog() {
        let list = parse_theme_list("");
        assert_eq!(list.builtin.len(), 17);
        assert!(list.custom.is_empty());
    }

    #[test]
    fn parses_engine_version() {
        assert_eq!(parse_version("pretty-converter 0.12.1\n"), "0.12.1");
        assert_eq!(parse_version("pretty-converter v0.12.1"), "0.12.1");
    }
}
