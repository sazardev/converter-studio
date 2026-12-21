//! Minimal workspace start: recent notebooks plus Open/New/Import actions that
//! launch the custom file explorer in the matching mode.

use super::StudioApp;
use super::explorer::ExplorerMode;
use crate::theme::Palette;
use crate::ui::atoms::{eyebrow, flat_button, icon_tile, segment_button};
use crate::ui::molecules::{Tone, notice};
use cs_i18n::{Key, Locale, t, t_args};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, Role, div, px};

impl StudioApp {
    pub(super) fn render_welcome(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;

        let banner: Option<AnyElement> = if let Some(error) = &self.error {
            Some(notice(error.clone(), Tone::Danger, p))
        } else if !self.engine_info.available {
            Some(notice(
                t(locale, Key::WelcomeEngineMissing),
                Tone::Warning,
                p,
            ))
        } else {
            None
        };

        let recent_rows: Vec<AnyElement> = self
            .settings
            .recent_projects
            .iter()
            .take(5)
            .enumerate()
            .map(|(idx, path)| {
                let full = path.to_string_lossy().into_owned();
                let label = path
                    .file_name()
                    .map_or_else(|| full.clone(), |n| n.to_string_lossy().into_owned());
                let aria = full.clone();
                let root = path.clone();
                div()
                    .id(format!("welcome-recent-{idx}"))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py(px(6.))
                    .rounded(px(p.radius))
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .role(Role::Button)
                    .aria_label(aria)
                    .child(
                        Icon::new(IconName::FolderOpen)
                            .size(px(15.))
                            .text_color(p.text_faint),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .truncate()
                                    .child(label),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(p.text_faint)
                                    .truncate()
                                    .child(full),
                            ),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_project(root.clone(), window, cx);
                    }))
                    .into_any_element()
            })
            .collect();

        let language_switcher = div()
            .flex()
            .items_center()
            .gap(px(1.))
            .bg(p.field)
            .rounded(px(p.radius))
            .p(px(2.))
            .child(segment_button(
                "welcome-lang-en",
                "EN",
                locale == Locale::En,
                p,
                cx.listener(|this, _, window, cx| this.set_language(Locale::En, window, cx)),
            ))
            .child(segment_button(
                "welcome-lang-es",
                "ES",
                locale == Locale::Es,
                p,
                cx.listener(|this, _, window, cx| this.set_language(Locale::Es, window, cx)),
            ));

        let body = div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_tile(
                        IconName::NotebookText,
                        32.,
                        p.selection,
                        p.accent,
                    ))
                    .child(
                        div()
                            .text_size(px(21.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text)
                            .child(t(locale, Key::AppName)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .flex_wrap()
                    .child(flat_button(
                        "welcome-open-action",
                        t(locale, Key::WelcomeOpenProject),
                        true,
                        p,
                        cx.listener(|this, _, window, cx| {
                            this.open_explorer(ExplorerMode::Open, window, cx);
                        }),
                    ))
                    .child(flat_button(
                        "welcome-new-action",
                        t(locale, Key::WelcomeNewProject),
                        false,
                        p,
                        cx.listener(|this, _, window, cx| {
                            this.open_explorer(ExplorerMode::New, window, cx);
                        }),
                    ))
                    .child(flat_button(
                        "welcome-import-action",
                        t(locale, Key::WelcomeImportProject),
                        false,
                        p,
                        cx.listener(|this, _, window, cx| {
                            this.open_explorer(ExplorerMode::Import, window, cx);
                        }),
                    )),
            )
            .when(!recent_rows.is_empty(), |el| {
                el.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .px_2()
                                .child(eyebrow(t(locale, Key::WelcomeRecent), p)),
                        )
                        .children(recent_rows),
                )
            })
            .when_some(banner, |el, banner| el.child(banner));

        div()
            .size_full()
            .bg(p.surface)
            .text_color(p.text)
            .flex()
            .flex_col()
            .child(
                div()
                    .id("welcome-scroll")
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .px(px(24.))
                    .py(px(28.))
                    .child(
                        div()
                            .w_full()
                            .max_w(px(480.))
                            .flex()
                            .flex_col()
                            .gap_5()
                            .child(body),
                    ),
            )
            .child(
                div()
                    .px(px(24.))
                    .py(px(10.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.text_faint)
                            .child(t_args(
                                locale,
                                Key::SettingsVersion,
                                &[("version", env!("CARGO_PKG_VERSION"))],
                            )),
                    )
                    .child(language_switcher),
            )
            .into_any_element()
    }
}
