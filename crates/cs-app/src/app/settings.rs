//! Settings page: language, editor prefs, retention, engine and tool paths.

use super::{SettingToggle, StudioApp};
use crate::theme::Palette;
use crate::ui::atoms::{flat_button, flat_input, toggle_button};
use crate::ui::molecules::{
    form_field, hint_line, page_header, section_heading, toggle_setting_row,
};
use cs_i18n::{Key, Locale, t, t_args};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

impl StudioApp {
    pub(super) fn render_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;

        let editor_section = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(section_heading(t(locale, Key::SettingsEditor), p))
            .child(toggle_setting_row(
                "toggle-autosave",
                t(locale, Key::SettingsAutosave),
                self.settings.autosave,
                "ON",
                "OFF",
                p,
                cx.listener(|this, _, _, cx| this.toggle_setting(SettingToggle::Autosave, cx)),
            ))
            .child(toggle_setting_row(
                "toggle-wrap",
                t(locale, Key::SettingsWordWrap),
                self.settings.word_wrap,
                "ON",
                "OFF",
                p,
                cx.listener(|this, _, _, cx| this.toggle_setting(SettingToggle::WordWrap, cx)),
            ))
            .child(toggle_setting_row(
                "toggle-line-numbers",
                t(locale, Key::SettingsLineNumbers),
                self.settings.line_numbers,
                "ON",
                "OFF",
                p,
                cx.listener(|this, _, _, cx| {
                    this.toggle_setting(SettingToggle::LineNumbers, cx);
                }),
            ))
            .child(toggle_setting_row(
                "toggle-folding",
                t(locale, Key::SettingsFolding),
                self.settings.folding,
                "ON",
                "OFF",
                p,
                cx.listener(|this, _, _, cx| this.toggle_setting(SettingToggle::Folding, cx)),
            ))
            .child(hint_line(t(locale, Key::SettingsAutosaveHint), p));

        let retention_buttons: Vec<AnyElement> = [10_u32, 30, 100]
            .into_iter()
            .map(|n| {
                toggle_button(
                    format!("retention-{n}"),
                    n.to_string(),
                    self.settings.history_max_versions == n,
                    p,
                    cx.listener(move |this, _, _, cx| this.set_retention(n, cx)),
                )
            })
            .collect();

        let engine_status = if self.engine_info.available {
            format!("{} ({})", self.engine_info.version, self.engine_info.path)
        } else {
            self.engine_info
                .error
                .clone()
                .unwrap_or_else(|| t(locale, Key::SidebarEngineMissing).to_owned())
        };

        div()
            .flex()
            .flex_col()
            .gap_6()
            .w_full()
            .child(page_header(t(locale, Key::SettingsTitle), None, p))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(section_heading(t(locale, Key::SettingsGeneral), p))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .child(t(locale, Key::SettingsLanguage)),
                            )
                            .child(toggle_button(
                                "settings-en",
                                "English",
                                locale == Locale::En,
                                p,
                                cx.listener(|this, _, window, cx| {
                                    this.set_language(Locale::En, window, cx)
                                }),
                            ))
                            .child(toggle_button(
                                "settings-es",
                                "Español",
                                locale == Locale::Es,
                                p,
                                cx.listener(|this, _, window, cx| {
                                    this.set_language(Locale::Es, window, cx)
                                }),
                            )),
                    )
                    .child(hint_line(t(locale, Key::SettingsLanguageHint), p)),
            )
            .child(editor_section)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(section_heading(t(locale, Key::SettingsRetention), p))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(p.text_muted)
                                    .child(t(locale, Key::SettingsRetentionMaxVersions)),
                            )
                            .children(retention_buttons),
                    )
                    .child(hint_line(t(locale, Key::SettingsRetentionHint), p)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(section_heading(t(locale, Key::SettingsEngine), p))
                    .child(form_field(
                        t(locale, Key::SettingsEnginePath),
                        flat_input(&self.engine_path_input, p),
                        Some(t(locale, Key::SettingsEnginePathHint).to_owned().into()),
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
                    .child(hint_line(t(locale, Key::SettingsPathsHint), p))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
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
                            .child(div().text_size(px(12.)).text_color(p.text_muted).child(
                                format!(
                                    "{}: {}",
                                    t(locale, Key::SettingsEngineStatus),
                                    engine_status
                                ),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(section_heading(t(locale, Key::SettingsAbout), p))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_muted)
                            .child(t_args(
                                locale,
                                Key::SettingsVersion,
                                &[("version", env!("CARGO_PKG_VERSION"))],
                            )),
                    ),
            )
            .into_any_element()
    }
}
