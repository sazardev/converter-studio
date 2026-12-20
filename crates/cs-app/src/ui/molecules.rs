//! Molecules: small compositions of atoms with a single purpose.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, ElementId, Rgba, SharedString, Window, div, px};

use crate::theme::Palette;
use crate::ui::atoms::toggle_button;

/// Semantic color role for notices and badges.
#[derive(Debug, Clone, Copy)]
pub enum Tone {
    Warning,
    Danger,
}

impl Tone {
    pub const fn color(self, p: Palette) -> Rgba {
        match self {
            Self::Warning => p.warning,
            Self::Danger => p.danger,
        }
    }
}

/// Standard page title + optional subtitle.
pub fn page_header(
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    p: Palette,
) -> AnyElement {
    let title: SharedString = title.into();
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_size(px(24.))
                .font_weight(gpui_kit::FontWeight::BOLD)
                .text_color(p.text)
                .child(title),
        )
        .when_some(subtitle, |el, subtitle| {
            el.child(
                div()
                    .text_size(px(13.))
                    .text_color(p.text_muted)
                    .child(subtitle),
            )
        })
        .into_any_element()
}

/// Section heading used inside pages.
pub fn section_heading(title: impl Into<SharedString>, p: Palette) -> AnyElement {
    div()
        .text_size(px(15.))
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(p.text)
        .child(title.into())
        .into_any_element()
}

/// Label + control + optional hint, stacked with consistent spacing.
pub fn form_field(
    label: impl Into<SharedString>,
    control: impl IntoElement,
    hint: Option<SharedString>,
    p: Palette,
) -> AnyElement {
    let label: SharedString = label.into();
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child(label),
        )
        .child(control)
        .when_some(hint, |el, hint| {
            el.child(
                div()
                    .text_size(px(11.))
                    .text_color(p.text_faint)
                    .child(hint),
            )
        })
        .into_any_element()
}

/// Flat tonal notice banner.
pub fn notice(message: impl Into<SharedString>, tone: Tone, p: Palette) -> AnyElement {
    let message: SharedString = message.into();
    div()
        .w_full()
        .rounded(px(p.radius))
        .bg(p.surface_alt)
        .px_4()
        .py_3()
        .text_size(px(12.))
        .text_color(tone.color(p))
        .child(message)
        .into_any_element()
}

/// Empty state block: title + hint.
pub fn empty_state(
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    p: Palette,
) -> AnyElement {
    let title: SharedString = title.into();
    let hint: SharedString = hint.into();
    div()
        .flex()
        .flex_col()
        .gap_1()
        .bg(p.surface)
        .rounded(px(p.radius))
        .p_5()
        .child(div().text_size(px(14.)).text_color(p.text).child(title))
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child(hint),
        )
        .into_any_element()
}

/// Small utility line of muted copy.
pub fn hint_line(text: impl Into<SharedString>, p: Palette) -> AnyElement {
    div()
        .text_size(px(11.))
        .text_color(p.text_faint)
        .child(text.into())
        .into_any_element()
}

/// Selectable tonal card used by format pickers.
pub fn selectable_format_card(
    id: &'static str,
    selected: bool,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let title: SharedString = title.into();
    let description: SharedString = description.into();
    let bg = if selected { p.selection } else { p.surface };
    let dot = if selected { p.accent } else { p.surface_alt };
    div()
        .id(id)
        .flex_1()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded(px(p.radius))
        .bg(bg)
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().size(px(8.)).rounded(px(4.)).bg(dot))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .child(title),
                ),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(p.text_muted)
                .child(description),
        )
        .on_click(on_click)
        .into_any_element()
}

/// Selectable theme chip.
pub fn theme_chip(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    toggle_button(id, label, selected, p, on_click)
}

/// Row inside a settings section with a trailing toggle.
pub fn toggle_setting_row(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    value: bool,
    on_label: &'static str,
    off_label: &'static str,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .px_4()
        .py_3()
        .rounded(px(p.radius))
        .bg(p.surface)
        .child(div().text_size(px(13.)).child(label))
        .child(toggle_button(
            id,
            if value { on_label } else { off_label },
            value,
            p,
            on_click,
        ))
        .into_any_element()
}

/// Flat status label (Done / Failed / Cancelled).
pub fn status_text(label: impl Into<SharedString>, color: Rgba) -> AnyElement {
    div()
        .text_size(px(11.))
        .text_color(color)
        .child(label.into())
        .into_any_element()
}
