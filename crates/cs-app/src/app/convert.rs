//! Minimal Convert page: compact format toggles, tonal options block, compact
//! outcomes and collapsible engine output.

use super::{FormatToggle, StudioApp, View};
use crate::theme::Palette;
use crate::ui::atoms::{flat_button, flat_input, ghost_button, status_dot, toggle_button};
use crate::ui::molecules::{Tone, notice, page_title, status_pill};
use crate::util::mono_family;
use cs_i18n::{Key, format_duration, t};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, Role, div, px, relative};

impl StudioApp {
    pub(super) fn render_convert(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;

        let format_defs = [
            (
                "fmt-pdf",
                self.convert.pdf,
                t(locale, Key::ConvertFormatPdf),
                FormatToggle::Pdf,
            ),
            (
                "fmt-epub",
                self.convert.epub,
                t(locale, Key::ConvertFormatEpub),
                FormatToggle::Epub,
            ),
            (
                "fmt-kindle",
                self.convert.kindle,
                t(locale, Key::ConvertFormatKindle),
                FormatToggle::Kindle,
            ),
        ];
        let formats_row: Vec<AnyElement> = format_defs
            .into_iter()
            .map(|(id, selected, label, toggle)| {
                div()
                    .id(id)
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py(px(9.))
                    .rounded(px(p.radius + 2.0))
                    .bg(if selected { p.selection } else { p.canvas })
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .role(Role::Button)
                    .aria_label(label)
                    .child(
                        div()
                            .text_size(px(13.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text)
                            .child(label),
                    )
                    .when(selected, |el| el.child(status_dot(p.accent, 6.)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_format(toggle);
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();

        let toggles = div()
            .flex()
            .flex_wrap()
            .items_center()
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

        let options_block = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .p_2()
            .rounded(px(p.radius + 4.0))
            .bg(p.canvas)
            .child(
                div()
                    .id("convert-theme-row")
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .px_2()
                    .py(px(7.))
                    .rounded(px(p.radius))
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .role(Role::Button)
                    .aria_label(t(locale, Key::ConvertTheme))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(p.text_muted)
                            .child(t(locale, Key::ConvertTheme)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .child(self.convert.theme.clone()),
                            )
                            .child(
                                Icon::new(IconName::ChevronRight)
                                    .size(px(13.))
                                    .text_color(p.text_faint),
                            ),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        window.blur(cx);
                        this.set_view(View::Themes, cx);
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_2()
                    .py(px(4.))
                    .child(
                        div()
                            .w(px(96.))
                            .flex_shrink_0()
                            .text_size(px(13.))
                            .text_color(p.text_muted)
                            .child(t(locale, Key::ConvertOutput)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .max_w(px(360.))
                            .child(flat_input(&self.output_input, p)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .px_2()
                    .py(px(6.))
                    .child(toggles)
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.text_faint)
                            .child(t(locale, Key::ConvertTrustShort)),
                    ),
            );

        let outcomes: Vec<AnyElement> = self
            .convert
            .outcomes
            .iter()
            .map(|outcome| {
                let color = if outcome.ok { p.success } else { p.danger };
                let path = outcome.path.clone();
                let warnings: Vec<AnyElement> = outcome
                    .warnings
                    .iter()
                    .map(|w| {
                        div()
                            .text_size(px(11.5))
                            .text_color(p.warning)
                            .child(w.clone())
                            .into_any_element()
                    })
                    .collect();
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_3()
                    .rounded(px(p.radius + 2.0))
                    .bg(p.canvas)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(status_pill(outcome.format.to_uppercase(), color, p))
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(p.text_faint)
                                            .child(format_duration(locale, outcome.duration_ms)),
                                    ),
                            )
                            .when(outcome.ok, |el| {
                                el.child(ghost_button(
                                    "open-outcome",
                                    t(locale, Key::HistoryReopen),
                                    p,
                                    cx.listener(move |this, _, _, cx| {
                                        this.open_artifact(&path, cx);
                                    }),
                                ))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.text_faint)
                            .truncate()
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
                        .line_height(relative(1.5))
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
            .flex_wrap()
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
                        .text_size(px(12.5))
                        .text_color(p.text_muted)
                        .child(self.convert.status.clone()),
                )
            });

        let logs_block: Option<AnyElement> = if logs.is_empty() {
            None
        } else {
            let open = self.convert.logs_open;
            Some(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .id("convert-logs-toggle")
                            .flex()
                            .items_center()
                            .gap_1()
                            .px_1()
                            .py(px(4.))
                            .rounded(px(p.radius))
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.hover))
                            .role(Role::Button)
                            .aria_label(t(locale, Key::ConvertLogs))
                            .child(
                                Icon::new(if open {
                                    IconName::ChevronDown
                                } else {
                                    IconName::ChevronRight
                                })
                                .size(px(13.))
                                .text_color(p.text_faint),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(p.text_muted)
                                    .child(t(locale, Key::ConvertLogs)),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.convert.logs_open = !this.convert.logs_open;
                                cx.notify();
                            })),
                    )
                    .when(open, |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(1.))
                                .p_3()
                                .rounded(px(p.radius + 2.0))
                                .bg(p.field)
                                .font_family(mono_family())
                                .children(logs),
                        )
                    })
                    .into_any_element(),
            )
        };

        div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .w_full()
            .child(page_title(t(locale, Key::ConvertTitle), p))
            .child(div().flex().gap_2().w_full().children(formats_row))
            .child(options_block)
            .child(status_row)
            .when_some(self.convert.error.clone(), |el, error| {
                el.child(notice(error, Tone::Danger, p))
            })
            .when(!outcomes.is_empty(), |el| {
                el.child(div().flex().flex_col().gap_2().children(outcomes))
            })
            .when_some(logs_block, |el, block| el.child(block))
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
