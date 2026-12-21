//! Molecules: small compositions of atoms with a single purpose.

use gpui_kit::assets::IconName;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Rgba, Role, SharedString, Window, div, px,
    relative,
};

use crate::theme::{Palette, tint};
use crate::ui::atoms::{icon_tile, status_dot};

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

/// Compact Notion/Zed-style page title.
pub fn page_title(title: impl Into<SharedString>, p: Palette) -> AnyElement {
    div()
        .text_size(px(26.))
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(relative(1.2))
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
        .gap(px(6.))
        .child(
            div()
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_muted)
                .child(label),
        )
        .child(control)
        .when_some(hint, |el, hint| {
            el.child(
                div()
                    .text_size(px(12.))
                    .line_height(relative(1.45))
                    .text_color(p.text_faint)
                    .child(hint),
            )
        })
        .into_any_element()
}

/// Settings row: label + optional description on the left, control on the right.
pub fn setting_row(
    label: impl Into<SharedString>,
    hint: Option<SharedString>,
    control: impl IntoElement,
    p: Palette,
) -> AnyElement {
    let label: SharedString = label.into();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_6()
        .px_3()
        .py(px(10.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .flex_1()
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(13.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text)
                        .child(label),
                )
                .when_some(hint, |el, hint| {
                    el.child(
                        div()
                            .text_size(px(12.))
                            .line_height(relative(1.45))
                            .text_color(p.text_muted)
                            .child(hint),
                    )
                }),
        )
        .child(control)
        .into_any_element()
}

/// Flat tinted notice banner (Notion callout-like).
pub fn notice(message: impl Into<SharedString>, tone: Tone, p: Palette) -> AnyElement {
    let message: SharedString = message.into();
    let color = tone.color(p);
    div()
        .w_full()
        .rounded(px(p.radius))
        .bg(tint(p.surface, color, 0.10))
        .px_4()
        .py_3()
        .text_size(px(13.))
        .line_height(relative(1.45))
        .text_color(color)
        .child(message)
        .into_any_element()
}

/// Empty state block: icon tile + title + hint inside a tonal surface.
pub fn empty_block(
    icon_name: IconName,
    title: impl Into<SharedString>,
    hint: impl Into<SharedString>,
    p: Palette,
) -> AnyElement {
    let title: SharedString = title.into();
    let hint: SharedString = hint.into();
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .bg(p.canvas)
        .rounded(px(p.radius + 4.0))
        .px_6()
        .py(px(32.))
        .child(icon_tile(icon_name, 32., p.surface, p.text_faint))
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text)
                .child(title),
        )
        .child(
            div()
                .max_w(px(380.))
                .text_center()
                .text_size(px(12.5))
                .line_height(relative(1.5))
                .text_color(p.text_muted)
                .child(hint),
        )
        .into_any_element()
}

/// Soft tonal pill with a colored status dot (Notion select option look).
pub fn status_pill(label: impl Into<SharedString>, color: Rgba, p: Palette) -> AnyElement {
    let label: SharedString = label.into();
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(8.))
        .py(px(2.5))
        .rounded(px(5.))
        .bg(tint(p.surface, color, 0.14))
        .text_color(color)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .child(status_dot(color, 6.))
        .child(label)
        .into_any_element()
}

/// Clickable status pill used to change a chapter status inline.
pub fn status_pill_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    color: Rgba,
    active: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    let aria = label.clone();
    let bg = if active {
        tint(p.surface, color, 0.14)
    } else {
        p.surface
    };
    let hover_bg = if active { bg } else { p.hover };
    let fg = if active { color } else { p.text_faint };
    let dot = if active { color } else { p.selection };
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(8.))
        .py(px(3.))
        .rounded(px(5.))
        .bg(bg)
        .text_color(fg)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .role(Role::Button)
        .aria_label(aria)
        .child(status_dot(dot, 6.))
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

/// Thin flat progress bar (`fraction` in `0.0..=1.0`).
pub fn progress_bar(fraction: f32, p: Palette) -> AnyElement {
    let fraction = fraction.clamp(0.0, 1.0);
    div()
        .w_full()
        .h(px(6.))
        .rounded(px(3.))
        .bg(p.surface_alt)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(fraction))
                .rounded(px(3.))
                .bg(p.accent),
        )
        .into_any_element()
}
