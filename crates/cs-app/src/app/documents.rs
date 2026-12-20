//! Documents page: document list, MDX editor, diagnostics.

use super::{DiagnosticsState, StudioApp};
use crate::theme::Palette;
use crate::ui::atoms::flat_button;
use crate::ui::molecules::empty_state;
use crate::ui::organisms::two_pane_workspace;
use cs_i18n::{Key, t, t_args};
use gpui_kit::component::input::{Editor, Input};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px, relative};

impl StudioApp {
    pub(super) fn render_documents(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;

        let mut rows: Vec<AnyElement> = Vec::new();
        for (idx, doc) in self.documents.iter().enumerate() {
            let selected = self.selected_doc.as_ref() == Some(&doc.path);
            let bg = if selected { p.selection } else { p.surface };
            let path = doc.path.clone();
            let title = if doc.title.trim().is_empty() {
                doc.file_name.clone()
            } else {
                doc.title.clone()
            };
            let words = t_args(
                locale,
                Key::DocumentsWords,
                &[("count", &doc.words.to_string())],
            );
            let meta_color = if selected { p.text_muted } else { p.text_faint };
            rows.push(
                div()
                    .id(format!("doc-row-{idx}"))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .px_3()
                    .py_2()
                    .rounded(px(p.radius))
                    .bg(bg)
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .truncate()
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(meta_color)
                                    .child(doc.id.clone()),
                            ),
                    )
                    .child(div().text_size(px(11.)).text_color(meta_color).child(words))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.select_document(path.clone(), window, cx);
                    }))
                    .into_any_element(),
            );
        }

        let doc_list_body: AnyElement = if rows.is_empty() {
            empty_state(
                t(locale, Key::DocumentsEmpty),
                t(locale, Key::DocumentsEmptyHint),
                p,
            )
        } else {
            div()
                .id("doc-list-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_1()
                .children(rows)
                .into_any_element()
        };

        let doc_panel = div()
            .w(px(300.))
            .h_full()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .gap_3()
            .bg(p.surface)
            .p_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .child(t(locale, Key::DocumentsTitle)),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(p.text_faint)
                            .child(self.documents.len().to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .bg(p.field)
                            .rounded(px(p.radius))
                            .px_3()
                            .py_1()
                            .child(Input::new(&self.new_title_input).bordered(false).w_full()),
                    )
                    .child(flat_button(
                        "doc-create",
                        t(locale, Key::CommonNew),
                        true,
                        p,
                        cx.listener(|this, _, window, cx| this.new_document(window, cx)),
                    )),
            )
            .child(doc_list_body)
            .when(self.selected_doc.is_some(), |el| {
                el.child(div().flex().justify_end().child(flat_button(
                    "doc-delete",
                    if self.confirm_delete_doc {
                        t(locale, Key::DocumentsDeleteConfirm)
                    } else {
                        t(locale, Key::CommonDelete)
                    },
                    false,
                    p,
                    cx.listener(|this, _, window, cx| this.delete_document(window, cx)),
                )))
            });

        let editor_panel = if let (Some(editor), Some(path)) = (&self.editor, &self.selected_doc) {
            let file_name = path.file_name().map_or_else(
                || path.to_string_lossy().into_owned(),
                |n| n.to_string_lossy().into_owned(),
            );
            let rel_path = self
                .project
                .as_ref()
                .and_then(|pr| path.strip_prefix(pr.root()).ok())
                .map_or_else(
                    || file_name.clone(),
                    |rel| rel.to_string_lossy().into_owned(),
                );
            let doc_title = self.documents.iter().find(|d| &d.path == path).map_or_else(
                || file_name.clone(),
                |d| {
                    if d.title.trim().is_empty() {
                        d.file_name.clone()
                    } else {
                        d.title.clone()
                    }
                },
            );
            let save_state = if self.dirty {
                t(locale, Key::DocumentsUnsaved)
            } else {
                t(locale, Key::DocumentsSaved)
            };
            let save_color = if self.dirty { p.warning } else { p.text_faint };
            let diag_panel: Option<AnyElement> = match &self.diagnostics {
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
                    let issues: Vec<AnyElement> = report
                        .issues
                        .iter()
                        .take(10)
                        .map(|issue| {
                            let color = match issue.severity.as_str() {
                                "error" => p.danger,
                                "warning" => p.warning,
                                _ => p.info,
                            };
                            div()
                                .flex()
                                .gap_2()
                                .text_size(px(11.))
                                .child(
                                    div()
                                        .text_color(color)
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .child(format!("[{}]", issue.check)),
                                )
                                .child(div().text_color(p.text_muted).child(issue.message.clone()))
                                .into_any_element()
                        })
                        .collect();
                    Some(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .bg(p.surface)
                            .px_4()
                            .py_3()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(p.text_faint)
                                            .child(t(locale, Key::DocumentsDiagnostics)),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(p.text_faint)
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
                        .bg(p.surface)
                        .px_4()
                        .py_3()
                        .text_size(px(12.))
                        .text_color(p.danger)
                        .child(error.clone())
                        .into_any_element(),
                ),
            };
            div()
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .min_h(px(0.))
                .flex()
                .flex_col()
                .bg(p.canvas)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .px_5()
                        .py_3()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .min_w(px(0.))
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .truncate()
                                        .child(doc_title),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .text_size(px(11.))
                                        .child(
                                            div()
                                                .text_color(p.text_faint)
                                                .truncate()
                                                .child(rel_path),
                                        )
                                        .child(div().text_color(save_color).child(save_state)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(flat_button(
                                    "doc-analyze",
                                    t(locale, Key::DocumentsAnalyze),
                                    false,
                                    p,
                                    cx.listener(|this, _, _, cx| this.analyze_documents(cx)),
                                ))
                                .child(flat_button(
                                    "doc-save",
                                    t(locale, Key::CommonSave),
                                    true,
                                    p,
                                    cx.listener(|this, _, window, cx| {
                                        this.save_document(window, cx)
                                    }),
                                )),
                        ),
                )
                .children(diag_panel)
                .child(
                    div().flex_1().min_h(px(0.)).px_2().py_2().child(
                        Editor::new(editor)
                            .bordered(false)
                            .aria_label("MDX editor")
                            .h(relative(1.0)),
                    ),
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(13.))
                .text_color(p.text_muted)
                .child(
                    self.error
                        .clone()
                        .unwrap_or_else(|| t(locale, Key::DocumentsSelectHint).to_owned()),
                )
                .into_any_element()
        };

        two_pane_workspace(doc_panel.into_any_element(), editor_panel)
    }
}
