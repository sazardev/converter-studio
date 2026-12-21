//! Atoms: indivisible flat visual primitives in the Notion-adapted language.

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Entity, FontWeight, Rgba, Role, SharedString, Window,
    div, px,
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
    let aria = label.clone();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .px_3()
        .py(px(6.))
        .rounded(px(p.radius))
        .bg(bg)
        .text_color(fg)
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .role(Role::Button)
        .aria_label(aria)
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

/// Compact ghost text button (Notion toolbar / inline action).
pub fn ghost_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    let aria = label.clone();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .px(px(8.))
        .py(px(4.))
        .rounded(px(p.radius))
        .cursor_pointer()
        .text_color(p.text_muted)
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .hover(move |s| s.bg(p.hover).text_color(p.text))
        .role(Role::Button)
        .aria_label(aria)
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

/// Flat toggle/filter chip (selected = tonal selection, otherwise subtle surface).
pub fn toggle_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    let (bg, fg, hover) = if active {
        (p.selection, p.text, p.selection)
    } else {
        (p.surface, p.text_muted, p.hover)
    };
    let aria = label.clone();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .px(px(10.))
        .py(px(4.))
        .rounded(px(p.radius))
        .bg(bg)
        .text_color(fg)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| s.bg(hover).text_color(p.text))
        .role(Role::Button)
        .aria_label(aria)
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

/// Segmented-control option that lives inside a `bg(field)` track.
pub fn segment_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let label: SharedString = label.into();
    let aria = label.clone();
    let (bg, fg, hover) = if active {
        (p.surface, p.text, p.surface)
    } else {
        (p.field, p.text_muted, p.hover)
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .px(px(9.))
        .py(px(3.))
        .rounded(px((p.radius - 2.0).max(2.0)))
        .bg(bg)
        .text_color(fg)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| s.bg(hover).text_color(p.text))
        .role(Role::Button)
        .aria_label(aria)
        .child(label)
        .on_click(on_click)
        .into_any_element()
}

/// Compact Notion-style switch used in settings rows.
pub fn switch(
    id: impl Into<ElementId>,
    checked: bool,
    aria_label: impl Into<SharedString>,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let aria_label: SharedString = aria_label.into();
    div()
        .id(id)
        .w(px(36.))
        .h(px(20.))
        .flex()
        .items_center()
        .px(px(2.))
        .when(checked, |el| el.justify_end())
        .when(!checked, |el| el.justify_start())
        .rounded(px(10.))
        .bg(if checked { p.accent } else { p.selection })
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(aria_label)
        .child(div().size(px(16.)).rounded(px(8.)).bg(if checked {
            p.accent_text
        } else {
            p.surface
        }))
        .on_click(on_click)
        .into_any_element()
}

/// Compact flat ghost icon button with an accessible label (toolbars, row actions).
pub fn icon_tool_button(
    id: impl Into<ElementId>,
    icon_name: IconName,
    active: bool,
    aria_label: impl Into<SharedString>,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let aria_label: SharedString = aria_label.into();
    let (bg, fg, hover) = if active {
        (p.selection, p.accent, p.selection)
    } else {
        (p.surface, p.text_muted, p.hover)
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(p.radius))
        .bg(bg)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .role(Role::Button)
        .aria_label(aria_label)
        .child(Icon::new(icon_name).size(px(15.)).text_color(fg))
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
        .py(px(4.))
        .child(
            Input::new(state)
                .bordered(false)
                .w_full()
                .font_family(crate::util::ui_font_family())
                .text_size(px(13.5)),
        )
        .into_any_element()
}

/// Rounded flat square tile with a centered icon.
pub fn icon_tile(icon_name: IconName, size: f32, bg: Rgba, fg: Rgba) -> AnyElement {
    div()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(size * 0.25))
        .bg(bg)
        .child(Icon::new(icon_name).size(px(size * 0.5)).text_color(fg))
        .into_any_element()
}

/// Rounded flat square tile with centered short text (chapter numbers, marks).
pub fn text_tile(label: impl Into<SharedString>, size: f32, bg: Rgba, fg: Rgba) -> AnyElement {
    div()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(size * 0.25))
        .bg(bg)
        .text_color(fg)
        .text_size(px(size * 0.38))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label.into())
        .into_any_element()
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
        .text_size(px(11.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text_faint)
        .child(label.into())
        .into_any_element()
}
