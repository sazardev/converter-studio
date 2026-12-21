//! Notion-style live block editor: every block is edited in place with rich
//! typography, inline Markdown auto-formats as you type, and `/` opens the
//! block command menu. No split/preview modes or raw code view.

use cs_domain::blocks::{
    self, Block, BlockKind, InlineToggle, StyleRun, adjust_runs_after_edit, autoformat_inline,
    block_shortcut, clamp_boundary, split_block_at, toggle_inline_style,
};
use cs_domain::frontmatter::word_count;
use cs_domain::markdown_render::CalloutKind;
use cs_i18n::{Key, Locale, t};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{InputEvent, TextDecoration, Textarea, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, EventEmitter, FontStyle, FontWeight, HighlightStyle, Role,
    SharedString, Subscription, UnderlineStyle, Window, div, px, relative,
};

use crate::theme::{Palette, tint};
use crate::util::{mono_family, ui_font_family};

/// Events emitted by the block editor to its parent page.
#[derive(Debug, Clone)]
pub(super) enum BlockEditorEvent {
    /// Content or formatting changed; `words` is the new plain-text count.
    Changed {
        /// Word count across all blocks.
        words: usize,
    },
}

#[derive(Debug, Clone)]
struct SlashState {
    block_id: u64,
    query: String,
}

struct BlockNode {
    id: u64,
    model: Block,
    input: Entity<TextareaState>,
    _sub: Subscription,
}

/// Live block editor entity embedded in the chapter page.
pub(super) struct BlockEditor {
    palette: Palette,
    locale: Locale,
    font_size: f32,
    blocks: Vec<BlockNode>,
    active: Option<u64>,
    slash: Option<SlashState>,
    hidden_heading: Option<u64>,
    next_id: u64,
}

impl EventEmitter<BlockEditorEvent> for BlockEditor {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlashCommand {
    Paragraph,
    Heading1,
    Heading2,
    Heading3,
    Bullet,
    Numbered,
    Quote,
    Code,
    Callout,
    Divider,
}

impl SlashCommand {
    const ALL: [Self; 10] = [
        Self::Paragraph,
        Self::Heading1,
        Self::Heading2,
        Self::Heading3,
        Self::Bullet,
        Self::Numbered,
        Self::Quote,
        Self::Code,
        Self::Callout,
        Self::Divider,
    ];

    const fn label_key(self) -> Key {
        match self {
            Self::Paragraph => Key::SlashText,
            Self::Heading1 => Key::EditorActionHeading1,
            Self::Heading2 => Key::EditorActionHeading2,
            Self::Heading3 => Key::EditorActionHeading3,
            Self::Bullet => Key::EditorActionBulletList,
            Self::Numbered => Key::EditorActionNumberedList,
            Self::Quote => Key::EditorActionQuote,
            Self::Code => Key::EditorActionCode,
            Self::Callout => Key::SlashCallout,
            Self::Divider => Key::EditorActionDivider,
        }
    }

    const fn icon(self) -> IconName {
        match self {
            Self::Paragraph => IconName::FileText,
            Self::Heading1 => IconName::Heading1,
            Self::Heading2 => IconName::Heading2,
            Self::Heading3 => IconName::Heading3,
            Self::Bullet => IconName::List,
            Self::Numbered => IconName::ListOrdered,
            Self::Quote => IconName::Quote,
            Self::Code => IconName::Code,
            Self::Callout => IconName::Info,
            Self::Divider => IconName::Minus,
        }
    }

    fn kind(self) -> BlockKind {
        match self {
            Self::Paragraph => BlockKind::Paragraph,
            Self::Heading1 => BlockKind::Heading(1),
            Self::Heading2 => BlockKind::Heading(2),
            Self::Heading3 => BlockKind::Heading(3),
            Self::Bullet => BlockKind::Bullet,
            Self::Numbered => BlockKind::Numbered,
            Self::Quote => BlockKind::Quote,
            Self::Code => BlockKind::Code {
                lang: String::new(),
            },
            Self::Callout => BlockKind::Callout {
                kind: CalloutKind::Tip,
                title: None,
            },
            Self::Divider => BlockKind::Divider,
        }
    }
}

fn slash_matches(command: SlashCommand, query: &str, locale: Locale) -> bool {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return true;
    }
    t(locale, command.label_key())
        .to_lowercase()
        .contains(&query)
}

fn placeholder_for(locale: Locale, kind: &BlockKind, active: bool) -> SharedString {
    if active && matches!(kind, BlockKind::Paragraph) {
        t(locale, Key::EditorSlashHint).into()
    } else {
        "".into()
    }
}

fn decorations_for(text: &str, runs: &[StyleRun], palette: Palette) -> Vec<TextDecoration> {
    let len = text.len();
    runs.iter()
        .filter_map(|run| {
            let start = clamp_boundary(text, run.range.start.min(len));
            let end = clamp_boundary(text, run.range.end.min(len));
            if start >= end {
                return None;
            }
            let mut style = HighlightStyle::default();
            if run.style.bold {
                style.font_weight = Some(FontWeight::BOLD);
            }
            if run.style.italic {
                style.font_style = Some(FontStyle::Italic);
            }
            if run.style.code {
                style.color = Some(palette.accent.into());
                style.background_color = Some(palette.field.into());
            }
            if run.style.link.is_some() {
                style.color = Some(palette.accent.into());
                style.underline = Some(UnderlineStyle {
                    thickness: px(1.),
                    color: Some(palette.accent.into()),
                    wavy: false,
                });
            }
            Some(TextDecoration::new(start..end, style))
        })
        .collect()
}

fn common_prefix_chars(old: &str, new: &str) -> usize {
    let mut idx = 0;
    for (a, b) in old.chars().zip(new.chars()) {
        if a != b {
            break;
        }
        idx += a.len_utf8();
    }
    idx
}

fn common_suffix_chars(old: &str, new: &str) -> usize {
    let mut idx = 0;
    for (a, b) in old.chars().rev().zip(new.chars().rev()) {
        if a != b {
            break;
        }
        idx += a.len_utf8();
    }
    idx.min(old.len()).min(new.len())
}

impl BlockEditor {
    pub(super) fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        body: &str,
        title: Option<&str>,
        palette: Palette,
        locale: Locale,
        font_size: f32,
    ) -> Self {
        let mut editor = Self {
            palette,
            locale,
            font_size,
            blocks: Vec::new(),
            active: None,
            slash: None,
            hidden_heading: None,
            next_id: 1,
        };
        for model in blocks::parse_blocks(body) {
            let node = editor.make_node(model, window, cx);
            editor.blocks.push(node);
        }
        if let Some(title) = title.map(str::trim).filter(|title| !title.is_empty())
            && let Some(first) = editor.blocks.first()
            && matches!(first.model.kind, BlockKind::Heading(1))
            && first.model.text.trim() == title
        {
            editor.hidden_heading = Some(first.id);
        }
        editor
    }

    fn make_node(
        &mut self,
        model: Block,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> BlockNode {
        let id = self.next_id;
        self.next_id += 1;
        let palette = self.palette;
        let locale = self.locale;
        let placeholder = placeholder_for(locale, &model.kind, false);
        let initial_text = model.text.clone();
        let decorations = decorations_for(&model.text, &model.runs, palette);
        let input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 48)
                .soft_wrap(true)
                .submit_on_enter(true)
                .placeholder(placeholder)
                .default_value(initial_text)
        });
        input.update(cx, |state, cx| state.set_decorations(decorations, cx));
        let sub = cx.subscribe_in(
            &input,
            window,
            move |this: &mut Self, input, event: &InputEvent, window, cx| {
                this.on_input_event(id, input, event, window, cx);
            },
        );
        BlockNode {
            id,
            model,
            input,
            _sub: sub,
        }
    }

    fn models(&self) -> Vec<Block> {
        self.blocks.iter().map(|node| node.model.clone()).collect()
    }

    pub(super) fn body_markdown(&self) -> String {
        blocks::render_blocks(&self.models())
    }

    pub(super) fn word_count(&self) -> usize {
        self.blocks
            .iter()
            .map(|node| word_count(&node.model.text))
            .sum()
    }

    pub(super) fn set_font_size(&mut self, size: f32, cx: &mut Context<Self>) {
        self.font_size = size;
        cx.notify();
    }

    pub(super) fn set_palette(&mut self, palette: Palette, cx: &mut Context<Self>) {
        self.palette = palette;
        for node in &self.blocks {
            let decorations = decorations_for(&node.model.text, &node.model.runs, palette);
            node.input
                .update(cx, |state, cx| state.set_decorations(decorations, cx));
        }
        cx.notify();
    }

    pub(super) fn set_locale(
        &mut self,
        locale: Locale,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.locale = locale;
        for node in &self.blocks {
            let placeholder = placeholder_for(locale, &node.model.kind, false);
            node.input.update(cx, |state, cx| {
                state.set_placeholder(placeholder, window, cx)
            });
        }
        cx.notify();
    }

    pub(super) fn rename_heading(
        &mut self,
        old_title: &str,
        new_title: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(idx) = self.blocks.iter().position(|node| {
            matches!(node.model.kind, BlockKind::Heading(1)) && node.model.text == old_title
        }) else {
            return;
        };
        let len = new_title.len();
        self.set_node_content(idx, None, new_title.to_owned(), Vec::new(), len, window, cx);
        cx.notify();
    }

    pub(super) fn focus_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.active
            && self.index_of(id).is_some()
        {
            self.focus_block(id, window, cx);
        }
    }

    pub(super) fn toggle_inline_format(&mut self, toggle: InlineToggle, cx: &mut Context<Self>) {
        let Some(id) = self
            .active
            .or_else(|| self.blocks.first().map(|node| node.id))
        else {
            return;
        };
        let Some(idx) = self.index_of(id) else {
            return;
        };
        let input = self.blocks[idx].input.clone();
        let range = input.read(cx).selected_range();
        if range.start == range.end {
            return;
        }
        let text = self.blocks[idx].model.text.clone();
        let new_runs = toggle_inline_style(&text, &self.blocks[idx].model.runs, range, toggle);
        if new_runs == self.blocks[idx].model.runs {
            return;
        }
        let decorations = decorations_for(&text, &new_runs, self.palette);
        self.blocks[idx].model.runs = new_runs;
        input.update(cx, |state, cx| state.set_decorations(decorations, cx));
        self.emit_changed(cx);
        cx.notify();
    }

    fn index_of(&self, id: u64) -> Option<usize> {
        self.blocks.iter().position(|node| node.id == id)
    }

    fn emit_changed(&mut self, cx: &mut Context<Self>) {
        let words = self.word_count();
        cx.emit(BlockEditorEvent::Changed { words });
    }

    #[allow(clippy::too_many_arguments)]
    fn set_node_content(
        &mut self,
        idx: usize,
        kind: Option<BlockKind>,
        text: String,
        runs: Vec<StyleRun>,
        cursor: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let palette = self.palette;
        let locale = self.locale;
        let node = &mut self.blocks[idx];
        if let Some(kind) = kind {
            node.model.kind = kind;
        }
        node.model.text.clone_from(&text);
        node.model.runs.clone_from(&runs);
        let placeholder = placeholder_for(locale, &node.model.kind, false);
        let decorations = decorations_for(&text, &runs, palette);
        let input = node.input.clone();
        let cursor = clamp_boundary(&text, cursor.min(text.len()));
        input.update(cx, |state, cx| {
            state.set_value(text.clone(), window, cx);
            state.set_decorations(decorations, cx);
            state.set_placeholder(placeholder, window, cx);
            state.set_selected_range(cursor..cursor, cx);
        });
    }

    fn sync_placeholders(&self, window: &mut Window, cx: &mut Context<Self>) {
        for node in &self.blocks {
            let placeholder =
                placeholder_for(self.locale, &node.model.kind, self.active == Some(node.id));
            node.input.update(cx, |state, cx| {
                state.set_placeholder(placeholder, window, cx)
            });
        }
    }

    fn focus_block(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(idx) = self.index_of(id) {
            self.active = Some(id);
            let input = self.blocks[idx].input.clone();
            input.update(cx, |state, cx| state.focus(window, cx));
            self.sync_placeholders(window, cx);
            cx.notify();
        }
    }

    fn insert_node_at(
        &mut self,
        index: usize,
        model: Block,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> u64 {
        let node = self.make_node(model, window, cx);
        let id = node.id;
        let index = index.min(self.blocks.len());
        self.blocks.insert(index, node);
        id
    }

    fn insert_paragraph_after(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.index_of(id) else {
            return;
        };
        let new_id = self.insert_node_at(idx + 1, Block::paragraph(""), window, cx);
        self.focus_block(new_id, window, cx);
        self.emit_changed(cx);
        cx.notify();
    }

    fn delete_block(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.index_of(id) else {
            return;
        };
        if self.slash.as_ref().is_some_and(|s| s.block_id == id) {
            self.slash = None;
        }
        if self.blocks.len() == 1 {
            self.set_node_content(
                idx,
                Some(BlockKind::Paragraph),
                String::new(),
                Vec::new(),
                0,
                window,
                cx,
            );
            let only = self.blocks[0].id;
            self.focus_block(only, window, cx);
            self.emit_changed(cx);
            cx.notify();
            return;
        }
        self.blocks.remove(idx);
        if self.blocks.is_empty() {
            let id = self.insert_node_at(0, Block::paragraph(""), window, cx);
            self.focus_block(id, window, cx);
            self.emit_changed(cx);
            cx.notify();
            return;
        }
        let only_hidden = self.blocks.len() == 1
            && self
                .hidden_heading
                .is_some_and(|hid| self.blocks[0].id == hid);
        if only_hidden {
            let new_id = self.insert_node_at(1, Block::paragraph(""), window, cx);
            self.focus_block(new_id, window, cx);
            self.emit_changed(cx);
            cx.notify();
            return;
        }
        let mut target = idx.min(self.blocks.len() - 1);
        if self.hidden_heading == Some(self.blocks[target].id) {
            target = (target + 1).min(self.blocks.len() - 1);
        }
        let target_id = self.blocks[target].id;
        self.focus_block(target_id, window, cx);
        self.emit_changed(cx);
        cx.notify();
    }

    fn refresh_slash(&mut self, block_id: u64, text: &str, cursor: usize) {
        let open = text.starts_with('/')
            && !text.contains('\n')
            && cursor <= text.len()
            && self.active == Some(block_id);
        if open {
            self.slash = Some(SlashState {
                block_id,
                query: text[1..].to_owned(),
            });
        } else if self
            .slash
            .as_ref()
            .is_some_and(|state| state.block_id == block_id)
        {
            self.slash = None;
        }
    }

    fn apply_slash_command(
        &mut self,
        block_id: u64,
        command: SlashCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(idx) = self.index_of(block_id) else {
            return;
        };
        self.slash = None;
        let kind = command.kind();
        if matches!(kind, BlockKind::Divider) {
            self.set_node_content(
                idx,
                Some(BlockKind::Divider),
                String::new(),
                Vec::new(),
                0,
                window,
                cx,
            );
            let new_id = self.insert_node_at(idx + 1, Block::paragraph(""), window, cx);
            self.focus_block(new_id, window, cx);
            self.emit_changed(cx);
            cx.notify();
            return;
        }
        self.set_node_content(idx, Some(kind), String::new(), Vec::new(), 0, window, cx);
        self.focus_block(block_id, window, cx);
        self.emit_changed(cx);
        cx.notify();
    }

    fn on_input_event(
        &mut self,
        id: u64,
        input: &Entity<TextareaState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => self.handle_change(id, window, cx),
            InputEvent::PressEnter { shift, .. } => {
                if !*shift {
                    self.handle_enter(id, window, cx);
                }
            },
            InputEvent::Focus => {
                self.active = Some(id);
                if self
                    .slash
                    .as_ref()
                    .is_some_and(|state| state.block_id != id)
                {
                    self.slash = None;
                }
                let _ = input;
                self.sync_placeholders(window, cx);
                cx.notify();
            },
            InputEvent::Blur => {},
        }
    }

    fn handle_change(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(idx) = self.index_of(id) else {
            return;
        };
        let input = self.blocks[idx].input.clone();
        let old_model = self.blocks[idx].model.clone();
        let (new_text, selection) = {
            let state = input.read(cx);
            (state.value().to_string(), state.selected_range())
        };
        if new_text == old_model.text {
            return;
        }
        let cursor = clamp_boundary(&new_text, selection.end);
        let prefix = common_prefix_chars(&old_model.text, &new_text);
        let suffix = common_suffix_chars(&old_model.text[prefix..], &new_text[prefix..]);
        let old_end = old_model.text.len().saturating_sub(suffix);
        let runs = adjust_runs_after_edit(
            &old_model.runs,
            old_model.text.len(),
            new_text.len(),
            prefix,
            old_end,
        );
        let mut text = new_text;
        let mut runs = runs;
        let mut cursor = cursor;

        self.blocks[idx].model.text.clone_from(&text);
        self.blocks[idx].model.runs.clone_from(&runs);

        // Block Markdown shortcuts: "# ", "## ", "- ", "1. ", "> ", "```", "---".
        if let Some((kind, rest, new_cursor)) = block_shortcut(&old_model.kind, &text, cursor) {
            if matches!(kind, BlockKind::Divider) {
                self.slash = None;
                self.set_node_content(
                    idx,
                    Some(BlockKind::Divider),
                    String::new(),
                    Vec::new(),
                    0,
                    window,
                    cx,
                );
                let new_id = self.insert_node_at(idx + 1, Block::paragraph(""), window, cx);
                self.focus_block(new_id, window, cx);
                self.emit_changed(cx);
                cx.notify();
                return;
            }
            self.set_node_content(idx, Some(kind), rest, Vec::new(), new_cursor, window, cx);
            self.focus_block(id, window, cx);
            self.emit_changed(cx);
            cx.notify();
            return;
        }

        // Inline Markdown auto-format at the cursor: **bold**, *italic*, `code`, [link](url).
        if let Some((clean_text, clean_runs, new_cursor)) = autoformat_inline(&text, &runs, cursor)
        {
            text = clean_text;
            runs = clean_runs;
            cursor = new_cursor;
            self.set_node_content(idx, None, text.clone(), runs, cursor, window, cx);
            self.refresh_slash(id, &text, cursor);
            self.emit_changed(cx);
            cx.notify();
            return;
        }

        self.refresh_slash(id, &text, cursor);
        self.emit_changed(cx);
        cx.notify();
    }

    fn handle_enter(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(slash) = self.slash.clone()
            && slash.block_id == id
        {
            let matched = SlashCommand::ALL
                .into_iter()
                .find(|command| slash_matches(*command, &slash.query, self.locale));
            if let Some(command) = matched {
                self.apply_slash_command(id, command, window, cx);
            } else {
                self.slash = None;
                cx.notify();
            }
            return;
        }
        let Some(idx) = self.index_of(id) else {
            return;
        };
        let input = self.blocks[idx].input.clone();
        let model = self.blocks[idx].model.clone();
        let selection = input.read(cx).selected_range();
        let start = clamp_boundary(&model.text, selection.start.min(model.text.len()));
        let end = clamp_boundary(&model.text, selection.end.min(model.text.len()));

        if matches!(model.kind, BlockKind::Code { .. }) {
            let mut new_text = String::with_capacity(model.text.len() + 1);
            new_text.push_str(&model.text[..start]);
            new_text.push('\n');
            new_text.push_str(&model.text[end..]);
            let runs =
                adjust_runs_after_edit(&model.runs, model.text.len(), new_text.len(), start, end);
            self.set_node_content(idx, None, new_text, runs, start + 1, window, cx);
            self.emit_changed(cx);
            cx.notify();
            return;
        }

        if model.text.is_empty() && !matches!(model.kind, BlockKind::Paragraph) {
            self.set_node_content(
                idx,
                Some(BlockKind::Paragraph),
                String::new(),
                Vec::new(),
                0,
                window,
                cx,
            );
            self.focus_block(id, window, cx);
            self.emit_changed(cx);
            cx.notify();
            return;
        }

        let cursor = end;
        let (left, right) = split_block_at(&model, cursor);
        let new_kind = match model.kind {
            BlockKind::Bullet => BlockKind::Bullet,
            BlockKind::Numbered => BlockKind::Numbered,
            _ => BlockKind::Paragraph,
        };
        let left_cursor = left.text.len();
        self.set_node_content(idx, None, left.text, left.runs, left_cursor, window, cx);
        let new_model = Block {
            kind: new_kind,
            text: right.text,
            runs: right.runs,
        };
        let new_id = self.insert_node_at(idx + 1, new_model, window, cx);
        self.focus_block(new_id, window, cx);
        self.emit_changed(cx);
        cx.notify();
    }

    fn render_textarea(&self, node: &BlockNode) -> AnyElement {
        let p = self.palette;
        let (size, weight, line_height, color, family) = match &node.model.kind {
            BlockKind::Paragraph => (
                self.font_size,
                FontWeight::NORMAL,
                1.65,
                p.text,
                ui_font_family(),
            ),
            BlockKind::Heading(1) => (30., FontWeight::BOLD, 1.25, p.text, ui_font_family()),
            BlockKind::Heading(2) => (23., FontWeight::SEMIBOLD, 1.3, p.text, ui_font_family()),
            BlockKind::Heading(_) => (19., FontWeight::SEMIBOLD, 1.35, p.text, ui_font_family()),
            BlockKind::Bullet | BlockKind::Numbered => (
                self.font_size,
                FontWeight::NORMAL,
                1.65,
                p.text,
                ui_font_family(),
            ),
            BlockKind::Quote => (
                self.font_size - 1.,
                FontWeight::NORMAL,
                1.65,
                p.text_muted,
                ui_font_family(),
            ),
            BlockKind::Code { .. } => (13.5, FontWeight::NORMAL, 1.55, p.text, mono_family()),
            BlockKind::Callout { .. } => (
                self.font_size - 2.5,
                FontWeight::NORMAL,
                1.55,
                p.text,
                ui_font_family(),
            ),
            BlockKind::Divider => (
                self.font_size,
                FontWeight::NORMAL,
                1.65,
                p.text,
                ui_font_family(),
            ),
        };
        div()
            .w_full()
            .min_w(px(0.))
            .child(
                Textarea::new(&node.input)
                    .bordered(false)
                    .appearance(false)
                    .w_full()
                    .font_family(family)
                    .text_size(px(size))
                    .line_height(relative(line_height))
                    .font_weight(weight)
                    .text_color(color),
            )
            .into_any_element()
    }

    fn render_block(&self, idx: usize, node: &BlockNode, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette;
        let locale = self.locale;
        let group_id: SharedString = format!("block-row-{}", node.id).into();
        let block_id = node.id;
        let active = self.active == Some(node.id);
        let controls_opacity = if active { 1.0 } else { 0.0 };

        let add_button = div()
            .id(SharedString::from(format!("block-add-{}", node.id)))
            .size(px(22.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(5.))
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .role(Role::Button)
            .aria_label(t(locale, Key::EditorAddBlock))
            .child(
                Icon::new(IconName::Plus)
                    .size(px(12.))
                    .text_color(p.text_faint),
            )
            .on_click(cx.listener(move |this: &mut Self, _, window, cx| {
                this.insert_paragraph_after(block_id, window, cx);
            }))
            .into_any_element();

        let delete_button = div()
            .id(SharedString::from(format!("block-delete-{}", node.id)))
            .size(px(22.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(5.))
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .role(Role::Button)
            .aria_label(t(locale, Key::CommonDelete))
            .child(
                Icon::new(IconName::Trash)
                    .size(px(12.))
                    .text_color(p.text_faint),
            )
            .on_click(cx.listener(move |this: &mut Self, _, window, cx| {
                this.delete_block(block_id, window, cx);
            }))
            .into_any_element();

        let gutter = div()
            .w(px(38.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(1.))
            .pt(px(2.))
            .opacity(controls_opacity)
            .group_hover(group_id.clone(), move |style| style.opacity(1.0))
            .child(add_button)
            .child(delete_button);

        let content: AnyElement = match &node.model.kind {
            BlockKind::Paragraph | BlockKind::Heading(_) => self.render_textarea(node),
            BlockKind::Bullet => div()
                .w_full()
                .flex()
                .items_start()
                .gap(px(8.))
                .child(
                    div()
                        .w(px(14.))
                        .text_size(px(self.font_size))
                        .line_height(relative(1.65))
                        .text_color(p.text_muted)
                        .child("•"),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(self.render_textarea(node)),
                )
                .into_any_element(),
            BlockKind::Numbered => {
                let mut number = 1_usize;
                for prev in self.blocks[..idx].iter().rev() {
                    if matches!(prev.model.kind, BlockKind::Numbered) {
                        number += 1;
                    } else {
                        break;
                    }
                }
                div()
                    .w_full()
                    .flex()
                    .items_start()
                    .gap(px(6.))
                    .child(
                        div()
                            .w(px(22.))
                            .flex_shrink_0()
                            .text_size(px(self.font_size - 2.))
                            .line_height(relative(2.1))
                            .text_color(p.text_muted)
                            .child(format!("{number}.")),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(self.render_textarea(node)),
                    )
                    .into_any_element()
            },
            BlockKind::Quote => div()
                .w_full()
                .bg(p.field)
                .rounded(px(p.radius + 4.0))
                .px(px(16.))
                .py(px(8.))
                .child(self.render_textarea(node))
                .into_any_element(),
            BlockKind::Code { .. } => div()
                .w_full()
                .bg(p.surface_alt)
                .rounded(px(p.radius + 4.0))
                .px(px(16.))
                .py(px(10.))
                .child(self.render_textarea(node))
                .into_any_element(),
            BlockKind::Callout { kind, title } => {
                let (color, icon_name) = match kind {
                    CalloutKind::Tip => (p.accent, IconName::Star),
                    CalloutKind::Note => (p.info, IconName::Info),
                    CalloutKind::Warning => (p.warning, IconName::TriangleAlert),
                };
                div()
                    .w_full()
                    .bg(tint(p.surface, color, 0.10))
                    .rounded(px(p.radius + 4.0))
                    .px(px(14.))
                    .py(px(10.))
                    .flex()
                    .items_start()
                    .gap(px(10.))
                    .child(
                        div()
                            .pt(px(3.))
                            .child(Icon::new(icon_name).size(px(16.)).text_color(color)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .when_some(title.clone(), |el, title| {
                                el.child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(color)
                                        .child(title),
                                )
                            })
                            .child(self.render_textarea(node)),
                    )
                    .into_any_element()
            },
            BlockKind::Divider => div()
                .w_full()
                .py(px(10.))
                .child(div().w_full().h(px(1.)).bg(p.surface_alt))
                .into_any_element(),
        };

        let mut wrapper = div()
            .id(SharedString::from(format!("block-{}", node.id)))
            .flex()
            .flex_col()
            .w_full()
            .gap(px(2.))
            .pt(px(match node.model.kind {
                BlockKind::Heading(1) => 12.,
                BlockKind::Heading(2) => 8.,
                BlockKind::Heading(_) => 5.,
                BlockKind::Divider => 4.,
                _ => 1.,
            }))
            .child(
                div()
                    .group(group_id)
                    .flex()
                    .items_start()
                    .w_full()
                    .gap(px(4.))
                    .child(gutter)
                    .child(div().flex_1().min_w(px(0.)).child(content)),
            );

        if let Some(slash) = self
            .slash
            .as_ref()
            .filter(|state| state.block_id == node.id)
        {
            let items: Vec<AnyElement> = SlashCommand::ALL
                .into_iter()
                .filter(|command| slash_matches(*command, &slash.query, locale))
                .enumerate()
                .map(|(item_idx, command)| {
                    let first = item_idx == 0;
                    let label = t(locale, command.label_key());
                    div()
                        .id(SharedString::from(format!(
                            "slash-{}-{:?}",
                            node.id, command
                        )))
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .py(px(5.))
                        .rounded(px(p.radius))
                        .cursor_pointer()
                        .bg(if first { p.selection } else { p.canvas })
                        .hover(move |s| s.bg(p.hover))
                        .role(Role::Button)
                        .aria_label(label)
                        .child(
                            Icon::new(command.icon())
                                .size(px(15.))
                                .text_color(p.text_muted),
                        )
                        .child(div().text_size(px(13.)).text_color(p.text).child(label))
                        .on_click(cx.listener(move |this: &mut Self, _, window, cx| {
                            this.apply_slash_command(block_id, command, window, cx);
                        }))
                        .into_any_element()
                })
                .collect();
            let body: AnyElement = if items.is_empty() {
                div()
                    .px_3()
                    .py_2()
                    .text_size(px(12.))
                    .text_color(p.text_faint)
                    .child(t(locale, Key::SlashNoResults))
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .p(px(4.))
                    .children(items)
                    .into_any_element()
            };
            wrapper = wrapper.child(
                div().pl(px(42.)).pt(px(2.)).child(
                    div()
                        .w(px(270.))
                        .bg(p.canvas)
                        .rounded(px(p.radius + 2.0))
                        .child(body),
                ),
            );
        }

        wrapper.into_any_element()
    }
}

impl Render for BlockEditor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows: Vec<AnyElement> = Vec::with_capacity(self.blocks.len());
        for (idx, node) in self.blocks.iter().enumerate() {
            if self.hidden_heading == Some(node.id) {
                continue;
            }
            rows.push(self.render_block(idx, node, cx));
        }
        div().w_full().flex().flex_col().gap(px(2.)).children(rows)
    }
}
