//! Atoms: indivisible flat visual primitives.

use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Icon, IconName};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Entity, Rgba, SharedString, Window, div, px,
};

use crate::theme::Palette;

/// Flat primary or tonal button.
pub fn flat_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    let (bg, fg, hover) = if primary {
        (p.accent, p.accent_text, p.accent_hover)
    } else {
        (p.surface_alt, p.text, p.hover)
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .px_4()
        .py(px(8.))
        .rounded(px(p.radius))
        .bg(bg)
        .text_color(fg)
        .text_size(px(12.))
        .font_weight(gpui_kit::FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

/// Flat toggle/filter chip (selected = accent, otherwise tonal).
pub fn toggle_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    let (bg, fg, hover) = if active {
        (p.accent, p.accent_text, p.accent_hover)
    } else {
        (p.surface_alt, p.text_muted, p.hover)
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .px_3()
        .py(px(6.))
        .rounded(px(p.radius))
        .bg(bg)
        .text_color(fg)
        .text_size(px(12.))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

/// Borderless tonal input shell around a GPUI Kit input state.
pub fn flat_input(state: &Entity<InputState>, p: Palette) -> AnyElement {
    div()
        .w_full()
        .bg(p.field)
        .rounded(px(p.radius))
        .px_3()
        .py_1()
        .child(
            Input::new(state)
                .bordered(false)
                .w_full()
                .text_size(px(13.)),
        )
        .into_any_element()
}

/// Icon atom with an explicit color.
pub fn icon(icon: IconName, color: Rgba) -> AnyElement {
    Icon::new(icon).text_color(color).into_any_element()
}

/// Small flat status dot.
pub fn status_dot(color: Rgba, size: f32) -> AnyElement {
    div()
        .size(px(size))
        .rounded(px(size / 2.0))
        .bg(color)
        .into_any_element()
}

/// Muted eyebrow section label.
pub fn eyebrow(label: impl Into<SharedString>, p: Palette) -> AnyElement {
    div()
        .text_size(px(11.))
        .text_color(p.text_faint)
        .child(label.into())
        .into_any_element()
}
