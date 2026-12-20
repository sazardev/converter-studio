//! Welcome page: open or create a project.

use std::path::PathBuf;

use super::StudioApp;
use crate::theme::Palette;
use crate::ui::atoms::{flat_button, flat_input, toggle_button};
use crate::ui::molecules::{Tone, form_field, notice};
use cs_engine::CancelFlag;
use cs_i18n::{Key, Locale, t, t_args};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

impl StudioApp {
    pub(super) fn render_welcome(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;

        let recent_rows: Vec<AnyElement> = self
            .settings
            .recent_projects
            .iter()
            .take(6)
            .enumerate()
            .map(|(idx, path)| {
                let label = path.to_string_lossy().into_owned();
                let root = path.clone();
                div()
                    .id(format!("welcome-recent-{idx}"))
                    .px_3()
                    .py_2()
                    .rounded(px(p.radius))
                    .cursor_pointer()
                    .text_size(px(13.))
                    .text_color(p.text_muted)
                    .hover(move |s| s.bg(p.hover))
                    .truncate()
                    .child(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_project(root.clone(), window, cx);
                    }))
                    .into_any_element()
            })
            .collect();
        let recent_empty = recent_rows.is_empty();

        let banner = if let Some(error) = &self.error {
            Some(notice(error.clone(), Tone::Danger, p))
        } else if !self.engine_info.available {
            Some(notice(
                format!(
                    "{} — {}",
                    t(locale, Key::WelcomeEngineMissing),
                    t(locale, Key::WelcomeEngineMissingHint)
                ),
                Tone::Warning,
                p,
            ))
        } else {
            None
        };

        let open_card = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap_3()
            .bg(p.surface)
            .rounded(px(p.radius))
            .p_5()
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .child(t(locale, Key::WelcomeOpenProject)),
            )
            .child(form_field(
                t(locale, Key::WelcomeProjectPath),
                flat_input(&self.path_input, p),
                None,
                p,
            ))
            .child(flat_button(
                "open-project-btn",
                t(locale, Key::WelcomeOpenProject),
                true,
                p,
                cx.listener(|this, _, window, cx| {
                    let path = PathBuf::from(this.path_input.read(cx).value().trim());
                    this.open_project(path, window, cx);
                }),
            ))
            .when(!recent_empty, |el| {
                el.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .mt_2()
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(p.text_faint)
                                .child(t(locale, Key::WelcomeRecent)),
                        )
                        .children(recent_rows),
                )
            });

        let new_card = div()
            .flex_1()
            .flex()
            .flex_col()
            .gap_3()
            .bg(p.surface)
            .rounded(px(p.radius))
            .p_5()
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .child(t(locale, Key::WelcomeNewProject)),
            )
            .child(form_field(
                t(locale, Key::WelcomeNewProjectName),
                flat_input(&self.project_title_input, p),
                None,
                p,
            ))
            .child(form_field(
                t(locale, Key::WelcomeNewProjectDir),
                flat_input(&self.new_dir_input, p),
                None,
                p,
            ))
            .child(flat_button(
                "new-project-btn",
                t(locale, Key::WelcomeNewProjectCreate),
                false,
                p,
                cx.listener(|this, _, window, cx| {
                    let title = this.project_title_input.read(cx).value().trim().to_owned();
                    let dir = this.new_dir_input.read(cx).value().trim().to_owned();
                    if dir.is_empty() {
                        this.error = Some(t(this.locale, Key::WelcomeNewProjectDir).to_owned());
                        cx.notify();
                        return;
                    }
                    let Some(engine) = this.engine() else {
                        this.error = Some(t(this.locale, Key::EngineNotFound).to_owned());
                        cx.notify();
                        return;
                    };
                    let root = PathBuf::from(&dir);
                    let title = if title.is_empty() {
                        "My Book".to_owned()
                    } else {
                        title
                    };
                    let author = "go-pretty-converter".to_owned();
                    this.busy = true;
                    this._open_task = Some(cx.spawn_in(window, async move |this, cx| {
                        let result = cx
                            .background_spawn(async move {
                                let cancel = CancelFlag::new();
                                engine.init_project(&root, &title, &author, "default", &cancel)?;
                                Ok::<PathBuf, cs_engine::EngineError>(root)
                            })
                            .await;
                        let _ = this.update_in(cx, |this, window, cx| {
                            this.busy = false;
                            match result {
                                Ok(root) => this.open_project(root, window, cx),
                                Err(err) => this.error = Some(err.to_string()),
                            }
                            cx.notify();
                        });
                    }));
                }),
            ));

        let language_switcher = div()
            .flex()
            .items_center()
            .gap_2()
            .child(toggle_button(
                "welcome-lang-en",
                "EN",
                locale == Locale::En,
                p,
                cx.listener(|this, _, window, cx| this.set_language(Locale::En, window, cx)),
            ))
            .child(toggle_button(
                "welcome-lang-es",
                "ES",
                locale == Locale::Es,
                p,
                cx.listener(|this, _, window, cx| this.set_language(Locale::Es, window, cx)),
            ));

        div()
            .size_full()
            .bg(p.canvas)
            .text_color(p.text)
            .flex()
            .flex_col()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_8()
                    .py_5()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .child("Converter Studio"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(div().text_size(px(12.)).text_color(p.text_muted).child(
                                format!(
                                    "{} {}",
                                    t(locale, Key::SidebarEngine),
                                    if self.engine_info.available {
                                        self.engine_info.version.clone()
                                    } else {
                                        t(locale, Key::SidebarEngineMissing).to_owned()
                                    }
                                ),
                            ))
                            .child(language_switcher),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_8()
                    .px_8()
                    .flex_1()
                    .justify_center()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .max_w(px(680.))
                            .child(
                                div()
                                    .text_size(px(34.))
                                    .font_weight(gpui_kit::FontWeight::BOLD)
                                    .text_color(p.text)
                                    .child(t(locale, Key::WelcomeTitle)),
                            )
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .text_color(p.text_muted)
                                    .text_center()
                                    .child(t(locale, Key::WelcomeSubtitle)),
                            )
                            .children(banner),
                    )
                    .child(
                        div()
                            .w(px(720.))
                            .flex()
                            .gap_4()
                            .child(open_card)
                            .child(new_card),
                    ),
            )
            .child(
                div()
                    .px_8()
                    .py_4()
                    .text_size(px(11.))
                    .text_color(p.text_faint)
                    .child(t_args(
                        locale,
                        Key::SettingsVersion,
                        &[("version", env!("CARGO_PKG_VERSION"))],
                    )),
            )
            .into_any_element()
    }
}
