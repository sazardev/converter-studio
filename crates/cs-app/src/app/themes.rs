//! Minimal document themes gallery (app appearance lives in Settings › Appearance).

use super::StudioApp;
use crate::theme::{Palette, color};
use crate::ui::atoms::status_dot;
use crate::ui::molecules::page_title;
use cs_i18n::{Key, t};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, Role, SharedString, div, px};

impl StudioApp {
    pub(super) fn render_themes(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;

        let cards: Vec<AnyElement> = self
            .engine_themes
            .iter()
            .map(|theme| {
                let selected = self.convert.theme == theme.name;
                let bg = color(&theme.swatch.background);
                let fg = color(&theme.swatch.text);
                let primary = color(&theme.swatch.primary);
                let accent = color(&theme.swatch.accent);
                let name = theme.name.clone();
                let display_name = theme.name.clone();
                div()
                    .id(SharedString::from(format!("engine-theme-{}", theme.name)))
                    .w(px(190.))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p(px(6.))
                    .rounded(px(p.radius + 2.0))
                    .bg(if selected { p.selection } else { p.canvas })
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .role(Role::Button)
                    .aria_label(display_name.clone())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_3()
                            .rounded(px(6.))
                            .bg(bg)
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .truncate()
                                    .child(t(locale, Key::ThemesSampleTitle)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap(px(4.))
                                    .child(div().h(px(4.)).w(px(32.)).bg(primary))
                                    .child(div().h(px(4.)).w(px(16.)).bg(accent)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px(px(4.))
                            .pb_1()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .truncate()
                                    .child(display_name),
                            )
                            .when(selected, |el| el.child(status_dot(p.accent, 6.))),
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
            .gap_4()
            .w_full()
            .child(page_title(t(locale, Key::ThemesTitle), p))
            .child(div().flex().flex_wrap().gap_2().children(cards))
            .into_any_element()
    }
}
