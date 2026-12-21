//! Lightweight Markdown → preview blocks parser.
//!
//! The in-app reader view renders a calm, Notion-like preview of the chapter
//! body. It deliberately supports the subset writers and students actually
//! use (headings, paragraphs, lists, quotes, code, links, emphasis, dividers)
//! plus the engine's built-in MDX callouts (`<Warning>`, `<DeepDive>`,
//! `<Axiom>`). The parser is pure and covered by unit tests.

use crate::frontmatter::split_source;

/// Inline span inside a paragraph, heading, quote, or callout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { text: String, href: String },
}

/// Semantic kind of an MDX callout component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalloutKind {
    Tip,
    Note,
    Warning,
}

/// Block-level preview element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    Bullets(Vec<Vec<Inline>>),
    Numbers(Vec<Vec<Inline>>),
    Quote(Vec<Inline>),
    Code {
        lang: String,
        lines: Vec<String>,
    },
    Divider,
    Callout {
        kind: CalloutKind,
        title: Option<String>,
        inlines: Vec<Inline>,
    },
}

/// Parse chapter source (with or without frontmatter) into preview blocks.
pub fn parse_preview(source: &str) -> Vec<Block> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let body = if source.trim_start().starts_with("---") {
        match split_source(source) {
            Ok(split) => split.body,
            Err(_) => source,
        }
    } else {
        source
    };

    let mut blocks = Vec::new();
    let lines: Vec<&str> = body.lines().collect();
    let mut idx = 0_usize;
    let mut paragraph: Vec<String> = Vec::new();

    let flush_paragraph = |blocks: &mut Vec<Block>, paragraph: &mut Vec<String>| {
        if !paragraph.is_empty() {
            let joined = paragraph.join(" ");
            paragraph.clear();
            let inlines = parse_inlines(joined.trim());
            if !inlines.is_empty() {
                blocks.push(Block::Paragraph(inlines));
            }
        }
    };

    while idx < lines.len() {
        let line = lines[idx];
        let trimmed = line.trim();

        if trimmed.is_empty() {
            flush_paragraph(&mut blocks, &mut paragraph);
            idx += 1;
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("```") {
            flush_paragraph(&mut blocks, &mut paragraph);
            let lang = rest.trim().to_owned();
            idx += 1;
            let mut code_lines = Vec::new();
            while idx < lines.len() {
                if lines[idx].trim() == "```" {
                    idx += 1;
                    break;
                }
                code_lines.push(lines[idx].to_owned());
                idx += 1;
            }
            blocks.push(Block::Code {
                lang,
                lines: code_lines,
            });
            continue;
        }

        if let Some((kind, title, inner, consumed)) = parse_callout(&lines, idx) {
            flush_paragraph(&mut blocks, &mut paragraph);
            let inlines = parse_inlines(inner.trim());
            blocks.push(Block::Callout {
                kind,
                title,
                inlines,
            });
            idx += consumed.max(1);
            continue;
        }

        if let Some((level, content)) = parse_heading(trimmed) {
            flush_paragraph(&mut blocks, &mut paragraph);
            blocks.push(Block::Heading {
                level,
                inlines: parse_inlines(content),
            });
            idx += 1;
            continue;
        }

        if is_divider(trimmed) {
            flush_paragraph(&mut blocks, &mut paragraph);
            blocks.push(Block::Divider);
            idx += 1;
            continue;
        }

        if trimmed.starts_with("> ") || trimmed == ">" {
            flush_paragraph(&mut blocks, &mut paragraph);
            let mut quote_text = Vec::new();
            while idx < lines.len() {
                let current = lines[idx].trim();
                if let Some(rest) = current.strip_prefix("> ") {
                    quote_text.push(rest.trim().to_owned());
                } else if current == ">" {
                    quote_text.push(String::new());
                } else {
                    break;
                }
                idx += 1;
            }
            let inlines = parse_inlines(&quote_text.join(" "));
            if !inlines.is_empty() {
                blocks.push(Block::Quote(inlines));
            }
            continue;
        }

        if bullet_text(trimmed).is_some() {
            flush_paragraph(&mut blocks, &mut paragraph);
            let mut items = Vec::new();
            while idx < lines.len() {
                let current = lines[idx].trim();
                if let Some(text) = bullet_text(current) {
                    items.push(parse_inlines(text));
                    idx += 1;
                } else {
                    break;
                }
            }
            if !items.is_empty() {
                blocks.push(Block::Bullets(items));
            }
            continue;
        }

        if numbered_text(trimmed).is_some() {
            flush_paragraph(&mut blocks, &mut paragraph);
            let mut items = Vec::new();
            while idx < lines.len() {
                let current = lines[idx].trim();
                if let Some(text) = numbered_text(current) {
                    items.push(parse_inlines(text));
                    idx += 1;
                } else {
                    break;
                }
            }
            if !items.is_empty() {
                blocks.push(Block::Numbers(items));
            }
            continue;
        }

        paragraph.push(trimmed.to_owned());
        idx += 1;
    }
    flush_paragraph(&mut blocks, &mut paragraph);
    blocks
}

fn parse_heading(trimmed: &str) -> Option<(u8, &str)> {
    let hashes = trimmed.chars().take_while(|ch| *ch == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = trimmed[hashes..].strip_prefix(' ')?;
    let rest = rest.trim().trim_end_matches('#').trim_end();
    Some((u8::try_from(hashes).ok()?, rest))
}

fn is_divider(trimmed: &str) -> bool {
    let compact: String = trimmed.chars().filter(|ch| !ch.is_whitespace()).collect();
    (compact.len() >= 3)
        && (compact.chars().all(|ch| ch == '-')
            || compact.chars().all(|ch| ch == '*')
            || compact.chars().all(|ch| ch == '_'))
}

fn bullet_text(trimmed: &str) -> Option<&str> {
    if matches!(trimmed, "-" | "*" | "+") {
        return Some("");
    }
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return Some(rest.trim());
        }
    }
    None
}

fn numbered_text(trimmed: &str) -> Option<&str> {
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = &trimmed[digits..];
    if matches!(rest, "." | ")") {
        return Some("");
    }
    let rest = rest
        .strip_prefix(". ")
        .or_else(|| rest.strip_prefix(") "))?;
    Some(rest.trim())
}

/// Detect a built-in MDX callout starting at `lines[idx]`.
///
/// Returns `(kind, optional title, inner text, consumed lines)`.
fn parse_callout(
    lines: &[&str],
    idx: usize,
) -> Option<(CalloutKind, Option<String>, String, usize)> {
    let line = lines[idx].trim();
    let rest = line.strip_prefix('<')?;
    let tag_end = rest
        .find(|ch: char| ch.is_whitespace() || ch == '>' || ch == '/')
        .unwrap_or(rest.len());
    let tag = &rest[..tag_end];
    let (kind, static_tag) = match tag {
        "Warning" => (CalloutKind::Warning, "Warning"),
        "DeepDive" => (CalloutKind::Tip, "DeepDive"),
        "Axiom" => (CalloutKind::Note, "Axiom"),
        _ => return None,
    };
    let attrs_and_more = &rest[tag_end..];
    let pos = attrs_and_more.find('>')?;
    let (attrs, after_open) = (&attrs_and_more[..pos], &attrs_and_more[pos + 1..]);
    let title = extract_title(attrs);
    let closing = format!("</{static_tag}>");
    let mut inner = String::new();
    let push_part = |inner: &mut String, part: &str| {
        let part = part.trim();
        if !part.is_empty() {
            if !inner.is_empty() {
                inner.push(' ');
            }
            inner.push_str(part);
        }
    };
    let after_open = after_open.trim();
    if let Some(close_pos) = after_open.find(&closing) {
        push_part(&mut inner, &after_open[..close_pos]);
        return Some((kind, title, inner, 1));
    }
    push_part(&mut inner, after_open);
    let mut cursor = idx + 1;
    while cursor < lines.len() {
        let current = lines[cursor];
        if let Some(close_pos) = current.find(&closing) {
            push_part(&mut inner, &current[..close_pos]);
            return Some((kind, title, inner, cursor - idx + 1));
        }
        push_part(&mut inner, current);
        cursor += 1;
    }
    Some((kind, title, inner, lines.len() - idx))
}

fn extract_title(attrs: &str) -> Option<String> {
    let trimmed = attrs.trim();
    let start = trimmed.find("title")?;
    let rest = trimmed[start + "title".len()..].trim_start();
    let rest = rest.strip_prefix('=')?.trim_start();
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &rest[1..];
    let end = rest.find(quote)?;
    let value = rest[..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_owned())
    }
}

/// Parse inline Markdown into styled spans.
pub fn parse_inlines(text: &str) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::new();
    let mut plain = String::new();
    let mut idx = 0_usize;

    let push_plain = |plain: &mut String, out: &mut Vec<Inline>| {
        if !plain.is_empty() {
            let chunk = std::mem::take(plain);
            if let Some(Inline::Text(existing)) = out.last_mut() {
                existing.push_str(&chunk);
            } else {
                out.push(Inline::Text(chunk));
            }
        }
    };

    while idx < text.len() {
        let rest = &text[idx..];

        if let Some(after) = rest.strip_prefix('`')
            && let Some(close) = after.find('`')
        {
            let inner = &after[..close];
            if !inner.is_empty() {
                push_plain(&mut plain, &mut out);
                out.push(Inline::Code(inner.to_owned()));
                idx += 1 + close + 1;
                continue;
            }
        }

        if rest.starts_with('[')
            && let Some(close_bracket) = rest.find("](")
            && let Some(close_paren) = rest[close_bracket + 2..].find(')')
        {
            let label = &rest[1..close_bracket];
            let href = rest[close_bracket + 2..close_bracket + 2 + close_paren].trim();
            if !label.is_empty() {
                push_plain(&mut plain, &mut out);
                out.push(Inline::Link {
                    text: label.to_owned(),
                    href: href.to_owned(),
                });
                idx += close_bracket + 2 + close_paren + 1;
                continue;
            }
        }

        if (rest.starts_with("**") || rest.starts_with("__"))
            && let Some(close) = rest[2..].find(&rest[..2])
        {
            let inner = &rest[2..2 + close];
            if !inner.is_empty() {
                push_plain(&mut plain, &mut out);
                out.push(Inline::Bold(inner.to_owned()));
                idx += 2 + close + 2;
                continue;
            }
        }

        if let Some(marker) = rest.chars().next().filter(|ch| *ch == '*' || *ch == '_') {
            let after = &rest[marker.len_utf8()..];
            let opens = after.chars().next().is_some_and(|ch| !ch.is_whitespace());
            let word_boundary = marker == '*'
                || !text[..idx]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_alphanumeric);
            if opens
                && word_boundary
                && let Some(close) = after.find(marker)
            {
                let inner = &after[..close];
                let closes = inner.chars().last().is_some_and(|ch| !ch.is_whitespace());
                let after_close = &after[close + marker.len_utf8()..];
                let closes_word = marker == '*'
                    || !after_close
                        .chars()
                        .next()
                        .is_some_and(char::is_alphanumeric);
                if !inner.is_empty() && closes && closes_word {
                    push_plain(&mut plain, &mut out);
                    out.push(Inline::Italic(inner.to_owned()));
                    idx += marker.len_utf8() + close + marker.len_utf8();
                    continue;
                }
            }
        }

        let ch = rest.chars().next().unwrap_or_default();
        if ch == '\\'
            && let Some(escaped) = rest[1..].chars().next()
            && "*_`[]()#>-".contains(escaped)
        {
            plain.push(escaped);
            idx += 1 + escaped.len_utf8();
            continue;
        }
        plain.push(ch);
        idx += ch.len_utf8();
    }
    push_plain(&mut plain, &mut out);
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn parses_core_blocks() {
        let source = "---\nid: \"[1.0.0]\"\ntitle: Intro\n---\n\n# Hello\n\nSome **bold** text.\n\n- one\n- two\n\n1. first\n2. second\n\n> quoted line\n\n---\n\n```rust\nfn main() {}\n```\n";
        let blocks = parse_preview(source);
        assert_eq!(
            blocks[0],
            Block::Heading {
                level: 1,
                inlines: vec![Inline::Text("Hello".into())]
            }
        );
        assert!(
            matches!(&blocks[1], Block::Paragraph(inlines) if inlines.iter().any(|i| matches!(i, Inline::Bold(b) if b == "bold")))
        );
        assert_eq!(
            blocks[2],
            Block::Bullets(vec![
                vec![Inline::Text("one".into())],
                vec![Inline::Text("two".into())]
            ])
        );
        assert_eq!(
            blocks[3],
            Block::Numbers(vec![
                vec![Inline::Text("first".into())],
                vec![Inline::Text("second".into())]
            ])
        );
        assert_eq!(
            blocks[4],
            Block::Quote(vec![Inline::Text("quoted line".into())])
        );
        assert_eq!(blocks[5], Block::Divider);
        assert_eq!(
            blocks[6],
            Block::Code {
                lang: "rust".into(),
                lines: vec!["fn main() {}".into()]
            }
        );
    }

    #[test]
    fn parses_inline_styles_and_links() {
        let inlines =
            parse_inlines("Hi **there** *friend* and `code` see [docs](https://example.com)");
        assert!(inlines.contains(&Inline::Text("Hi ".into())));
        assert!(inlines.contains(&Inline::Bold("there".into())));
        assert!(inlines.contains(&Inline::Italic("friend".into())));
        assert!(inlines.contains(&Inline::Code("code".into())));
        assert!(inlines.contains(&Inline::Link {
            text: "docs".into(),
            href: "https://example.com".into()
        }));
        let literal = parse_inlines("2 * 3 * 4 and __not bold");
        assert!(
            literal
                .iter()
                .any(|i| matches!(i, Inline::Text(t) if t.contains("2 * 3 * 4")))
        );
    }

    #[test]
    fn parses_builtin_mdx_callouts() {
        let source = "<Warning title=\"Careful\">\nCheck **IDs** first.\n</Warning>\n\n<DeepDive title=\"Pro Tip\">\nKeep going.\n</DeepDive>\n\n<Axiom>\nSimple wins.\n</Axiom>\n";
        let blocks = parse_preview(source);
        assert_eq!(blocks.len(), 3);
        assert_eq!(
            blocks[0],
            Block::Callout {
                kind: CalloutKind::Warning,
                title: Some("Careful".into()),
                inlines: parse_inlines("Check **IDs** first.")
            }
        );
        assert_eq!(
            blocks[1],
            Block::Callout {
                kind: CalloutKind::Tip,
                title: Some("Pro Tip".into()),
                inlines: vec![Inline::Text("Keep going.".into())]
            }
        );
        assert_eq!(
            blocks[2],
            Block::Callout {
                kind: CalloutKind::Note,
                title: None,
                inlines: vec![Inline::Text("Simple wins.".into())]
            }
        );
    }

    #[test]
    fn empty_and_frontmatter_only_sources_produce_no_blocks() {
        assert!(parse_preview("").is_empty());
        assert!(parse_preview("---\nid: \"[1.0.0]\"\n---\n").is_empty());
        assert!(parse_preview("   \n\n  ").is_empty());
    }

    #[test]
    fn parses_empty_list_placeholders_from_templates() {
        let source = "## Arguments\n\n1. \n2. \n3. \n\n## Notes\n\n- \n- \n";
        let blocks = parse_preview(source);
        assert!(
            blocks
                .iter()
                .any(|block| matches!(block, Block::Numbers(items) if items.len() == 3))
        );
        assert!(
            blocks
                .iter()
                .any(|block| matches!(block, Block::Bullets(items) if items.len() == 2))
        );
    }
}
