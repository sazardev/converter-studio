//! Organisms: reusable shell blocks composed from molecules and atoms.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div, px};

use crate::theme::Palette;
use crate::ui::atoms::{eyebrow, status_dot};
use cs_i18n::{Key, Locale, t};

/// Props for the sidebar organism.
pub struct SidebarProps<'a> {
    pub locale: Locale,
    pub project_title: Option<&'a str>,
    pub engine_ready: bool,
    pub engine_version: &'a str,
    pub recent_empty: bool,
}

/// Slot content for the sidebar organism.
pub struct SidebarSlots {
    pub nav: Vec<AnyElement>,
    pub recent: Vec<AnyElement>,
    pub language: AnyElement,
}

/// Sidebar organism: brand, project context, navigation, recents, engine state.
pub fn sidebar(p: Palette, props: SidebarProps<'_>, slots: SidebarSlots) -> AnyElement {
    let locale = props.locale;
    let project_title = props.project_title.map_or_else(
        || t(locale, Key::SidebarNoProject).to_owned(),
        str::to_owned,
    );
    let engine_label = if props.engine_ready {
        t(locale, Key::SidebarEngineReady)
    } else {
        t(locale, Key::SidebarEngineMissing)
    };
    let engine_color = if props.engine_ready {
        p.success
    } else {
        p.warning
    };
    let version = if props.engine_version.is_empty() {
        t(locale, Key::EngineVersionUnknown)
    } else {
        props.engine_version
    };

    div()
        .w(px(236.))
        .h_full()
        .flex()
        .flex_col()
        .justify_between()
        .bg(p.surface)
        .p_4()
        .gap_6()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_5()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_size(px(17.))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(p.text)
                                .child("Converter Studio"),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(p.text_muted)
                                .child("MDX → PDF · EPUB · Kindle"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .px_3()
                        .child(eyebrow(t(locale, Key::SidebarProject), p))
                        .child(
                            div()
                                .text_size(px(14.))
                                .text_color(p.text)
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .truncate()
                                .child(project_title),
                        ),
                )
                .child(div().flex().flex_col().gap_1().children(slots.nav))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .px_3()
                                .child(eyebrow(t(locale, Key::WelcomeRecent), p)),
                        )
                        .children(slots.recent)
                        .when(props.recent_empty, |el| {
                            el.child(
                                div()
                                    .px_3()
                                    .text_size(px(12.))
                                    .text_color(p.text_faint)
                                    .child(t(locale, Key::WelcomeNoRecent)),
                            )
                        }),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_3()
                        .child(status_dot(engine_color, 6.))
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(p.text_muted)
                                .child(format!("{engine_label} · {version}")),
                        ),
                )
                .child(div().flex().gap_1().child(slots.language)),
        )
        .into_any_element()
}

/// Topbar organism: project identity, transient status, project switch action.
pub fn topbar(
    p: Palette,
    title: &str,
    root: &str,
    status: &str,
    is_error: bool,
    busy_label: Option<&str>,
    change_project: AnyElement,
) -> AnyElement {
    let status_color = if is_error { p.danger } else { p.text_muted };
    let title: SharedString = if title.is_empty() {
        "Converter Studio".into()
    } else {
        title.to_owned().into()
    };
    div()
        .flex()
        .items_center()
        .justify_between()
        .px_6()
        .py_3()
        .bg(p.canvas)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .min_w(px(0.))
                .child(
                    div()
                        .text_size(px(16.))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(p.text)
                        .truncate()
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(p.text_faint)
                        .truncate()
                        .child(root.to_owned()),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .max_w(px(360.))
                        .truncate()
                        .text_size(px(12.))
                        .text_color(status_color)
                        .child(status.to_owned()),
                )
                .when_some(busy_label.map(str::to_owned), |el, label| {
                    el.child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_muted)
                            .child(label),
                    )
                })
                .child(change_project),
        )
        .into_any_element()
}

/// Standard scrollable page surface for non-editor views.
pub fn page_surface(p: Palette, child: AnyElement) -> AnyElement {
    div()
        .id("view-scroll")
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll()
        .bg(p.canvas)
        .p_8()
        .child(div().w_full().max_w(px(1040.)).child(child))
        .into_any_element()
}

/// Two-pane workspace (list + detail/editor) that fills the content area.
pub fn two_pane_workspace(left: AnyElement, right: AnyElement) -> AnyElement {
    div()
        .flex_1()
        .min_h(px(0.))
        .flex()
        .child(left)
        .child(right)
        .into_any_element()
}
