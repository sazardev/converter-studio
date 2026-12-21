//! Rich, Notion-style editable blocks backed by Markdown.
//!
//! The editor never asks writers to type or read Markdown syntax for block
//! structure: headings, lists, quotes, code, callouts and dividers are plain
//! editable blocks, and inline emphasis/code/links are stored as style runs.
//! This module is pure and UI-free so parsing, serialization, auto-formatting
//! and range adjustments are unit tested.

use std::ops::Range;

use crate::frontmatter::{split_source, word_count};
use crate::markdown_render::{Block as PreviewBlock, CalloutKind, Inline, parse_preview};

/// Block-level structure of an editable Notion-style block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockKind {
    /// Normal paragraph.
    Paragraph,
    /// Heading level 1–6.
    Heading(u8),
    /// Bulleted list item.
    Bullet,
    /// Numbered list item.
    Numbered,
    /// Block quote.
    Quote,
    /// Fenced code block with optional language label.
    Code {
        /// Language tag stored in the Markdown fence.
        lang: String,
    },
    /// Built-in MDX callout (`<Warning>`, `<DeepDive>`, `<Axiom>`).
    Callout {
        /// Semantic callout kind.
        kind: CalloutKind,
        /// Optional callout title.
        title: Option<String>,
    },
    /// Horizontal divider.
    Divider,
}

impl BlockKind {
    /// Whether this block is a list item.
    #[must_use]
    pub const fn is_list(&self) -> bool {
        matches!(self, Self::Bullet | Self::Numbered)
    }

    /// Whether this block is an editable text block (not a divider).
    #[must_use]
    pub const fn is_editable(&self) -> bool {
        !matches!(self, Self::Divider)
    }
}

/// Inline character styles applied to a text range.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InlineStyle {
    /// Strong emphasis.
    pub bold: bool,
    /// Emphasis.
    pub italic: bool,
    /// Inline code.
    pub code: bool,
    /// Optional link destination.
    pub link: Option<String>,
}

impl InlineStyle {
    /// Whether the style has no visual effect.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        !self.bold && !self.italic && !self.code && self.link.is_none()
    }
}

/// Styled byte range inside a block's plain text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleRun {
    /// Half-open UTF-8 byte range into [`Block::text`].
    pub range: Range<usize>,
    /// Inline style applied to the range.
    pub style: InlineStyle,
}

/// One editable block of a chapter body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// Block-level kind.
    pub kind: BlockKind,
    /// Plain text (without block or inline Markdown markers).
    pub text: String,
    /// Inline style runs over `text`, sorted and non-overlapping.
    pub runs: Vec<StyleRun>,
}

impl Block {
    /// Create a plain paragraph block.
    #[must_use]
    pub fn paragraph(text: impl Into<String>) -> Self {
        Self {
            kind: BlockKind::Paragraph,
            text: text.into(),
            runs: Vec::new(),
        }
    }

    /// Create a block with an explicit kind and optional inline Markdown.
    #[must_use]
    pub fn from_markdown(kind: BlockKind, markdown: &str) -> Self {
        let (text, runs) = parse_inline_markdown(markdown);
        Self { kind, text, runs }
    }

    /// Serialize this block to Markdown lines (without trailing blank line).
    #[must_use]
    pub fn to_markdown(&self, number: usize) -> String {
        let inline = render_inline(&self.text, &self.runs);
        match &self.kind {
            BlockKind::Paragraph => inline,
            BlockKind::Heading(level) => {
                let level = (*level).clamp(1, 6) as usize;
                format!("{} {inline}", "#".repeat(level))
            },
            BlockKind::Bullet => format!("- {inline}"),
            BlockKind::Numbered => format!("{number}. {inline}"),
            BlockKind::Quote => {
                if inline.is_empty() {
                    ">".to_owned()
                } else {
                    inline
                        .lines()
                        .map(|line| format!("> {line}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            },
            BlockKind::Code { lang } => format!("```{lang}\n{}\n```", self.text),
            BlockKind::Callout { kind, title } => {
                let (tag, closing) = callout_tags(*kind);
                let title_attr = title
                    .as_deref()
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(|t| format!(" title=\"{}\"", t.replace('"', "'")))
                    .unwrap_or_default();
                format!("<{tag}{title_attr}>\n{inline}\n</{closing}>")
            },
            BlockKind::Divider => "---".to_owned(),
        }
    }
}

const fn callout_tags(kind: CalloutKind) -> (&'static str, &'static str) {
    match kind {
        CalloutKind::Tip => ("DeepDive", "DeepDive"),
        CalloutKind::Note => ("Axiom", "Axiom"),
        CalloutKind::Warning => ("Warning", "Warning"),
    }
}

/// Parse chapter Markdown (with or without frontmatter) into editable blocks.
///
/// An empty source yields a single empty paragraph so the editor always has a
/// focused place to type.
#[must_use]
pub fn parse_blocks(source: &str) -> Vec<Block> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let body = if source.trim_start().starts_with("---") {
        match split_source(source) {
            Ok(split) => split.body,
            Err(_) => source,
        }
    } else {
        source
    };
    let preview = parse_preview(body);
    let mut blocks = Vec::new();
    for block in preview {
        match block {
            PreviewBlock::Heading { level, inlines } => {
                blocks.push(block_from_inlines(BlockKind::Heading(level), &inlines));
            },
            PreviewBlock::Paragraph(inlines) => {
                blocks.push(block_from_inlines(BlockKind::Paragraph, &inlines));
            },
            PreviewBlock::Bullets(items) => {
                for item in items {
                    blocks.push(block_from_inlines(BlockKind::Bullet, &item));
                }
            },
            PreviewBlock::Numbers(items) => {
                for item in items {
                    blocks.push(block_from_inlines(BlockKind::Numbered, &item));
                }
            },
            PreviewBlock::Quote(inlines) => {
                blocks.push(block_from_inlines(BlockKind::Quote, &inlines));
            },
            PreviewBlock::Code { lang, lines } => {
                blocks.push(Block {
                    kind: BlockKind::Code { lang },
                    text: lines.join("\n"),
                    runs: Vec::new(),
                });
            },
            PreviewBlock::Divider => {
                blocks.push(Block {
                    kind: BlockKind::Divider,
                    text: String::new(),
                    runs: Vec::new(),
                });
            },
            PreviewBlock::Callout {
                kind,
                title,
                inlines,
            } => {
                blocks.push(block_from_inlines(
                    BlockKind::Callout { kind, title },
                    &inlines,
                ));
            },
        }
    }
    if blocks.is_empty() {
        blocks.push(Block::paragraph(""));
    }
    blocks
}

/// Serialize blocks back into chapter body Markdown.
#[must_use]
pub fn render_blocks(blocks: &[Block]) -> String {
    let mut out = String::new();
    let mut prev_list: Option<ListKind> = None;
    let mut number = 0_usize;
    for block in blocks {
        if matches!(block.kind, BlockKind::Paragraph) && block.text.is_empty() {
            prev_list = None;
            continue;
        }
        let current_list = match block.kind {
            BlockKind::Bullet => Some(ListKind::Bullet),
            BlockKind::Numbered => Some(ListKind::Numbered),
            _ => None,
        };
        if matches!(block.kind, BlockKind::Numbered) {
            if prev_list == Some(ListKind::Numbered) {
                number += 1;
            } else {
                number = 1;
            }
        } else {
            number = 1;
        }
        let rendered = block.to_markdown(number);
        if out.is_empty() {
            out.push_str(&rendered);
        } else if matches!(current_list, Some(kind) if Some(kind) == prev_list) {
            out.push('\n');
            out.push_str(&rendered);
        } else {
            out.push_str("\n\n");
            out.push_str(&rendered);
        }
        prev_list = current_list;
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ListKind {
    Bullet,
    Numbered,
}

fn block_from_inlines(kind: BlockKind, inlines: &[Inline]) -> Block {
    let mut text = String::new();
    let mut runs = Vec::new();
    for inline in inlines {
        let start = text.len();
        match inline {
            Inline::Text(chunk) => text.push_str(chunk),
            Inline::Bold(chunk) => {
                text.push_str(chunk);
                runs.push(StyleRun {
                    range: start..text.len(),
                    style: InlineStyle {
                        bold: true,
                        ..InlineStyle::default()
                    },
                });
            },
            Inline::Italic(chunk) => {
                text.push_str(chunk);
                runs.push(StyleRun {
                    range: start..text.len(),
                    style: InlineStyle {
                        italic: true,
                        ..InlineStyle::default()
                    },
                });
            },
            Inline::Code(chunk) => {
                text.push_str(chunk);
                runs.push(StyleRun {
                    range: start..text.len(),
                    style: InlineStyle {
                        code: true,
                        ..InlineStyle::default()
                    },
                });
            },
            Inline::Link { text: label, href } => {
                text.push_str(label);
                runs.push(StyleRun {
                    range: start..text.len(),
                    style: InlineStyle {
                        link: Some(href.clone()),
                        ..InlineStyle::default()
                    },
                });
            },
        }
    }
    let len = text.len();
    Block {
        kind,
        text,
        runs: normalize_runs(runs, len),
    }
}

/// Parse inline Markdown into plain text and style runs.
#[must_use]
pub fn parse_inline_markdown(markdown: &str) -> (String, Vec<StyleRun>) {
    let inlines = crate::markdown_render::parse_inlines(markdown);
    let block = block_from_inlines(BlockKind::Paragraph, &inlines);
    (block.text, block.runs)
}

/// Render plain text and style runs back to inline Markdown.
#[must_use]
pub fn render_inline(text: &str, runs: &[StyleRun]) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let mut boundaries = vec![0, text.len()];
    for run in runs {
        let start = clamp_boundary(text, run.range.start.min(text.len()));
        let end = clamp_boundary(text, run.range.end.min(text.len()));
        if start < end {
            boundaries.push(start);
            boundaries.push(end);
        }
    }
    boundaries.sort_unstable();
    boundaries.dedup();
    for pair in boundaries.windows(2) {
        let start = pair[0];
        let end = pair[1];
        if start >= end {
            continue;
        }
        let style = style_at(runs, start);
        let piece = &text[start..end];
        if style.is_plain() {
            out.push_str(piece);
        } else {
            let mut wrapped = piece.to_owned();
            if style.code {
                wrapped = format!("`{wrapped}`");
            }
            if style.bold {
                wrapped = format!("**{wrapped}**");
            }
            if style.italic {
                wrapped = format!("*{wrapped}*");
            }
            if let Some(url) = &style.link {
                wrapped = format!("[{wrapped}]({url})");
            }
            out.push_str(&wrapped);
        }
    }
    out
}

fn style_at(runs: &[StyleRun], pos: usize) -> InlineStyle {
    runs.iter()
        .find(|run| run.range.start <= pos && pos < run.range.end)
        .map_or_else(InlineStyle::default, |run| run.style.clone())
}

/// Clamp an offset to the nearest preceding UTF-8 char boundary.
#[must_use]
pub fn clamp_boundary(text: &str, mut pos: usize) -> usize {
    pos = pos.min(text.len());
    while pos > 0 && !text.is_char_boundary(pos) {
        pos -= 1;
    }
    pos
}

/// Normalize, clamp and merge adjacent style runs.
#[must_use]
pub fn normalize_runs(mut runs: Vec<StyleRun>, len: usize) -> Vec<StyleRun> {
    runs.retain_mut(|run| {
        run.range.start = run.range.start.min(len);
        run.range.end = run.range.end.min(len);
        run.range.start < run.range.end && !run.style.is_plain()
    });
    runs.sort_by_key(|run| (run.range.start, run.range.end));
    let mut out: Vec<StyleRun> = Vec::with_capacity(runs.len());
    for run in runs {
        if let Some(last) = out.last_mut()
            && last.range.end == run.range.start
            && last.style == run.style
        {
            last.range.end = run.range.end;
            continue;
        }
        out.push(run);
    }
    out
}

/// Whether a byte offset lies inside any run with `flag`.
fn covered(runs: &[StyleRun], pos: usize, pick: impl Fn(&InlineStyle) -> bool) -> bool {
    runs.iter()
        .any(|run| run.range.start <= pos && pos < run.range.end && pick(&run.style))
}

/// Inline formatting toggles available from shortcuts or commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineToggle {
    /// Strong emphasis.
    Bold,
    /// Emphasis.
    Italic,
    /// Inline code.
    Code,
}

/// Toggle an inline style over `range`, returning normalized runs.
#[must_use]
pub fn toggle_inline_style(
    text: &str,
    runs: &[StyleRun],
    range: Range<usize>,
    toggle: InlineToggle,
) -> Vec<StyleRun> {
    let start = clamp_boundary(text, range.start);
    let end = clamp_boundary(text, range.end);
    if start >= end {
        return runs.to_vec();
    }
    let pick = |style: &InlineStyle| match toggle {
        InlineToggle::Bold => style.bold,
        InlineToggle::Italic => style.italic,
        InlineToggle::Code => style.code,
    };
    let all_set = runs
        .iter()
        .filter(|run| run.range.end > start && run.range.start < end)
        .all(|run| pick(&run.style))
        && {
            // Ensure no unstyled gaps inside selection.
            let mut boundaries = vec![start, end];
            for run in runs {
                if run.range.end > start && run.range.start < end {
                    boundaries.push(run.range.start.max(start));
                    boundaries.push(run.range.end.min(end));
                }
            }
            boundaries.sort_unstable();
            boundaries.dedup();
            boundaries.windows(2).all(|pair| {
                pair[0] >= pair[1] || {
                    let inside = style_at(runs, pair[0]);
                    covered(runs, pair[0], pick) || pick(&inside)
                }
            })
        };
    let desired = !all_set;
    let mut points = vec![0, text.len(), start, end];
    for run in runs {
        points.push(run.range.start.min(text.len()));
        points.push(run.range.end.min(text.len()));
    }
    points.sort_unstable();
    points.dedup();
    let mut out = Vec::new();
    for pair in points.windows(2) {
        let seg_start = pair[0];
        let seg_end = pair[1];
        if seg_start >= seg_end {
            continue;
        }
        let mut style = style_at(runs, seg_start);
        if seg_start >= start && seg_end <= end {
            match toggle {
                InlineToggle::Bold => style.bold = desired,
                InlineToggle::Italic => style.italic = desired,
                InlineToggle::Code => style.code = desired,
            }
        }
        if !style.is_plain() {
            out.push(StyleRun {
                range: seg_start..seg_end,
                style,
            });
        }
    }
    normalize_runs(out, text.len())
}

/// Adjust style runs after a text edit.
///
/// `edit_start..old_end` is the replaced range in the old text; the new text
/// length is `new_len`.
#[must_use]
pub fn adjust_runs_after_edit(
    runs: &[StyleRun],
    old_len: usize,
    new_len: usize,
    edit_start: usize,
    old_end: usize,
) -> Vec<StyleRun> {
    let edit_start = edit_start.min(old_len);
    let old_end = old_end.min(old_len).max(edit_start);
    let inserted_len = new_len.saturating_sub(old_len.saturating_sub(old_end - edit_start));
    let delta = new_len as isize - old_len as isize;
    let shift = |idx: usize| -> usize {
        if delta >= 0 {
            idx.saturating_add(delta as usize)
        } else {
            idx.saturating_sub((-delta) as usize)
        }
    };
    let mut out = Vec::with_capacity(runs.len());
    if edit_start == old_end {
        for run in runs {
            let range = if run.range.end <= edit_start {
                run.range.clone()
            } else if run.range.start >= edit_start {
                shift(run.range.start)..shift(run.range.end)
            } else {
                run.range.start..run.range.end.saturating_add(inserted_len)
            };
            out.push(StyleRun {
                range,
                style: run.style.clone(),
            });
        }
    } else {
        for run in runs {
            let map_start = |idx: usize| -> usize {
                if idx <= edit_start {
                    idx
                } else if idx >= old_end {
                    shift(idx)
                } else {
                    edit_start
                }
            };
            let map_end = |idx: usize| -> usize {
                if idx <= edit_start {
                    idx
                } else if idx >= old_end {
                    shift(idx)
                } else {
                    edit_start + inserted_len
                }
            };
            out.push(StyleRun {
                range: map_start(run.range.start)..map_end(run.range.end),
                style: run.style.clone(),
            });
        }
    }
    normalize_runs(out, new_len)
}

/// Slice style runs to `start..end`, returning ranges relative to the slice.
#[must_use]
pub fn slice_runs(runs: &[StyleRun], start: usize, end: usize) -> Vec<StyleRun> {
    let mut out = Vec::new();
    for run in runs {
        let seg_start = run.range.start.max(start);
        let seg_end = run.range.end.min(end);
        if seg_start < seg_end {
            out.push(StyleRun {
                range: seg_start - start..seg_end - start,
                style: run.style.clone(),
            });
        }
    }
    normalize_runs(out, end.saturating_sub(start))
}

/// Split a block's text and style runs at a byte offset, keeping the same kind.
#[must_use]
pub fn split_block_at(block: &Block, offset: usize) -> (Block, Block) {
    let offset = clamp_boundary(&block.text, offset);
    let left = Block {
        kind: block.kind.clone(),
        text: block.text[..offset].to_owned(),
        runs: slice_runs(&block.runs, 0, offset),
    };
    let right = Block {
        kind: block.kind.clone(),
        text: block.text[offset..].to_owned(),
        runs: slice_runs(&block.runs, offset, block.text.len()),
    };
    (left, right)
}

/// Auto-format a just-completed inline Markdown pattern at the cursor (end of
/// text), removing the markers and applying the style run.
///
/// Supports `**bold**`, `*italic*`, `` `code` `` and `[label](url)`.
#[must_use]
pub fn autoformat_inline(
    text: &str,
    runs: &[StyleRun],
    cursor: usize,
) -> Option<(String, Vec<StyleRun>, usize)> {
    if cursor != text.len() || text.is_empty() {
        return None;
    }
    // **bold**
    if let Some(without_close) = text.strip_suffix("**")
        && let Some(open) = without_close.rfind("**")
    {
        let inner = &without_close[open + 2..];
        if valid_inner(inner) && without_close.len() == open + 2 + inner.len() {
            return Some(convert_suffix(
                text,
                runs,
                open,
                2,
                inner,
                without_close.len(),
                InlineStyle {
                    bold: true,
                    ..InlineStyle::default()
                },
            ));
        }
    }
    // `code`
    if let Some(without_close) = text.strip_suffix('`')
        && let Some(open) = without_close.rfind('`')
    {
        let inner = &without_close[open + 1..];
        if !inner.is_empty() && !inner.contains('\n') && !inner.contains('`') {
            return Some(convert_suffix(
                text,
                runs,
                open,
                1,
                inner,
                without_close.len(),
                InlineStyle {
                    code: true,
                    ..InlineStyle::default()
                },
            ));
        }
    }
    // [label](url)
    if text.ends_with(')')
        && let Some(close_bracket) = text.rfind("](")
        && let Some(open) = text[..close_bracket].rfind('[')
    {
        let label = &text[open + 1..close_bracket];
        let url = &text[close_bracket + 2..text.len() - 1];
        if !label.is_empty()
            && !label.contains('\n')
            && !label.contains(']')
            && !url.trim().is_empty()
            && !url.contains(')')
        {
            let new_len = open + label.len();
            let new_text = format!("{}{}", &text[..open], label);
            let map = |idx: usize| -> usize {
                if idx <= open {
                    idx
                } else if idx >= close_bracket {
                    new_len
                } else {
                    idx - 1
                }
            };
            let mut out = Vec::new();
            for run in runs {
                let start = map(run.range.start);
                let end = map(run.range.end);
                if start < end {
                    out.push(StyleRun {
                        range: start..end,
                        style: run.style.clone(),
                    });
                }
            }
            out.push(StyleRun {
                range: open..new_len,
                style: InlineStyle {
                    link: Some(url.trim().to_owned()),
                    ..style_at(runs, open)
                },
            });
            return Some((new_text, normalize_runs(out, new_len), new_len));
        }
    }
    // *italic*
    if let Some(without_close) = text.strip_suffix('*')
        && !without_close.ends_with('*')
        && let Some(open) = without_close.rfind('*')
    {
        let inner = &without_close[open + 1..];
        let before_ok = text[..open]
            .chars()
            .next_back()
            .is_none_or(|ch| !ch.is_alphanumeric() && ch != '*');
        if before_ok && valid_inner(inner) && without_close.len() == open + 1 + inner.len() {
            return Some(convert_suffix(
                text,
                runs,
                open,
                1,
                inner,
                without_close.len(),
                InlineStyle {
                    italic: true,
                    ..InlineStyle::default()
                },
            ));
        }
    }
    None
}

fn valid_inner(inner: &str) -> bool {
    !inner.is_empty()
        && !inner.contains('\n')
        && !inner.starts_with(char::is_whitespace)
        && !inner.ends_with(char::is_whitespace)
}

fn convert_suffix(
    text: &str,
    runs: &[StyleRun],
    open: usize,
    marker_len: usize,
    inner: &str,
    suffix_start: usize,
    style: InlineStyle,
) -> (String, Vec<StyleRun>, usize) {
    let new_len = open + inner.len();
    let old_inner_start = open + marker_len;
    let mut new_text = String::with_capacity(open + inner.len());
    new_text.push_str(&text[..open]);
    new_text.push_str(inner);
    let map = |idx: usize| -> usize {
        if idx <= open {
            idx
        } else if idx <= old_inner_start {
            open
        } else if idx >= suffix_start {
            new_len
        } else {
            idx - marker_len
        }
    };
    let mut out = Vec::new();
    for run in runs {
        let start = map(run.range.start);
        let end = map(run.range.end);
        if start < end {
            out.push(StyleRun {
                range: start..end,
                style: run.style.clone(),
            });
        }
    }
    out.push(StyleRun {
        range: open..new_len,
        style,
    });
    (new_text, normalize_runs(out, new_len), new_len)
}

/// Detect a Markdown block shortcut at the start of a paragraph.
///
/// Works for character-by-character typing and for pasted/batched prefixes:
/// returns the new block kind, remaining text and adjusted cursor offset.
#[must_use]
pub fn block_shortcut(
    kind: &BlockKind,
    text: &str,
    cursor: usize,
) -> Option<(BlockKind, String, usize)> {
    if !matches!(kind, BlockKind::Paragraph) || cursor > text.len() {
        return None;
    }
    if text == "```" && cursor == 3 {
        return Some((
            BlockKind::Code {
                lang: String::new(),
            },
            String::new(),
            0,
        ));
    }
    if text == "---" && cursor == 3 {
        return Some((BlockKind::Divider, String::new(), 0));
    }
    let hashes = text.chars().take_while(|ch| *ch == '#').count();
    if (1..=6).contains(&hashes) && text.as_bytes().get(hashes) == Some(&b' ') {
        let prefix = hashes + 1;
        if cursor >= prefix {
            return Some((
                BlockKind::Heading(hashes as u8),
                text[prefix..].to_owned(),
                cursor - prefix,
            ));
        }
    }
    for (marker, kind) in [
        ("- ", BlockKind::Bullet),
        ("* ", BlockKind::Bullet),
        ("+ ", BlockKind::Bullet),
        ("> ", BlockKind::Quote),
    ] {
        if text.starts_with(marker) && cursor >= marker.len() {
            return Some((kind, text[marker.len()..].to_owned(), cursor - marker.len()));
        }
    }
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && cursor >= digits + 2 {
        let marker = &text[digits..digits + 2];
        if matches!(marker, ". " | ") ") {
            let prefix = digits + 2;
            return Some((
                BlockKind::Numbered,
                text[prefix..].to_owned(),
                cursor - prefix,
            ));
        }
    }
    None
}

/// Count words across editable block text.
#[must_use]
pub fn blocks_word_count(blocks: &[Block]) -> usize {
    let mut total = 0;
    for block in blocks {
        total += word_count(&block.text);
    }
    total
}

/// Concatenate block text as plain text (useful for word counts/search).
#[must_use]
pub fn blocks_plain_text(blocks: &[Block]) -> String {
    blocks
        .iter()
        .map(|block| block.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn parses_markdown_into_editable_blocks() {
        let source = "# Title\n\nIntro with **bold**, *italic*, `code` and [link](https://x.test).\n\n- one\n- two\n\n1. first\n2. second\n\n> quoted line\n\n```rust\nfn main() {}\n```\n\n<Warning title=\"Careful\">\nCheck IDs.\n</Warning>\n\n---\n";
        let blocks = parse_blocks(source);
        assert_eq!(blocks[0].kind, BlockKind::Heading(1));
        assert_eq!(blocks[0].text, "Title");
        assert_eq!(blocks[1].text, "Intro with bold, italic, code and link.");
        assert!(
            blocks[1]
                .runs
                .iter()
                .any(|r| r.style.bold && &blocks[1].text[r.range.clone()] == "bold")
        );
        assert!(
            blocks[1]
                .runs
                .iter()
                .any(|r| r.style.italic && &blocks[1].text[r.range.clone()] == "italic")
        );
        assert!(
            blocks[1]
                .runs
                .iter()
                .any(|r| r.style.code && &blocks[1].text[r.range.clone()] == "code")
        );
        assert!(
            blocks[1]
                .runs
                .iter()
                .any(|r| r.style.link.as_deref() == Some("https://x.test"))
        );
        assert_eq!(
            blocks
                .iter()
                .filter(|b| b.kind == BlockKind::Bullet)
                .count(),
            2
        );
        assert_eq!(
            blocks
                .iter()
                .filter(|b| b.kind == BlockKind::Numbered)
                .count(),
            2
        );
        assert!(
            blocks
                .iter()
                .any(|b| b.kind == BlockKind::Quote && b.text == "quoted line")
        );
        assert!(blocks.iter().any(
            |b| matches!(&b.kind, BlockKind::Code { lang } if lang == "rust")
                && b.text == "fn main() {}"
        ));
        assert!(blocks.iter().any(|b| matches!(&b.kind, BlockKind::Callout { kind: CalloutKind::Warning, title: Some(t) } if t == "Careful")));
        assert_eq!(blocks.last().unwrap().kind, BlockKind::Divider);
    }

    #[test]
    fn roundtrips_markdown_and_keeps_inline_styles() {
        let source = "# Title\n\nHello **bold** and *italic* and `code` and [docs](https://x.test).\n\n- one\n- two\n\n1. first\n2. second\n\n> quote\n\n```go\nfmt.Println()\n```\n\n<DeepDive title=\"Tip\">\nRead this.\n</DeepDive>\n";
        let blocks = parse_blocks(source);
        let rendered = render_blocks(&blocks);
        let reparsed = parse_blocks(&rendered);
        assert_eq!(blocks, reparsed);
        assert!(rendered.contains("**bold**"));
        assert!(rendered.contains("*italic*"));
        assert!(rendered.contains("`code`"));
        assert!(rendered.contains("[docs](https://x.test)"));
        assert!(rendered.contains("- one\n- two"));
        assert!(rendered.contains("1. first\n2. second"));
        assert!(rendered.contains("<DeepDive title=\"Tip\">"));
    }

    #[test]
    fn empty_source_yields_one_empty_paragraph() {
        let blocks = parse_blocks("");
        assert_eq!(blocks, vec![Block::paragraph("")]);
        assert_eq!(render_blocks(&blocks), "");
    }

    #[test]
    fn toggles_inline_style_ranges_cleanly() {
        let text = "hello world";
        let runs = toggle_inline_style(text, &[], 0..5, InlineToggle::Bold);
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].range, 0..5);
        assert!(runs[0].style.bold);
        let runs2 = toggle_inline_style(text, &runs, 2..8, InlineToggle::Bold);
        assert_eq!(render_inline(text, &runs2), "**hello wo**rld");
        let runs3 = toggle_inline_style(text, &runs2, 0..5, InlineToggle::Bold);
        assert_eq!(render_inline(text, &runs3), "hello** wo**rld");
    }

    #[test]
    fn adjusts_runs_after_insertions_and_replacements() {
        let text = "hello world";
        let runs = vec![StyleRun {
            range: 0..5,
            style: InlineStyle {
                bold: true,
                ..InlineStyle::default()
            },
        }];
        // Insert inside bold expands it.
        let expanded = adjust_runs_after_edit(&runs, text.len(), text.len() + 2, 2, 2);
        assert_eq!(expanded[0].range, 0..7);
        // Insert at the end boundary does not expand.
        let outside = adjust_runs_after_edit(&runs, text.len(), text.len() + 2, 5, 5);
        assert_eq!(outside[0].range, 0..5);
        // Replacing part shifts the rest.
        let replaced = adjust_runs_after_edit(&runs, text.len(), text.len() + 1, 3, 4);
        assert_eq!(replaced[0].range, 0..6);
    }

    #[test]
    fn slices_and_splits_blocks_with_styles() {
        let mut block = Block::from_markdown(BlockKind::Paragraph, "hello **bold** world");
        assert_eq!(block.text, "hello bold world");
        let _ = &mut block;
        let (left, right) = split_block_at(&block, 8);
        assert_eq!(left.text, "hello bo");
        assert_eq!(right.text, "ld world");
        assert!(left.runs.iter().any(|r| r.style.bold));
        assert!(right.runs.iter().any(|r| r.style.bold));
    }

    #[test]
    fn autoformats_completed_inline_markers() {
        let cases = [
            (
                "write **bold**",
                "write bold",
                "bold",
                InlineStyle {
                    bold: true,
                    ..InlineStyle::default()
                },
            ),
            (
                "write *ital*",
                "write ital",
                "ital",
                InlineStyle {
                    italic: true,
                    ..InlineStyle::default()
                },
            ),
            (
                "write `code`",
                "write code",
                "code",
                InlineStyle {
                    code: true,
                    ..InlineStyle::default()
                },
            ),
        ];
        for (input, expected_text, styled, style) in cases {
            let (text, runs, cursor) = autoformat_inline(input, &[], input.len()).unwrap();
            assert_eq!(text, expected_text);
            assert_eq!(cursor, expected_text.len());
            assert!(
                runs.iter()
                    .any(|r| r.style == style && &text[r.range.clone()] == styled)
            );
        }
        let (text, runs, _) = autoformat_inline("see [docs](https://x.test)", &[], 26).unwrap();
        assert_eq!(text, "see docs");
        assert!(
            runs.iter()
                .any(|r| r.style.link.as_deref() == Some("https://x.test"))
        );
        assert!(autoformat_inline("word**x**", &[], 9).is_some());
        assert!(autoformat_inline("plain text", &[], 10).is_none());
    }

    #[test]
    fn detects_block_shortcuts() {
        assert_eq!(
            block_shortcut(&BlockKind::Paragraph, "# ", 2).unwrap().0,
            BlockKind::Heading(1)
        );
        assert_eq!(
            block_shortcut(&BlockKind::Paragraph, "### ", 4).unwrap().0,
            BlockKind::Heading(3)
        );
        assert_eq!(
            block_shortcut(&BlockKind::Paragraph, "- ", 2).unwrap().0,
            BlockKind::Bullet
        );
        assert_eq!(
            block_shortcut(&BlockKind::Paragraph, "1. ", 3).unwrap().0,
            BlockKind::Numbered
        );
        assert_eq!(
            block_shortcut(&BlockKind::Paragraph, "> ", 2).unwrap().0,
            BlockKind::Quote
        );
        assert_eq!(
            block_shortcut(&BlockKind::Paragraph, "```", 3).unwrap().0,
            BlockKind::Code {
                lang: String::new()
            }
        );
        assert_eq!(
            block_shortcut(&BlockKind::Paragraph, "---", 3).unwrap().0,
            BlockKind::Divider
        );
        assert_eq!(
            block_shortcut(&BlockKind::Paragraph, "# Heading", 9).unwrap(),
            (BlockKind::Heading(1), "Heading".to_owned(), 7)
        );
        assert_eq!(
            block_shortcut(&BlockKind::Paragraph, "1. Item", 7).unwrap(),
            (BlockKind::Numbered, "Item".to_owned(), 4)
        );
        assert!(block_shortcut(&BlockKind::Heading(1), "# ", 2).is_none());
        assert!(block_shortcut(&BlockKind::Paragraph, "plain", 5).is_none());
    }

    #[test]
    fn counts_words_across_blocks() {
        let blocks = parse_blocks("# Title\n\nTwo words\n\n- one two\n");
        assert_eq!(blocks_word_count(&blocks), 5);
    }
}
