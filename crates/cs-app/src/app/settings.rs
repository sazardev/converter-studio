//! Settings screen with dedicated sub-pages and its own compact navigation.

use super::{SettingToggle, SettingsPage, StudioApp};
use crate::theme::Palette;
use crate::ui::atoms::{
    eyebrow, flat_button, flat_input, ghost_button, icon_tile, segment_button, status_dot, switch,
};
use crate::ui::molecules::{form_field, page_title, setting_row};
use cs_i18n::{Key, Locale, t, t_args};
use cs_ui::AppTheme;
use gpui_kit::assets::IconName;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, Role, SharedString, div, px, relative};

impl StudioApp {
    pub(super) fn render_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;
        let current = self.settings_page;

        let nav_items: Vec<AnyElement> = SettingsPage::ALL
            .into_iter()
            .map(|page| {
                let active = page == current;
                let (bg, fg) = if active {
                    (p.selection, p.text)
                } else {
                    (p.surface, p.text_muted)
                };
                let hover_bg = if active { p.selection } else { p.hover };
                div()
                    .id(page.id())
                    .flex()
                    .items_center()
                    .px_2()
                    .py(px(5.))
                    .rounded(px(p.radius))
                    .bg(bg)
                    .text_color(fg)
                    .text_size(px(13.))
                    .font_weight(if active {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .role(Role::Button)
                    .aria_label(t(locale, page.key()))
                    .child(t(locale, page.key()))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_settings_page(page, window, cx);
                    }))
                    .into_any_element()
            })
            .collect();

        div()
            .flex()
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .bg(p.surface)
            .child(
                div()
                    .w(px(200.))
                    .flex_shrink_0()
                    .pt(px(44.))
                    .pl(px(28.))
                    .pr(px(10.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .px_2()
                            .pb_2()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text_faint)
                            .child(t(locale, Key::NavSettings)),
                    )
                    .children(nav_items),
            )
            .child(
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .min_w(px(0.))
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w_full()
                            .max_w(px(660.))
                            .pt(px(46.))
                            .pl(px(18.))
                            .pr(px(32.))
                            .pb(px(56.))
                            .flex()
                            .flex_col()
                            .gap(px(18.))
                            .child(page_title(t(locale, current.key()), p))
                            .child(self.render_settings_page(current, p, locale, cx)),
                    ),
            )
            .into_any_element()
    }

    fn render_settings_page(
        &self,
        page: SettingsPage,
        p: Palette,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        match page {
            SettingsPage::General => {
                let language = div()
                    .flex()
                    .items_center()
                    .gap(px(1.))
                    .bg(p.field)
                    .rounded(px(p.radius))
                    .p(px(2.))
                    .child(segment_button(
                        "settings-en",
                        Locale::En.native_name(),
                        locale == Locale::En,
                        p,
                        cx.listener(|this, _, window, cx| {
                            this.set_language(Locale::En, window, cx);
                        }),
                    ))
                    .child(segment_button(
                        "settings-es",
                        Locale::Es.native_name(),
                        locale == Locale::Es,
                        p,
                        cx.listener(|this, _, window, cx| {
                            this.set_language(Locale::Es, window, cx);
                        }),
                    ));
                settings_group(
                    p,
                    vec![setting_row(
                        t(locale, Key::SettingsLanguage),
                        None,
                        language,
                        p,
                    )],
                )
            },
            SettingsPage::Appearance => self.render_settings_appearance(p, locale, cx),
            SettingsPage::Editor => {
                let font_size = self.settings.editor_font_size;
                let font_control = div()
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .child(ghost_button(
                        "settings-font-smaller",
                        "A-",
                        p,
                        cx.listener(|this, _, _, cx| this.adjust_editor_font(-1, cx)),
                    ))
                    .child(
                        div()
                            .w(px(28.))
                            .text_center()
                            .text_size(px(13.))
                            .text_color(p.text_muted)
                            .child(font_size.to_string()),
                    )
                    .child(ghost_button(
                        "settings-font-larger",
                        "A+",
                        p,
                        cx.listener(|this, _, _, cx| this.adjust_editor_font(1, cx)),
                    ));
                settings_group(
                    p,
                    vec![
                        setting_row(
                            t(locale, Key::SettingsAutosave),
                            None,
                            switch(
                                "toggle-autosave",
                                self.settings.autosave,
                                t(locale, Key::SettingsAutosave),
                                p,
                                cx.listener(|this, _, window, cx| {
                                    this.toggle_setting(SettingToggle::Autosave, window, cx);
                                }),
                            ),
                            p,
                        ),
                        setting_row(t(locale, Key::SettingsEditorSize), None, font_control, p),
                    ],
                )
            },
            SettingsPage::Engine => self.render_settings_engine(p, locale, cx),
            SettingsPage::History => {
                let retention_buttons: Vec<AnyElement> = [10_u32, 30, 100]
                    .into_iter()
                    .map(|n| {
                        segment_button(
                            format!("retention-{n}"),
                            n.to_string(),
                            self.settings.history_max_versions == n,
                            p,
                            cx.listener(move |this, _, _, cx| this.set_retention(n, cx)),
                        )
                    })
                    .collect();
                settings_group(
                    p,
                    vec![setting_row(
                        t(locale, Key::SettingsRetentionMaxVersions),
                        None,
                        div()
                            .flex()
                            .items_center()
                            .gap(px(1.))
                            .bg(p.field)
                            .rounded(px(p.radius))
                            .p(px(2.))
                            .children(retention_buttons),
                        p,
                    )],
                )
            },
            SettingsPage::About => {
                let engine = if self.engine_info.available {
                    format!("{} · {}", self.engine_info.version, self.engine_info.path)
                } else {
                    t(locale, Key::SidebarEngineMissing).to_owned()
                };
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .rounded(px(p.radius + 4.0))
                    .bg(p.canvas)
                    .child(div().text_size(px(13.)).text_color(p.text).child(t_args(
                        locale,
                        Key::SettingsVersion,
                        &[("version", env!("CARGO_PKG_VERSION"))],
                    )))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_faint)
                            .child(engine),
                    )
                    .into_any_element()
            },
        }
    }

    fn render_settings_appearance(
        &self,
        p: Palette,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let active_is_bound = AppTheme::is_reserved_name(&self.theme.name);
        let cards: Vec<AnyElement> = self
            .app_themes
            .iter()
            .map(|theme| {
                let selected = theme.name == self.theme.name;
                let cp = Palette::from_theme(theme);
                let name = theme.name.clone();
                let label = theme.label.clone();
                let omarchy_status: Option<(bool, String)> = (theme.name
                    == cs_ui::omarchy::OMARCHY_THEME_NAME)
                    .then(|| match self.omarchy_info.as_ref() {
                        Some(info) if info.detected => {
                            let mode = if info.dark {
                                t(locale, Key::SettingsOmarchyDark)
                            } else {
                                t(locale, Key::SettingsOmarchyLight)
                            };
                            (
                                true,
                                t_args(
                                    locale,
                                    Key::SettingsOmarchyDetected,
                                    &[("name", &info.name), ("mode", mode)],
                                ),
                            )
                        },
                        _ => (false, t(locale, Key::SettingsOmarchyMissing).to_owned()),
                    });
                let swatch = div()
                    .w_full()
                    .h(px(88.))
                    .flex()
                    .rounded(px(6.))
                    .overflow_hidden()
                    .bg(cp.surface)
                    .child(
                        div()
                            .w(px(32.))
                            .h_full()
                            .bg(cp.canvas)
                            .p(px(7.))
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(div().size(px(10.)).rounded(px(3.)).bg(cp.accent))
                            .child(div().w(px(18.)).h(px(3.)).rounded(px(1.5)).bg(cp.selection))
                            .child(div().w(px(14.)).h(px(3.)).rounded(px(1.5)).bg(cp.selection))
                            .child(div().w(px(16.)).h(px(3.)).rounded(px(1.5)).bg(cp.selection)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .p(px(8.))
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(cp.text)
                                    .truncate()
                                    .child(t(locale, Key::ThemesSampleTitle)),
                            )
                            .child(
                                div()
                                    .text_size(px(9.))
                                    .line_height(relative(1.4))
                                    .text_color(cp.text_muted)
                                    .child(t(locale, Key::ThemesSampleBody)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap(px(3.))
                                    .pt(px(1.))
                                    .child(div().h(px(8.)).w(px(26.)).rounded(px(3.)).bg(cp.accent))
                                    .child(
                                        div().h(px(8.)).w(px(16.)).rounded(px(3.)).bg(cp.selection),
                                    ),
                            ),
                    );
                div()
                    .id(SharedString::from(format!("app-theme-{}", theme.name)))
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
                    .aria_label(label.clone())
                    .child(swatch)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px(px(4.))
                            .when(omarchy_status.is_none(), |el| el.pb_1())
                            .child(
                                div()
                                    .min_w(px(0.))
                                    .truncate()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .child(label),
                            )
                            .when(selected, |el| el.child(status_dot(p.accent, 6.))),
                    )
                    .when_some(omarchy_status, |el, (detected, text)| {
                        el.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(5.))
                                .px(px(4.))
                                .pb_1()
                                .min_w(px(0.))
                                .child(status_dot(if detected { p.accent } else { p.warning }, 5.))
                                .child(
                                    div()
                                        .min_w(px(0.))
                                        .truncate()
                                        .text_size(px(10.5))
                                        .text_color(p.text_muted)
                                        .child(text),
                                ),
                        )
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_app_theme(&name, cx);
                    }))
                    .into_any_element()
            })
            .collect();

        let omarchy_panel: Option<AnyElement> =
            (self.theme.name == cs_ui::omarchy::OMARCHY_THEME_NAME).then(|| {
                let info = self.omarchy_info.as_ref();
                let detail = match info {
                    Some(info) if info.detected => {
                        let mode = if info.dark {
                            t(locale, Key::SettingsOmarchyDark)
                        } else {
                            t(locale, Key::SettingsOmarchyLight)
                        };
                        format!(
                            "{} · {}",
                            t_args(
                                locale,
                                Key::SettingsOmarchyDetected,
                                &[("name", &info.name), ("mode", mode)],
                            ),
                            info.path
                        )
                    },
                    _ => t(locale, Key::SettingsOmarchyMissing).to_owned(),
                };
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .p_3()
                    .rounded(px(p.radius + 4.0))
                    .bg(p.canvas)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .min_w(px(0.))
                            .child(icon_tile(IconName::Sparkles, 26., p.surface, p.accent))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .min_w(px(0.))
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(p.text)
                                            .child(t(locale, Key::SettingsOmarchyInherit)),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(p.text_muted)
                                            .truncate()
                                            .child(detail),
                                    ),
                            ),
                    )
                    .child(ghost_button(
                        "omarchy-reload",
                        t(locale, Key::SettingsOmarchyReload),
                        p,
                        cx.listener(|this, _, _, cx| this.reload_omarchy(cx)),
                    ))
                    .into_any_element()
            });

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .w_full()
                    .max_w(px(586.))
                    .child(eyebrow(t(locale, Key::SettingsAppTheme), p))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(ghost_button(
                                "theme-duplicate",
                                t(locale, Key::ThemesDuplicate),
                                p,
                                cx.listener(|this, _, _, cx| this.duplicate_active_theme(cx)),
                            ))
                            .when(!active_is_bound, |el| {
                                el.child(ghost_button(
                                    "theme-delete",
                                    t(locale, Key::CommonDelete),
                                    p,
                                    cx.listener(|this, _, _, cx| {
                                        this.delete_active_custom_theme(cx);
                                    }),
                                ))
                            }),
                    ),
            )
            .child(div().flex().flex_wrap().gap_2().children(cards))
            .when_some(omarchy_panel, |el, panel| el.child(panel))
            .into_any_element()
    }

    fn render_settings_engine(
        &self,
        p: Palette,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let status_text = if self.engine_info.available {
            format!("{} · {}", self.engine_info.version, self.engine_info.path)
        } else {
            self.engine_info
                .error
                .clone()
                .unwrap_or_else(|| t(locale, Key::SidebarEngineMissing).to_owned())
        };
        let status_color = if self.engine_info.available {
            p.success
        } else {
            p.warning
        };
        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .rounded(px(p.radius + 4.0))
            .bg(p.canvas)
            .child(form_field(
                t(locale, Key::SettingsEnginePath),
                flat_input(&self.engine_path_input, p),
                None,
                p,
            ))
            .child(form_field(
                t(locale, Key::SettingsChromePath),
                flat_input(&self.chrome_path_input, p),
                None,
                p,
            ))
            .child(form_field(
                t(locale, Key::SettingsCalibrePath),
                flat_input(&self.calibre_path_input, p),
                None,
                p,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .flex_wrap()
                    .child(flat_button(
                        "settings-save-paths",
                        t(locale, Key::CommonSave),
                        true,
                        p,
                        cx.listener(|this, _, _, cx| this.save_tool_paths(cx)),
                    ))
                    .child(flat_button(
                        "settings-redetect",
                        t(locale, Key::CommonRefresh),
                        false,
                        p,
                        cx.listener(|this, _, _, cx| this.apply_engine_path(cx)),
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(180.))
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(status_dot(status_color, 6.))
                            .child(
                                div()
                                    .min_w(px(0.))
                                    .truncate()
                                    .text_size(px(11.5))
                                    .text_color(p.text_faint)
                                    .child(status_text),
                            ),
                    ),
            )
            .into_any_element()
    }
}

fn settings_group(p: Palette, children: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .p_2()
        .rounded(px(p.radius + 4.0))
        .bg(p.canvas)
        .children(children)
        .into_any_element()
}
