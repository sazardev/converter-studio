//! Organisms: reusable shell blocks composed from molecules and atoms.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, div, px};

use crate::theme::Palette;
use crate::ui::atoms::eyebrow;
use cs_i18n::{Key, Locale, t};

/// Props for the sidebar drawer organism.
pub struct SidebarProps {
    pub locale: Locale,
}

/// Slot content for the sidebar organism.
pub struct SidebarSlots {
    pub workspace: AnyElement,
    pub nav: Vec<AnyElement>,
    pub chapters: Vec<AnyElement>,
    pub new_chapter: AnyElement,
    pub settings: AnyElement,
    pub language: AnyElement,
}

/// Minimal collapsible workspace drawer: workspace switcher, navigation,
/// chapter page tree, add-page button, settings and language switch.
pub fn sidebar(p: Palette, props: SidebarProps, slots: SidebarSlots) -> AnyElement {
    let locale = props.locale;
    div()
        .w(px(236.))
        .h_full()
        .flex()
        .flex_col()
        .bg(p.canvas)
        .py_2()
        .px_2()
        .gap(px(1.))
        .child(div().px_1().child(slots.workspace))
        .child(
            div()
                .pt_2()
                .flex()
                .flex_col()
                .gap(px(1.))
                .children(slots.nav),
        )
        .child(
            div()
                .px_2()
                .pt_5()
                .pb_1()
                .flex()
                .items_center()
                .justify_between()
                .child(eyebrow(t(locale, Key::NotebookChapters), p))
                .child(slots.new_chapter),
        )
        .child(
            div()
                .id("sidebar-chapters")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(1.))
                .children(slots.chapters),
        )
        .child(
            div()
                .px_1()
                .pt_2()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(slots.settings)
                .child(slots.language),
        )
        .into_any_element()
}

/// Minimal scrollable centered page surface.
pub fn page_surface(p: Palette, child: AnyElement) -> AnyElement {
    div()
        .id("view-scroll")
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .bg(p.surface)
        .child(
            div()
                .w_full()
                .max_w(px(920.))
                .mx_auto()
                .px(px(36.))
                .pt(px(44.))
                .pb(px(56.))
                .child(child),
        )
        .into_any_element()
}
