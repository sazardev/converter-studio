//! History page: export revisions and artifacts.

use super::StudioApp;
use crate::theme::Palette;
use crate::ui::atoms::flat_button;
use crate::ui::molecules::{empty_state, page_header, status_text};
use crate::util::format_timestamp;
use cs_domain::history::RevisionStatus;
use cs_i18n::{Key, format_bytes, format_duration, t};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, div, px};

impl StudioApp {
    pub(super) fn render_history(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;

        let items: Vec<AnyElement> = self
            .history
            .iter()
            .map(|rev| {
                let selected = self.selected_revision == Some(rev.id);
                let bg = if selected { p.selection } else { p.surface };
                let id = rev.id;
                let status_color = match rev.status {
                    RevisionStatus::Success => p.success,
                    RevisionStatus::Failed => p.danger,
                    RevisionStatus::Cancelled => p.text_muted,
                };
                let status_label = match rev.status {
                    RevisionStatus::Success => t(locale, Key::CommonDone),
                    RevisionStatus::Failed => t(locale, Key::CommonFailed),
                    RevisionStatus::Cancelled => t(locale, Key::CommonCancelled),
                };
                div()
                    .id(format!("rev-{id}"))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_3()
                    .rounded(px(p.radius))
                    .bg(bg)
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                    .child(format!("v{}", rev.version)),
                            )
                            .child(status_text(status_label, status_color)),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(p.text_muted)
                            .child(format!(
                                "{} · {}",
                                rev.formats.join(" · ").to_uppercase(),
                                format_timestamp(rev.created_at_ms)
                            )),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected_revision = Some(id);
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();

        let body: AnyElement = if self.history.is_empty() {
            empty_state(
                t(locale, Key::HistoryEmpty),
                t(locale, Key::HistoryEmptyHint),
                p,
            )
        } else {
            let detail: AnyElement = self
                .selected_revision
                .and_then(|id| self.history.iter().find(|r| r.id == id))
                .map_or_else(
                    || {
                        div()
                            .flex_1()
                            .text_size(px(13.))
                            .text_color(p.text_muted)
                            .child(t(locale, Key::HistorySelectHint))
                            .into_any_element()
                    },
                    |rev| {
                        let artifacts: Vec<AnyElement> = rev
                            .artifacts
                            .iter()
                            .map(|artifact| {
                                let path = artifact.original_path.clone();
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    .py_1()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .min_w(px(0.))
                                            .child(
                                                div()
                                                    .text_size(px(12.))
                                                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                                                    .child(artifact.format.to_uppercase()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(11.))
                                                    .text_color(p.text_muted)
                                                    .truncate()
                                                    .child(artifact.original_path.clone()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_size(px(11.))
                                                    .text_color(p.text_faint)
                                                    .child(format_bytes(
                                                        locale,
                                                        artifact.size_bytes,
                                                    )),
                                            )
                                            .child(flat_button(
                                                "open-artifact",
                                                t(locale, Key::HistoryReopen),
                                                false,
                                                p,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.open_artifact(&path, cx);
                                                }),
                                            )),
                                    )
                                    .into_any_element()
                            })
                            .collect();
                        let warnings: Vec<AnyElement> = rev
                            .warnings
                            .iter()
                            .take(12)
                            .map(|warning| {
                                div()
                                    .text_size(px(11.))
                                    .text_color(p.warning)
                                    .child(format!("[{}] {}", warning.check, warning.message))
                                    .into_any_element()
                            })
                            .collect();
                        let rev_id = rev.id;
                        let pinned = rev.pinned;
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .p_5()
                            .rounded(px(p.radius))
                            .bg(p.surface)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_size(px(15.))
                                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                            .child(format!(
                                                "{} · {}",
                                                t(locale, Key::HistoryVersion),
                                                format_timestamp(rev.created_at_ms)
                                            )),
                                    )
                                    .child(div().text_size(px(12.)).text_color(p.text_muted).child(
                                        format!(
                                            "{} · {} {} · {}",
                                            rev.formats.join(", ").to_uppercase(),
                                            t(locale, Key::ConvertDocuments),
                                            rev.documents,
                                            format_duration(locale, rev.duration_ms)
                                        ),
                                    ))
                                    .when(!rev.theme.is_empty(), |el| {
                                        el.child(
                                            div()
                                                .text_size(px(12.))
                                                .text_color(p.text_muted)
                                                .child(format!(
                                                    "{}: {}",
                                                    t(locale, Key::HistoryTheme),
                                                    rev.theme
                                                )),
                                        )
                                    })
                                    .when(!rev.engine_version.is_empty(), |el| {
                                        el.child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(p.text_faint)
                                                .child(format!("engine {}", rev.engine_version)),
                                        )
                                    })
                                    .when(!rev.note.is_empty(), |el| {
                                        el.child(
                                            div()
                                                .text_size(px(12.))
                                                .text_color(p.danger)
                                                .child(rev.note.clone()),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(flat_button(
                                        "rev-pin",
                                        if pinned {
                                            t(locale, Key::HistoryUnpin)
                                        } else {
                                            t(locale, Key::HistoryPin)
                                        },
                                        false,
                                        p,
                                        cx.listener(move |this, _, _, cx| {
                                            this.toggle_pin(rev_id, !pinned, cx);
                                        }),
                                    ))
                                    .child(flat_button(
                                        "rev-restore",
                                        t(locale, Key::HistoryRestoreConfig),
                                        false,
                                        p,
                                        cx.listener(move |this, _, _, cx| {
                                            this.restore_config(rev_id, cx);
                                        }),
                                    ))
                                    .child(flat_button(
                                        "rev-delete",
                                        t(locale, Key::CommonDelete),
                                        false,
                                        p,
                                        cx.listener(move |this, _, _, cx| {
                                            this.delete_revision(rev_id, cx);
                                        }),
                                    )),
                            )
                            .when(!artifacts.is_empty(), |el| {
                                el.child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(p.text_faint)
                                                .child(t(locale, Key::HistoryArtifacts)),
                                        )
                                        .children(artifacts),
                                )
                            })
                            .when(!warnings.is_empty(), |el| {
                                el.child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(
                                            div()
                                                .text_size(px(11.))
                                                .text_color(p.text_faint)
                                                .child(t(locale, Key::HistoryWarnings)),
                                        )
                                        .children(warnings),
                                )
                            })
                            .into_any_element()
                    },
                );
            div()
                .flex()
                .gap_4()
                .w_full()
                .child(div().w(px(340.)).flex().flex_col().gap_2().children(items))
                .child(detail)
                .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .gap_5()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(page_header(t(locale, Key::HistoryTitle), None, p))
                    .child(flat_button(
                        "history-refresh",
                        t(locale, Key::HistoryRefresh),
                        false,
                        p,
                        cx.listener(|this, _, _, cx| this.refresh_history(cx)),
                    )),
            )
            .child(body)
            .into_any_element()
    }
}
