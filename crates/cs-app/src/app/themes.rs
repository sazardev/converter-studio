//! Themes page: app appearance and document themes.

use super::StudioApp;
use crate::theme::{Palette, color};
use crate::ui::atoms::flat_button;
use crate::ui::molecules::{hint_line, page_header, section_heading};
use cs_i18n::{Key, t};
use cs_ui::AppTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, div, px};

impl StudioApp {
    pub(super) fn render_themes(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;
        let active_is_bound = AppTheme::builtin_by_name(&self.theme.name).is_some();

        let app_cards: Vec<AnyElement> = self
            .app_themes
            .iter()
            .map(|theme| {
                let selected = theme.name == self.theme.name;
                let card_palette = Palette::from_theme(theme);
                let name = theme.name.clone();
                let label = theme.label.clone();
                let swatch = div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .rounded(px(card_palette.radius))
                    .bg(card_palette.canvas)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(card_palette.text)
                                    .child(t(locale, Key::ThemesSampleTitle)),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_1()
                                    .rounded(px(card_palette.radius))
                                    .bg(card_palette.accent)
                                    .text_color(card_palette.accent_text)
                                    .text_size(px(10.))
                                    .child("Action"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(card_palette.text_muted)
                            .child(t(locale, Key::ThemesSampleBody)),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(div().h(px(4.)).flex_1().bg(card_palette.accent))
                            .child(div().h(px(4.)).flex_1().bg(card_palette.surface_alt))
                            .child(div().h(px(4.)).flex_1().bg(card_palette.text_faint)),
                    );
                div()
                    .id(SharedString::from(format!("app-theme-{}", theme.name)))
                    .w(px(260.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_2()
                    .rounded(px(p.radius))
                    .bg(if selected { p.selection } else { p.surface })
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .child(swatch)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_1()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                                    .child(label),
                            )
                            .when(selected, |el| {
                                el.child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(p.accent)
                                        .child(t(locale, Key::ThemesActive)),
                                )
                            }),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.select_app_theme(&name, cx)))
                    .into_any_element()
            })
            .collect();

        let engine_cards: Vec<AnyElement> = self
            .engine_themes
            .iter()
            .map(|theme| {
                let selected = self.convert.theme == theme.name;
                let bg = color(&theme.swatch.background);
                let fg = color(&theme.swatch.text);
                let primary = color(&theme.swatch.primary);
                let accent = color(&theme.swatch.accent);
                let name = theme.name.clone();
                div()
                    .id(SharedString::from(format!("engine-theme-{}", theme.name)))
                    .w(px(230.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_2()
                    .rounded(px(p.radius))
                    .bg(if selected { p.selection } else { p.surface })
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .rounded(px(p.radius))
                            .bg(bg)
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child(t(locale, Key::ThemesSampleTitle)),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(fg)
                                    .child(t(locale, Key::ThemesSampleBody)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_1()
                                    .child(div().h(px(3.)).w(px(28.)).bg(primary))
                                    .child(div().h(px(3.)).w(px(14.)).bg(accent)),
                            ),
                    )
                    .child(
                        div()
                            .px_1()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                                            .child(theme.name.clone()),
                                    )
                                    .when(selected, |el| {
                                        el.child(
                                            div()
                                                .text_size(px(10.))
                                                .text_color(p.accent)
                                                .child(t(locale, Key::ThemesActive)),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(p.text_muted)
                                    .child(theme.description.clone()),
                            ),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.convert.theme = name.clone();
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();

        div()
            .flex()
            .flex_col()
            .gap_6()
            .w_full()
            .child(page_header(t(locale, Key::ThemesTitle), None, p))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(section_heading(t(locale, Key::ThemesAppTab), p))
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(flat_button(
                                        "theme-duplicate",
                                        t(locale, Key::ThemesDuplicate),
                                        false,
                                        p,
                                        cx.listener(|this, _, _, cx| {
                                            this.duplicate_active_theme(cx)
                                        }),
                                    ))
                                    .when(!active_is_bound, |el| {
                                        el.child(flat_button(
                                            "theme-delete",
                                            t(locale, Key::CommonDelete),
                                            false,
                                            p,
                                            cx.listener(|this, _, _, cx| {
                                                this.delete_active_custom_theme(cx)
                                            }),
                                        ))
                                    }),
                            ),
                    )
                    .child(hint_line(t(locale, Key::ThemesAppHint), p))
                    .child(div().flex().flex_wrap().gap_3().children(app_cards)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(section_heading(t(locale, Key::ThemesEngineTab), p))
                    .child(hint_line(t(locale, Key::ThemesEngineHint), p))
                    .child(div().flex().flex_wrap().gap_3().children(engine_cards)),
            )
            .into_any_element()
    }
}
