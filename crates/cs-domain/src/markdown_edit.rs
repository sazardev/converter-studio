//! Pure Markdown editing operations behind the writer toolbar.
//!
//! Every action takes the current text plus the selected UTF-8 byte range and
//! returns the new text plus the range that should stay selected. Keeping this
//! logic UI-agnostic makes toolbar behavior deterministic and easy to test.

use std::ops::Range;

/// Formatting action triggered from the editor toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatAction {
    Heading1,
    Heading2,
    Heading3,
    Bold,
    Italic,
    InlineCode,
    Quote,
    BulletList,
    NumberedList,
    Link,
    Divider,
    CodeBlock,
}

/// Result of applying a formatting action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditResult {
    pub text: String,
    pub selection: Range<usize>,
}

/// Apply `action` to `text` for the current `selection`.
pub fn apply_format(text: &str, selection: Range<usize>, action: FormatAction) -> EditResult {
    let range = clamp_range(text, selection);
    match action {
        FormatAction::Bold => wrap_inline(text, range, "**"),
        FormatAction::Italic => wrap_italic(text, range),
        FormatAction::InlineCode => wrap_inline(text, range, "`"),
        FormatAction::Link => wrap_link(text, range),
        FormatAction::Heading1 => toggle_line_prefix(text, range, LinePrefix::Heading(1)),
        FormatAction::Heading2 => toggle_line_prefix(text, range, LinePrefix::Heading(2)),
        FormatAction::Heading3 => toggle_line_prefix(text, range, LinePrefix::Heading(3)),
        FormatAction::Quote => toggle_line_prefix(text, range, LinePrefix::Quote),
        FormatAction::BulletList => toggle_line_prefix(text, range, LinePrefix::Bullet),
        FormatAction::NumberedList => toggle_line_prefix(text, range, LinePrefix::Numbered),
        FormatAction::Divider => insert_divider(text, range),
        FormatAction::CodeBlock => toggle_code_block(text, range),
    }
}

fn clamp_range(text: &str, range: Range<usize>) -> Range<usize> {
    let len = text.len();
    let mut start = range.start.min(len);
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = range.end.max(start).min(len);
    while end < len && !text.is_char_boundary(end) {
        end += 1;
    }
    start..end
}

fn wrap_inline(text: &str, range: Range<usize>, marker: &str) -> EditResult {
    let start = range.start;
    let end = range.end;
    if start == end {
        let mut out = String::with_capacity(text.len() + marker.len() * 2);
        out.push_str(&text[..start]);
        out.push_str(marker);
        out.push_str(marker);
        out.push_str(&text[start..]);
        let cursor = start + marker.len();
        return EditResult {
            text: out,
            selection: cursor..cursor,
        };
    }
    let before = &text[..start];
    let after = &text[end..];
    let selected = &text[start..end];
    if before.ends_with(marker) && after.starts_with(marker) {
        let mut out = String::with_capacity(text.len() - marker.len() * 2);
        out.push_str(&before[..before.len() - marker.len()]);
        out.push_str(selected);
        out.push_str(&after[marker.len()..]);
        let new_start = start - marker.len();
        return EditResult {
            text: out,
            selection: new_start..new_start + selected.len(),
        };
    }
    let mut out = String::with_capacity(text.len() + marker.len() * 2);
    out.push_str(before);
    out.push_str(marker);
    out.push_str(selected);
    out.push_str(marker);
    out.push_str(after);
    let new_start = start + marker.len();
    EditResult {
        text: out,
        selection: new_start..new_start + selected.len(),
    }
}

fn wrap_italic(text: &str, range: Range<usize>) -> EditResult {
    let start = range.start;
    let end = range.end;
    if start == end {
        let mut out = String::with_capacity(text.len() + 2);
        out.push_str(&text[..start]);
        out.push('*');
        out.push('*');
        out.push_str(&text[start..]);
        let cursor = start + 1;
        return EditResult {
            text: out,
            selection: cursor..cursor,
        };
    }
    let before = &text[..start];
    let after = &text[end..];
    let selected = &text[start..end];
    // An odd run of `*` means the selection is wrapped in italic (either `*`
    // alone or the outer star of `***`); an even run is bold only.
    let before_stars = before.chars().rev().take_while(|ch| *ch == '*').count();
    let after_stars = after.chars().take_while(|ch| *ch == '*').count();
    let wrapped = before_stars % 2 == 1 && after_stars % 2 == 1 && before_stars == after_stars;
    if wrapped {
        let mut out = String::with_capacity(text.len() - 2);
        out.push_str(&before[..before.len() - 1]);
        out.push_str(selected);
        out.push_str(&after[1..]);
        let new_start = start - 1;
        return EditResult {
            text: out,
            selection: new_start..new_start + selected.len(),
        };
    }
    let mut out = String::with_capacity(text.len() + 2);
    out.push_str(before);
    out.push('*');
    out.push_str(selected);
    out.push('*');
    out.push_str(after);
    let new_start = start + 1;
    EditResult {
        text: out,
        selection: new_start..new_start + selected.len(),
    }
}

fn wrap_link(text: &str, range: Range<usize>) -> EditResult {
    let start = range.start;
    let end = range.end;
    let mut out = String::with_capacity(text.len() + 4);
    out.push_str(&text[..start]);
    out.push('[');
    out.push_str(&text[start..end]);
    out.push_str("]()");
    out.push_str(&text[end..]);
    let url_start = start + 1 + (end - start) + 2;
    let selection = if start == end {
        let label = start + 1;
        label..label
    } else {
        url_start..url_start
    };
    EditResult {
        text: out,
        selection,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LinePrefix {
    Heading(u8),
    Quote,
    Bullet,
    Numbered,
}

fn toggle_line_prefix(text: &str, range: Range<usize>, prefix: LinePrefix) -> EditResult {
    let (block_start, block_end, collapse_cursor) = if range.start == range.end {
        let (start, end) = line_bounds(text, range.start);
        (start, end, Some(range.start))
    } else {
        let last = range.end.saturating_sub(1);
        let (start, _) = line_bounds(text, range.start);
        let (_, end) = line_bounds(text, last);
        (start, end, None)
    };
    let block = &text[block_start..block_end];
    let lines: Vec<&str> = block.split('\n').collect();
    let non_empty: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let all_have = !non_empty.is_empty()
        && non_empty
            .iter()
            .all(|line| line_matches_prefix(line, prefix));
    let single_line = lines.len() == 1;
    let mut out_lines = Vec::with_capacity(lines.len());
    let mut counter = 1_u32;
    let mut first_delta: isize = 0;
    let mut first_prefix_len = 0_usize;
    for (idx, line) in lines.iter().enumerate() {
        let stripped = strip_block_prefix(line);
        let is_empty = line.trim().is_empty();
        let new_line = if all_have {
            strip_specific_prefix(line, prefix).to_owned()
        } else if is_empty && !(single_line && non_empty.is_empty()) {
            (*line).to_owned()
        } else {
            match prefix {
                LinePrefix::Heading(level) => {
                    let marker = format!("{} ", "#".repeat(usize::from(level)));
                    format!("{marker}{stripped}")
                },
                LinePrefix::Quote => format!("> {stripped}"),
                LinePrefix::Bullet => format!("- {stripped}"),
                LinePrefix::Numbered => {
                    let marker = format!("{counter}. ");
                    counter += 1;
                    format!("{marker}{stripped}")
                },
            }
        };
        if idx == 0 {
            first_delta = new_line.len() as isize - line.len() as isize;
            first_prefix_len = new_line.len().saturating_sub(stripped.len());
        }
        out_lines.push(new_line);
    }
    let new_block = out_lines.join("\n");
    let mut out = String::with_capacity(text.len() + new_block.len());
    out.push_str(&text[..block_start]);
    out.push_str(&new_block);
    out.push_str(&text[block_end..]);
    let selection = if let Some(cursor) = collapse_cursor {
        let relative = cursor - block_start;
        let adjusted = if relative == 0 {
            first_prefix_len.min(out_lines.first().map_or(0, String::len))
        } else {
            (relative as isize + first_delta).max(0) as usize
        };
        let pos = block_start + adjusted;
        pos..pos
    } else {
        block_start..block_start + new_block.len()
    };
    EditResult {
        text: out,
        selection,
    }
}

fn line_bounds(text: &str, offset: usize) -> (usize, usize) {
    let offset = offset.min(text.len());
    let start = text[..offset].rfind('\n').map_or(0, |idx| idx + 1);
    let end = text[offset..]
        .find('\n')
        .map_or(text.len(), |idx| offset + idx);
    (start, end)
}

fn strip_block_prefix(line: &str) -> &str {
    let trimmed = line.trim_start();
    if let Some(rest) = strip_heading(trimmed) {
        return rest;
    }
    if let Some(rest) = trimmed.strip_prefix("> ") {
        return rest;
    }
    if let Some(rest) = strip_list_marker(trimmed) {
        return rest;
    }
    line
}

fn strip_heading(line: &str) -> Option<&str> {
    let hashes = line.chars().take_while(|ch| *ch == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &line[hashes..];
    let rest = rest.strip_prefix(' ')?;
    Some(rest)
}

fn strip_list_marker(line: &str) -> Option<&str> {
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = line.strip_prefix(marker) {
            return Some(rest);
        }
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = &line[digits..];
    let rest = rest.strip_prefix(". ")?.trim_start();
    Some(rest)
}

fn line_matches_prefix(line: &str, prefix: LinePrefix) -> bool {
    let trimmed = line.trim_start();
    match prefix {
        LinePrefix::Heading(level) => {
            let marker = format!("{} ", "#".repeat(usize::from(level)));
            trimmed.starts_with(&marker)
        },
        LinePrefix::Quote => trimmed.starts_with("> "),
        LinePrefix::Bullet => ["- ", "* ", "+ "]
            .iter()
            .any(|marker| trimmed.starts_with(marker)),
        LinePrefix::Numbered => {
            let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
            digits > 0 && trimmed[digits..].starts_with(". ")
        },
    }
}

fn strip_specific_prefix(line: &str, prefix: LinePrefix) -> &str {
    let trimmed = line.trim_start();
    match prefix {
        LinePrefix::Heading(level) => {
            let marker = format!("{} ", "#".repeat(usize::from(level)));
            trimmed.strip_prefix(&marker).unwrap_or(trimmed)
        },
        LinePrefix::Quote => trimmed.strip_prefix("> ").unwrap_or(trimmed),
        LinePrefix::Bullet => ["- ", "* ", "+ "]
            .iter()
            .find_map(|marker| trimmed.strip_prefix(marker))
            .unwrap_or(trimmed),
        LinePrefix::Numbered => {
            let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
            if digits > 0 {
                trimmed[digits..]
                    .strip_prefix(". ")
                    .map_or(trimmed, str::trim_start)
            } else {
                trimmed
            }
        },
    }
}

fn insert_divider(text: &str, range: Range<usize>) -> EditResult {
    let (line_start, line_end) = line_bounds(text, range.start);
    let line = &text[line_start..line_end];
    if line.trim().is_empty() && range.start == range.end {
        let mut out = String::with_capacity(text.len() + 4);
        out.push_str(&text[..line_start]);
        out.push_str("---");
        out.push_str(&text[line_end..]);
        let cursor = line_start + 3;
        return EditResult {
            text: out,
            selection: cursor..cursor,
        };
    }
    let insert_at = line_end;
    let prefix = if insert_at > 0 && !text[..insert_at].ends_with('\n') {
        "\n\n"
    } else {
        "\n"
    };
    let insertion = format!("{prefix}---\n\n");
    let mut out = String::with_capacity(text.len() + insertion.len());
    out.push_str(&text[..insert_at]);
    out.push_str(&insertion);
    out.push_str(&text[insert_at..]);
    let cursor = insert_at + insertion.len();
    EditResult {
        text: out,
        selection: cursor..cursor,
    }
}

fn toggle_code_block(text: &str, range: Range<usize>) -> EditResult {
    let (start, end) = if range.start == range.end {
        line_bounds(text, range.start)
    } else {
        let (start, _) = line_bounds(text, range.start);
        let (_, end) = line_bounds(text, range.end.saturating_sub(1));
        (start, end)
    };
    let block = &text[start..end];
    let lines: Vec<&str> = block.split('\n').collect();
    let fenced = lines.len() >= 2
        && lines
            .first()
            .is_some_and(|line| line.trim_start().starts_with("```"))
        && lines.last().is_some_and(|line| line.trim() == "```");
    if fenced {
        let inner = lines[1..lines.len() - 1].join("\n");
        let mut out = String::with_capacity(text.len() - (block.len() - inner.len()));
        out.push_str(&text[..start]);
        out.push_str(&inner);
        out.push_str(&text[end..]);
        let selection = start..start + inner.len();
        return EditResult {
            text: out,
            selection,
        };
    }
    let mut out = String::with_capacity(text.len() + 8);
    out.push_str(&text[..start]);
    if block.is_empty() {
        out.push_str("```\n\n```");
        out.push_str(&text[end..]);
        let cursor = start + 4;
        return EditResult {
            text: out,
            selection: cursor..cursor,
        };
    }
    out.push_str("```\n");
    out.push_str(block);
    out.push_str("\n```");
    out.push_str(&text[end..]);
    let selection = if range.start == range.end {
        // Keep the caret on the wrapped line so typing continues normally.
        let cursor = start + 4 + (range.start - start);
        cursor..cursor
    } else {
        start..start + block.len() + 8
    };
    EditResult {
        text: out,
        selection,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    fn apply(text: &str, selection: Range<usize>, action: FormatAction) -> EditResult {
        apply_format(text, selection, action)
    }

    #[test]
    fn bold_wraps_toggles_and_inserts_markers() {
        let wrapped = apply("hello world", 0..5, FormatAction::Bold);
        assert_eq!(wrapped.text, "**hello** world");
        assert_eq!(wrapped.selection, 2..7);
        let unwrapped = apply(&wrapped.text, wrapped.selection, FormatAction::Bold);
        assert_eq!(unwrapped.text, "hello world");
        assert_eq!(unwrapped.selection, 0..5);
        let empty = apply("ab", 1..1, FormatAction::Bold);
        assert_eq!(empty.text, "a****b");
        assert_eq!(empty.selection, 3..3);
    }

    #[test]
    fn italic_does_not_steal_bold_markers() {
        let italic = apply("word", 0..4, FormatAction::Italic);
        assert_eq!(italic.text, "*word*");
        let off = apply(&italic.text, italic.selection, FormatAction::Italic);
        assert_eq!(off.text, "word");
        let bold = apply("word", 0..4, FormatAction::Bold);
        let inside = apply(&bold.text, bold.selection, FormatAction::Italic);
        assert_eq!(inside.text, "***word***");
        let back = apply(&inside.text, inside.selection, FormatAction::Italic);
        assert_eq!(back.text, "**word**");
    }

    #[test]
    fn inline_code_and_link_insert_at_caret() {
        let code = apply("let x = 1;", 0..3, FormatAction::InlineCode);
        assert_eq!(code.text, "`let` x = 1;");
        let empty = apply("", 0..0, FormatAction::InlineCode);
        assert_eq!(empty.text, "``");
        assert_eq!(empty.selection, 1..1);
        let link = apply("docs", 0..4, FormatAction::Link);
        assert_eq!(link.text, "[docs]()");
        assert_eq!(link.selection, 7..7);
        let empty_link = apply("see ", 4..4, FormatAction::Link);
        assert_eq!(empty_link.text, "see []()");
        assert_eq!(empty_link.selection, 5..5);
    }

    #[test]
    fn headings_toggle_and_convert_levels() {
        let h1 = apply("Intro", 2..2, FormatAction::Heading1);
        assert_eq!(h1.text, "# Intro");
        // Cursor at column 0 lands after the inserted marker.
        let typed = apply("", 0..0, FormatAction::Heading1);
        assert_eq!(typed.text, "# ");
        assert_eq!(typed.selection, 2..2);
        let h2 = apply(&h1.text, 3..3, FormatAction::Heading2);
        assert_eq!(h2.text, "## Intro");
        let plain = apply(&h2.text, 3..3, FormatAction::Heading2);
        assert_eq!(plain.text, "Intro");
    }

    #[test]
    fn multiline_lists_add_and_remove_prefixes() {
        let text = "one\ntwo\n\nthree";
        let bullets = apply(text, 0..text.len(), FormatAction::BulletList);
        assert_eq!(bullets.text, "- one\n- two\n\n- three");
        let unb = apply(
            &bullets.text,
            0..bullets.text.len(),
            FormatAction::BulletList,
        );
        assert_eq!(unb.text, "one\ntwo\n\nthree");
        let numbers = apply(text, 0..text.len(), FormatAction::NumberedList);
        assert_eq!(numbers.text, "1. one\n2. two\n\n3. three");
        let un = apply(
            &numbers.text,
            0..numbers.text.len(),
            FormatAction::NumberedList,
        );
        assert_eq!(un.text, "one\ntwo\n\nthree");
        let quote = apply("a\nb", 0..3, FormatAction::Quote);
        assert_eq!(quote.text, "> a\n> b");
    }

    #[test]
    fn divider_and_code_block() {
        let div = apply("", 0..0, FormatAction::Divider);
        assert_eq!(div.text, "---");
        assert_eq!(div.selection, 3..3);
        let after = apply("hello", 5..5, FormatAction::Divider);
        assert_eq!(after.text, "hello\n\n---\n\n");
        let fence = apply("x = 1\ny = 2", 0..11, FormatAction::CodeBlock);
        assert_eq!(fence.text, "```\nx = 1\ny = 2\n```");
        let unfence = apply(&fence.text, 0..fence.text.len(), FormatAction::CodeBlock);
        assert_eq!(unfence.text, "x = 1\ny = 2");
        let empty = apply("", 0..0, FormatAction::CodeBlock);
        assert_eq!(empty.text, "```\n\n```");
        assert_eq!(empty.selection, 4..4);
    }

    #[test]
    fn handles_unicode_byte_ranges() {
        let text = "ñandú práctico";
        let wrapped = apply(text, 0..text.len(), FormatAction::Bold);
        assert_eq!(wrapped.text, format!("**{text}**"));
        let italic = apply(&wrapped.text, wrapped.selection, FormatAction::Italic);
        assert_eq!(italic.text, format!("***{text}***"));
        let clamped = apply("aé", 1..2, FormatAction::Bold);
        assert_eq!(clamped.text, "a**é**");
    }
}
