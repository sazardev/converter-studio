//! Minimal notebook page: compact book header, thin progress bar, chapter rows
//! and an inline template composer.

use super::StudioApp;
use crate::theme::Palette;
use crate::ui::atoms::{eyebrow, flat_button, flat_input, icon_tile, icon_tool_button};
use crate::ui::molecules::{empty_block, progress_bar, status_pill};
use cs_domain::notebook::{ChapterStatus, chapter_number};
use cs_domain::templates::TemplateKind;
use cs_i18n::{Key, t, t_args};
use gpui_kit::assets::IconName;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, Role, div, px, relative};

pub(super) const fn template_label(kind: TemplateKind) -> Key {
    match kind {
        TemplateKind::Blank => Key::NotebookTemplateBlank,
        TemplateKind::Chapter => Key::NotebookTemplateChapter,
        TemplateKind::Essay => Key::NotebookTemplateEssay,
        TemplateKind::Notes => Key::NotebookTemplateNotes,
        TemplateKind::Blog => Key::NotebookTemplateBlog,
        TemplateKind::Tutorial => Key::NotebookTemplateTutorial,
    }
}

pub(super) const fn status_label(status: ChapterStatus) -> Key {
    match status {
        ChapterStatus::Draft => Key::ChapterStatusDraft,
        ChapterStatus::InProgress => Key::ChapterStatusInProgress,
        ChapterStatus::Done => Key::ChapterStatusDone,
    }
}

pub(super) fn status_color(status: ChapterStatus, p: Palette) -> gpui_kit::Rgba {
    match status {
        ChapterStatus::Draft => p.text_muted,
        ChapterStatus::InProgress => p.warning,
        ChapterStatus::Done => p.success,
    }
}

impl StudioApp {
    pub(super) fn render_notebook_overview(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;
        let stats = self.notebook_stats();
        let book_title = self
            .project
            .as_ref()
            .map_or_else(String::new, |project| project.config().title.clone());
        let book_title = if book_title.trim().is_empty() {
            t(locale, Key::SidebarNoProject).to_owned()
        } else {
            book_title
        };

        let words = t_args(
            locale,
            Key::DocumentsWords,
            &[("count", &stats.words.to_string())],
        );
        let reading = t_args(
            locale,
            Key::EditorReadingTime,
            &[("minutes", &stats.reading_minutes.to_string())],
        );

        let header = div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_tile(
                        IconName::NotebookText,
                        30.,
                        p.selection,
                        p.accent,
                    ))
                    .child(
                        div()
                            .min_w(px(0.))
                            .truncate()
                            .text_size(px(26.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(relative(1.2))
                            .text_color(p.text)
                            .child(book_title),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(p.text_faint)
                    .child(format!("{words} · {reading}")),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pt_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(p.text_faint)
                                    .child(format!("{}/{}", stats.done, stats.chapters)),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.accent)
                                    .child(format!("{}%", stats.percent_done())),
                            ),
                    )
                    .child(progress_bar(stats.percent_done() as f32 / 100.0, p)),
            );

        let mut rows: Vec<AnyElement> = Vec::with_capacity(self.documents.len());
        let total = self.documents.len();
        for (idx, doc) in self.documents.iter().enumerate() {
            let title = if doc.title.trim().is_empty() {
                doc.file_name.clone()
            } else {
                doc.title.clone()
            };
            let aria = title.clone();
            let status = ChapterStatus::from_raw(&doc.status);
            let number = chapter_number(doc, idx);
            let path_main = doc.path.clone();
            let path_up = doc.path.clone();
            let path_down = doc.path.clone();
            let can_move_up = idx > 0;
            let can_move_down = idx + 1 < total;

            rows.push(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .w_full()
                    .child(
                        div()
                            .id(format!("chapter-open-{idx}"))
                            .flex()
                            .flex_1()
                            .min_w(px(0.))
                            .items_center()
                            .gap_3()
                            .px_2()
                            .py(px(6.))
                            .rounded(px(p.radius))
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.hover))
                            .role(Role::Button)
                            .aria_label(aria)
                            .child(
                                div()
                                    .w(px(20.))
                                    .text_size(px(11.5))
                                    .text_color(p.text_faint)
                                    .child(format!("{number:02}")),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .truncate()
                                    .child(title),
                            )
                            .child(status_pill(
                                t(locale, status_label(status)),
                                status_color(status, p),
                                p,
                            ))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.select_document(path_main.clone(), window, cx);
                            })),
                    )
                    .child(
                        div()
                            .w(px(58.))
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(1.))
                            .when(can_move_up, |el| {
                                el.child(icon_tool_button(
                                    format!("chapter-up-{idx}"),
                                    IconName::ArrowUp,
                                    false,
                                    t(locale, Key::EditorMoveUp),
                                    p,
                                    cx.listener(move |this, _, _, cx| {
                                        this.move_chapter_path(path_up.clone(), -1, cx);
                                    }),
                                ))
                            })
                            .when(can_move_down, |el| {
                                el.child(icon_tool_button(
                                    format!("chapter-down-{idx}"),
                                    IconName::ArrowDown,
                                    false,
                                    t(locale, Key::EditorMoveDown),
                                    p,
                                    cx.listener(move |this, _, _, cx| {
                                        this.move_chapter_path(path_down.clone(), 1, cx);
                                    }),
                                ))
                            }),
                    )
                    .into_any_element(),
            );
        }

        let chapters_section = div()
            .flex()
            .flex_col()
            .gap_1()
            .w_full()
            .child(
                div()
                    .px_2()
                    .child(eyebrow(t(locale, Key::NotebookChapters), p)),
            )
            .when(rows.is_empty(), |el| {
                el.child(empty_block(
                    IconName::NotebookText,
                    t(locale, Key::NotebookEmptyTitle),
                    t(locale, Key::NotebookEmptyHint),
                    p,
                ))
            })
            .when(!rows.is_empty(), |el| {
                el.child(div().flex().flex_col().gap(px(1.)).children(rows))
            });

        let template_chips: Vec<AnyElement> = TemplateKind::ALL
            .into_iter()
            .map(|kind| {
                let selected = self.template == kind;
                let bg = if selected { p.selection } else { p.canvas };
                let label = t(locale, template_label(kind));
                div()
                    .id(format!("template-{}", kind.id()))
                    .px(px(9.))
                    .py(px(4.))
                    .rounded(px(p.radius))
                    .bg(bg)
                    .text_size(px(12.))
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if selected { p.text } else { p.text_muted })
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .role(Role::Button)
                    .aria_label(label)
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_template(kind, cx)))
                    .into_any_element()
            })
            .collect();

        let composer = div()
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .pt_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .child(flat_input(&self.new_title_input, p)),
                    )
                    .child(flat_button(
                        "chapter-create",
                        t(locale, Key::NotebookAddChapter),
                        false,
                        p,
                        cx.listener(|this, _, window, cx| this.create_chapter(window, cx)),
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.text_faint)
                            .child(t(locale, Key::NotebookTemplateLabel)),
                    )
                    .children(template_chips),
            );

        div()
            .flex()
            .flex_col()
            .gap_7()
            .w_full()
            .child(header)
            .child(chapters_section)
            .child(composer)
            .into_any_element()
    }
}
