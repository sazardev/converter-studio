//! Convert page: formats, theme, options, run progress and results.

use super::{FormatToggle, StudioApp};
use crate::theme::Palette;
use crate::ui::atoms::{flat_button, flat_input, toggle_button};
use crate::ui::molecules::{
    Tone, form_field, hint_line, notice, page_header, selectable_format_card, theme_chip,
};
use cs_i18n::{Key, format_duration, t};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

impl StudioApp {
    pub(super) fn render_convert(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;

        let formats_row = div()
            .flex()
            .gap_3()
            .w_full()
            .child(selectable_format_card(
                "fmt-pdf",
                self.convert.pdf,
                t(locale, Key::ConvertFormatPdf),
                t(locale, Key::ConvertFormatPdfHint),
                p,
                cx.listener(|this, _, _, cx| {
                    this.toggle_format(FormatToggle::Pdf);
                    cx.notify();
                }),
            ))
            .child(selectable_format_card(
                "fmt-epub",
                self.convert.epub,
                t(locale, Key::ConvertFormatEpub),
                t(locale, Key::ConvertFormatEpubHint),
                p,
                cx.listener(|this, _, _, cx| {
                    this.toggle_format(FormatToggle::Epub);
                    cx.notify();
                }),
            ))
            .child(selectable_format_card(
                "fmt-kindle",
                self.convert.kindle,
                t(locale, Key::ConvertFormatKindle),
                t(locale, Key::ConvertFormatKindleHint),
                p,
                cx.listener(|this, _, _, cx| {
                    this.toggle_format(FormatToggle::Kindle);
                    cx.notify();
                }),
            ));

        let theme_chips: Vec<AnyElement> = self
            .engine_themes
            .iter()
            .map(|theme| {
                let name = theme.name.clone();
                theme_chip(
                    format!("theme-chip-{}", theme.name),
                    theme.name.clone(),
                    self.convert.theme == theme.name,
                    p,
                    cx.listener(move |this, _, _, cx| {
                        this.convert.theme = name.clone();
                        cx.notify();
                    }),
                )
            })
            .collect();

        let custom_chips: Vec<AnyElement> = self
            .engine_custom_themes
            .iter()
            .map(|theme| {
                let name = theme.name.clone();
                theme_chip(
                    format!("custom-chip-{}", theme.name),
                    theme.name.clone(),
                    self.convert.theme == theme.name,
                    p,
                    cx.listener(move |this, _, _, cx| {
                        this.convert.theme = name.clone();
                        cx.notify();
                    }),
                )
            })
            .collect();

        let toggles = div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(toggle_button(
                "toggle-fast",
                t(locale, Key::ConvertPresetFast),
                self.convert.fast,
                p,
                cx.listener(|this, _, _, cx| {
                    this.convert.fast = !this.convert.fast;
                    cx.notify();
                }),
            ))
            .when(self.convert.kindle, |el| {
                el.child(toggle_button(
                    "toggle-azw3",
                    "AZW3",
                    self.convert.kindle_azw3,
                    p,
                    cx.listener(|this, _, _, cx| {
                        this.convert.kindle_azw3 = !this.convert.kindle_azw3;
                        cx.notify();
                    }),
                ))
            })
            .child(toggle_button(
                "toggle-network-fonts",
                t(locale, Key::ConvertAllowNetworkFonts),
                self.convert.allow_network_fonts,
                p,
                cx.listener(|this, _, _, cx| {
                    this.convert.allow_network_fonts = !this.convert.allow_network_fonts;
                    cx.notify();
                }),
            ));

        let outcomes: Vec<AnyElement> = self
            .convert
            .outcomes
            .iter()
            .map(|outcome| {
                let (color, title) = if outcome.ok {
                    (p.success, t(locale, Key::ConvertSuccess))
                } else {
                    (p.danger, t(locale, Key::ConvertFailed))
                };
                let path = outcome.path.clone();
                let warnings: Vec<AnyElement> = outcome
                    .warnings
                    .iter()
                    .map(|w| {
                        div()
                            .text_size(px(11.))
                            .text_color(p.warning)
                            .child(w.clone())
                            .into_any_element()
                    })
                    .collect();
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .rounded(px(p.radius))
                    .bg(p.surface)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                            .text_color(color)
                                            .child(format!(
                                                "{} · {}",
                                                outcome.format.to_uppercase(),
                                                title
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(p.text_faint)
                                            .child(format_duration(locale, outcome.duration_ms)),
                                    ),
                            )
                            .when(outcome.ok, |el| {
                                el.child(flat_button(
                                    "open-outcome",
                                    t(locale, Key::HistoryReopen),
                                    false,
                                    p,
                                    cx.listener(move |this, _, _, cx| {
                                        this.open_artifact(&path, cx);
                                    }),
                                ))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(p.text_muted)
                            .child(outcome.path.clone()),
                    )
                    .when_some(outcome.error.clone(), |el, error| {
                        el.child(div().text_size(px(12.)).text_color(p.danger).child(error))
                    })
                    .children(warnings)
                    .into_any_element()
            })
            .collect();

        let logs: Vec<AnyElement> = {
            let skip = self.convert.logs.len().saturating_sub(80);
            self.convert
                .logs
                .iter()
                .skip(skip)
                .map(|line| {
                    div()
                        .text_size(px(11.))
                        .text_color(p.text_muted)
                        .child(line.clone())
                        .into_any_element()
                })
                .collect()
        };

        let status_row = div()
            .flex()
            .items_center()
            .gap_3()
            .child(flat_button(
                "convert-run",
                if self.convert.running {
                    t(locale, Key::ConvertRunning)
                } else {
                    t(locale, Key::ConvertRun)
                },
                true,
                p,
                cx.listener(|this, _, _, cx| this.start_convert(cx)),
            ))
            .when(self.convert.running, |el| {
                el.child(flat_button(
                    "convert-cancel",
                    t(locale, Key::ConvertCancel),
                    false,
                    p,
                    cx.listener(|this, _, _, cx| this.cancel_convert(cx)),
                ))
            })
            .when(!self.convert.status.is_empty(), |el| {
                el.child(
                    div()
                        .text_size(px(12.))
                        .text_color(p.text_muted)
                        .child(self.convert.status.clone()),
                )
            });

        div()
            .flex()
            .flex_col()
            .gap_6()
            .w_full()
            .child(page_header(
                t(locale, Key::ConvertTitle),
                Some(t(locale, Key::ConvertSubtitle).to_owned().into()),
                p,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_faint)
                            .child(t(locale, Key::ConvertFormats)),
                    )
                    .child(formats_row),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .p_5()
                    .rounded(px(p.radius))
                    .bg(p.surface)
                    .child(form_field(
                        t(locale, Key::ConvertTheme),
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .children(theme_chips)
                            .when(!custom_chips.is_empty(), |el| {
                                el.child(div().flex().flex_wrap().gap_2().children(custom_chips))
                            }),
                        None,
                        p,
                    ))
                    .child(form_field(
                        t(locale, Key::ConvertOutput),
                        div().w(px(360.)).child(flat_input(&self.output_input, p)),
                        None,
                        p,
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(p.text_faint)
                                    .child(t(locale, Key::ConvertAdvanced)),
                            )
                            .child(toggles)
                            .child(hint_line(
                                format!(
                                    "{} — {}",
                                    t(locale, Key::ConvertPresetFast),
                                    t(locale, Key::ConvertFastHint)
                                ),
                                p,
                            ))
                            .child(hint_line(
                                format!(
                                    "{} — {}",
                                    t(locale, Key::ConvertAllowNetworkFonts),
                                    t(locale, Key::ConvertAllowNetworkFontsHint)
                                ),
                                p,
                            )),
                    )
                    .child(notice(t(locale, Key::ConvertTrustHint), Tone::Warning, p)),
            )
            .child(status_row)
            .when_some(self.convert.error.clone(), |el, error| {
                el.child(notice(error, Tone::Danger, p))
            })
            .when(!outcomes.is_empty(), |el| {
                el.child(div().flex().flex_col().gap_3().children(outcomes))
            })
            .when(!logs.is_empty(), |el| {
                el.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_4()
                        .rounded(px(p.radius))
                        .bg(p.surface_alt)
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(p.text_faint)
                                .child(t(locale, Key::ConvertLogs)),
                        )
                        .children(logs),
                )
            })
            .into_any_element()
    }

    pub(super) fn toggle_format(&mut self, toggle: FormatToggle) {
        match toggle {
            FormatToggle::Pdf => self.convert.pdf = !self.convert.pdf,
            FormatToggle::Epub => self.convert.epub = !self.convert.epub,
            FormatToggle::Kindle => self.convert.kindle = !self.convert.kindle,
        }
    }
}
