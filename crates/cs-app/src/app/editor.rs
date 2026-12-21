//! Minimal Notion-style chapter page: compact title, status pills, inline
//! stats and the live block editor. Content owns the screen.

use super::notebook::{status_color, status_label};
use super::{DiagnosticsState, StudioApp};
use crate::theme::{Palette, tint};
use crate::ui::atoms::{flat_button, ghost_button, text_tile};
use crate::ui::molecules::{Tone, empty_block, notice, status_pill_button};
use cs_domain::notebook::{ChapterStatus, chapter_number};
use cs_i18n::{Key, Locale, t, t_args};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, ClickEvent, Context, FontWeight, Role, Window, div, px, relative};

const STATUSES: [ChapterStatus; 3] = [
    ChapterStatus::Draft,
    ChapterStatus::InProgress,
    ChapterStatus::Done,
];

fn icon_action(
    id: impl Into<gpui_kit::ElementId>,
    icon_name: IconName,
    aria_label: impl Into<gpui_kit::SharedString>,
    danger: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let color = if danger { p.danger } else { p.text_faint };
    div()
        .id(id)
        .size(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(p.radius))
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover))
        .role(Role::Button)
        .aria_label(aria_label)
        .child(Icon::new(icon_name).size(px(14.)).text_color(color))
        .on_click(on_click)
        .into_any_element()
}

impl StudioApp {
    pub(super) fn render_editor_pane(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;
        let (Some(editor), Some(path)) = (&self.editor, &self.selected_doc) else {
            return self.render_empty_editor(p, locale);
        };

        let doc_index = self
            .documents
            .iter()
            .position(|doc| Some(&doc.path) == self.selected_doc.as_ref());
        let index = doc_index.unwrap_or(0);
        let chapter_number = self
            .documents
            .get(index)
            .map_or_else(|| index as u32 + 1, |doc| chapter_number(doc, index));

        let title = self.selected_title().unwrap_or_else(|| {
            path.file_name().map_or_else(
                || path.to_string_lossy().into_owned(),
                |name| name.to_string_lossy().into_owned(),
            )
        });

        let title_area: AnyElement = if self.renaming_chapter {
            div()
                .flex()
                .items_center()
                .gap_2()
                .flex_wrap()
                .child(
                    div()
                        .w(px(420.))
                        .max_w(relative(1.0))
                        .bg(p.field)
                        .rounded(px(p.radius))
                        .px_3()
                        .child(
                            Input::new(&self.rename_title_input)
                                .bordered(false)
                                .w_full()
                                .font_family(crate::util::ui_font_family())
                                .h(px(38.))
                                .text_size(px(21.)),
                        ),
                )
                .child(flat_button(
                    "rename-save",
                    t(locale, Key::CommonSave),
                    true,
                    p,
                    cx.listener(|this, _, window, cx| this.apply_rename_chapter(window, cx)),
                ))
                .child(ghost_button(
                    "rename-cancel",
                    t(locale, Key::CommonCancel),
                    p,
                    cx.listener(|this, _, window, cx| this.cancel_rename_chapter(window, cx)),
                ))
                .into_any_element()
        } else {
            div()
                .id("editor-title")
                .flex()
                .items_center()
                .min_w(px(0.))
                .cursor_pointer()
                .role(Role::Button)
                .aria_label(t(locale, Key::EditorRename))
                .child(
                    div()
                        .min_w(px(0.))
                        .text_size(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .line_height(relative(1.2))
                        .text_color(p.text)
                        .truncate()
                        .child(title),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.start_rename_chapter(window, cx);
                }))
                .into_any_element()
        };

        let words_text = t_args(
            locale,
            Key::DocumentsWords,
            &[("count", &self.editor_words.to_string())],
        );
        let minutes = if self.editor_words == 0 {
            0
        } else {
            u32::try_from(self.editor_words.div_ceil(200)).unwrap_or(u32::MAX)
        };
        let reading = t_args(
            locale,
            Key::EditorReadingTime,
            &[("minutes", &minutes.to_string())],
        );
        let save_state = if self.dirty {
            t(locale, Key::DocumentsUnsaved)
        } else {
            t(locale, Key::DocumentsSaved)
        };
        let save_color = if self.dirty { p.warning } else { p.text_faint };

        let status_buttons: Vec<AnyElement> = STATUSES
            .into_iter()
            .map(|status| {
                status_pill_button(
                    format!("chapter-status-{}", status.canonical()),
                    t(locale, status_label(status)),
                    status_color(status, p),
                    self.selected_status() == status,
                    p,
                    cx.listener(move |this, _, _, cx| {
                        this.set_chapter_status(status, cx);
                    }),
                )
            })
            .collect();

        let header = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .flex_wrap()
                    .pl(px(14.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .min_w(px(0.))
                            .flex_1()
                            .child(text_tile(
                                format!("{chapter_number:02}"),
                                28.,
                                p.selection,
                                p.accent,
                            ))
                            .child(title_area),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(2.))
                            .flex_shrink_0()
                            .child(ghost_button(
                                "doc-analyze",
                                t(locale, Key::DocumentsAnalyze),
                                p,
                                cx.listener(|this, _, _, cx| this.analyze_documents(cx)),
                            ))
                            .child(ghost_button(
                                "doc-save",
                                t(locale, Key::CommonSave),
                                p,
                                cx.listener(|this, _, window, cx| {
                                    this.save_document(window, cx);
                                }),
                            ))
                            .child(flat_button(
                                "doc-publish",
                                t(locale, Key::EditorPublish),
                                true,
                                p,
                                cx.listener(|this, _, window, cx| {
                                    window.blur(cx);
                                    this.publish_document(cx);
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .flex_wrap()
                    .pl(px(14.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .flex_wrap()
                            .children(status_buttons),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(px(12.))
                            .text_color(p.text_muted)
                            .child(words_text)
                            .child(div().text_color(p.text_faint).child("·"))
                            .child(reading)
                            .child(div().text_color(p.text_faint).child("·"))
                            .child(div().text_color(save_color).child(save_state)),
                    ),
            );

        let diagnostics = self.render_diagnostics(p, locale);

        let count = self.documents.len();
        let can_move_up = index > 0;
        let can_move_down = index + 1 < count;
        let actions = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(1.))
            .flex_wrap()
            .pt_2()
            .when(can_move_up, |el| {
                el.child(icon_action(
                    "chapter-move-up",
                    IconName::ArrowUp,
                    t(locale, Key::EditorMoveUp),
                    false,
                    p,
                    cx.listener(|this, _, _, cx| this.move_chapter(-1, cx)),
                ))
            })
            .when(can_move_down, |el| {
                el.child(icon_action(
                    "chapter-move-down",
                    IconName::ArrowDown,
                    t(locale, Key::EditorMoveDown),
                    false,
                    p,
                    cx.listener(|this, _, _, cx| this.move_chapter(1, cx)),
                ))
            })
            .when(!self.renaming_chapter, |el| {
                el.child(icon_action(
                    "chapter-rename",
                    IconName::Pencil,
                    t(locale, Key::EditorRename),
                    false,
                    p,
                    cx.listener(|this, _, window, cx| {
                        this.start_rename_chapter(window, cx);
                    }),
                ))
            })
            .when(!self.confirm_delete_doc, |el| {
                el.child(icon_action(
                    "chapter-delete",
                    IconName::Trash,
                    t(locale, Key::CommonDelete),
                    false,
                    p,
                    cx.listener(|this, _, window, cx| this.delete_document(window, cx)),
                ))
            })
            .when(self.confirm_delete_doc, |el| {
                let label: gpui_kit::SharedString = t(locale, Key::DocumentsDeleteConfirm).into();
                el.child(
                    div()
                        .id("chapter-delete-confirm")
                        .px_2()
                        .py(px(4.))
                        .rounded(px(p.radius))
                        .bg(tint(p.surface, p.danger, 0.12))
                        .text_color(p.danger)
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .cursor_pointer()
                        .role(Role::Button)
                        .aria_label(label.clone())
                        .child(label)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.delete_document(window, cx);
                        })),
                )
            });

        div()
            .id("editor-scroll")
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .overflow_y_scroll()
            .bg(p.surface)
            .child(
                div()
                    .w_full()
                    .max_w(px(760.))
                    .mx_auto()
                    .px(px(24.))
                    .pt(px(42.))
                    .pb(px(120.))
                    .flex()
                    .flex_col()
                    .child(header)
                    .when(self.draft_recovered, |el| {
                        el.child(div().pt(px(10.)).child(notice(
                            t(locale, Key::EditorDraftRecovered),
                            Tone::Warning,
                            p,
                        )))
                    })
                    .child(div().w_full().pt(px(14.)).child(editor.clone()))
                    .when_some(diagnostics, |el, panel| el.child(panel))
                    .child(actions),
            )
            .into_any_element()
    }

    fn render_empty_editor(&self, p: Palette, locale: Locale) -> AnyElement {
        let (title, hint) = if self.documents.is_empty() {
            (
                t(locale, Key::NotebookEmptyTitle),
                t(locale, Key::NotebookEmptyHint),
            )
        } else {
            (
                t(locale, Key::NavDocuments),
                t(locale, Key::EditorEmptyHint),
            )
        };
        let hint = self.error.clone().unwrap_or_else(|| hint.to_owned());
        div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(p.surface)
            .px_8()
            .child(div().w_full().max_w(px(480.)).child(empty_block(
                IconName::NotebookText,
                title,
                hint,
                p,
            )))
            .into_any_element()
    }

    fn render_diagnostics(&self, p: Palette, locale: Locale) -> Option<AnyElement> {
        match &self.diagnostics {
            DiagnosticsState::Hidden => None,
            DiagnosticsState::Loaded(report) => {
                let counts = t_args(
                    locale,
                    Key::DocumentsDiagnosticsCount,
                    &[
                        ("errors", &report.errors.to_string()),
                        ("warnings", &report.warnings.to_string()),
                        ("improvements", &report.info.to_string()),
                    ],
                );
                let lead_color = if report.errors > 0 {
                    p.danger
                } else if report.warnings > 0 {
                    p.warning
                } else {
                    p.success
                };
                let issues: Vec<AnyElement> = report
                    .issues
                    .iter()
                    .take(5)
                    .map(|issue| {
                        let color = match issue.severity.as_str() {
                            "error" => p.danger,
                            "warning" => p.warning,
                            _ => p.info,
                        };
                        div()
                            .flex()
                            .gap_2()
                            .text_size(px(12.))
                            .child(
                                div()
                                    .text_color(color)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(format!("[{}]", issue.check)),
                            )
                            .child(div().text_color(p.text_muted).child(issue.message.clone()))
                            .into_any_element()
                    })
                    .collect();
                Some(
                    div()
                        .mt_3()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .bg(p.canvas)
                        .rounded(px(p.radius + 2.0))
                        .px_3()
                        .py_2()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    Icon::new(IconName::CircleAlert)
                                        .size(px(13.))
                                        .text_color(lead_color),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(p.text_muted)
                                        .child(counts),
                                ),
                        )
                        .when(issues.is_empty(), |el| {
                            el.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(p.success)
                                    .child(t(locale, Key::DocumentsNoDiagnostics)),
                            )
                        })
                        .children(issues)
                        .into_any_element(),
                )
            },
            DiagnosticsState::Failed(error) => Some(
                div()
                    .mt_3()
                    .child(notice(error.clone(), Tone::Danger, p))
                    .into_any_element(),
            ),
        }
    }
}
