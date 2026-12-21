//! Minimal History page: compact revision list, tonal detail panel, artifact
//! rows and collapsible warnings.

use super::StudioApp;
use crate::theme::Palette;
use crate::ui::atoms::{flat_button, ghost_button, icon_tool_button, status_dot};
use crate::ui::molecules::{empty_block, page_title, status_pill};
use crate::util::format_timestamp;
use cs_domain::history::RevisionStatus;
use cs_i18n::{Key, format_bytes, format_duration, t};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, Role, div, px, relative};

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
                let hover = if selected { p.selection } else { p.hover };
                let id = rev.id;
                let status_color = match rev.status {
                    RevisionStatus::Success => p.success,
                    RevisionStatus::Failed => p.danger,
                    RevisionStatus::Cancelled => p.text_muted,
                };
                let version = format!("v{}", rev.version);
                let aria = version.clone();
                div()
                    .id(format!("rev-{id}"))
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .px_2()
                    .py(px(7.))
                    .rounded(px(p.radius))
                    .bg(bg)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .role(Role::Button)
                    .aria_label(aria)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .child(version),
                            )
                            .child(status_dot(status_color, 6.)),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(p.text_faint)
                            .truncate()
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
            empty_block(
                IconName::Inbox,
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
                            .flex()
                            .items_center()
                            .justify_center()
                            .py_12()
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
                                    .px_3()
                                    .py(px(7.))
                                    .rounded(px(p.radius))
                                    .bg(p.surface)
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .flex_1()
                                            .min_w(px(0.))
                                            .child(
                                                div()
                                                    .text_size(px(11.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(p.text)
                                                    .child(artifact.format.to_uppercase()),
                                            )
                                            .child(
                                                div()
                                                    .min_w(px(0.))
                                                    .text_size(px(12.))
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
                                            .child(ghost_button(
                                                "open-artifact",
                                                t(locale, Key::HistoryReopen),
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
                                    .px_2()
                                    .py(px(4.))
                                    .rounded(px(p.radius))
                                    .bg(p.surface)
                                    .text_size(px(11.5))
                                    .text_color(p.warning)
                                    .child(format!("[{}] {}", warning.check, warning.message))
                                    .into_any_element()
                            })
                            .collect();
                        let rev_id = rev.id;
                        let pinned = rev.pinned;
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
                        let meta = format!(
                            "{} · {} {} · {}",
                            rev.formats.join(" · ").to_uppercase(),
                            rev.documents,
                            t(locale, Key::ConvertDocuments).to_lowercase(),
                            format_duration(locale, rev.duration_ms)
                        );
                        let meta = if rev.theme.is_empty() {
                            meta
                        } else {
                            format!("{meta} · {}", rev.theme)
                        };
                        let warnings_open = self.history_warnings_open;
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap_4()
                            .p_5()
                            .rounded(px(p.radius + 4.0))
                            .bg(p.canvas)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .flex_wrap()
                                            .child(
                                                div()
                                                    .text_size(px(18.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .line_height(relative(1.25))
                                                    .text_color(p.text)
                                                    .child(format!(
                                                        "v{} · {}",
                                                        rev.version,
                                                        format_timestamp(rev.created_at_ms)
                                                    )),
                                            )
                                            .child(status_pill(status_label, status_color, p)),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .text_color(p.text_muted)
                                            .child(meta),
                                    )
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
                                    .items_center()
                                    .gap_1()
                                    .flex_wrap()
                                    .child(ghost_button(
                                        "rev-pin",
                                        if pinned {
                                            t(locale, Key::HistoryUnpin)
                                        } else {
                                            t(locale, Key::HistoryPin)
                                        },
                                        p,
                                        cx.listener(move |this, _, _, cx| {
                                            this.toggle_pin(rev_id, !pinned, cx);
                                        }),
                                    ))
                                    .child(ghost_button(
                                        "rev-restore",
                                        t(locale, Key::HistoryRestoreConfig),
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
                                                .px_1()
                                                .text_size(px(11.5))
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
                                                .id("history-warnings-toggle")
                                                .flex()
                                                .items_center()
                                                .gap_1()
                                                .px_1()
                                                .py(px(3.))
                                                .rounded(px(p.radius))
                                                .cursor_pointer()
                                                .hover(move |s| s.bg(p.hover))
                                                .role(Role::Button)
                                                .aria_label(t(locale, Key::HistoryWarnings))
                                                .child(
                                                    Icon::new(if warnings_open {
                                                        IconName::ChevronDown
                                                    } else {
                                                        IconName::ChevronRight
                                                    })
                                                    .size(px(13.))
                                                    .text_color(p.text_faint),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.5))
                                                        .text_color(p.text_faint)
                                                        .child(format!(
                                                            "{} ({})",
                                                            t(locale, Key::HistoryWarnings),
                                                            rev.warnings.len()
                                                        )),
                                                )
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.history_warnings_open =
                                                        !this.history_warnings_open;
                                                    cx.notify();
                                                })),
                                        )
                                        .when(warnings_open, |el| el.children(warnings)),
                                )
                            })
                            .into_any_element()
                    },
                );
            div()
                .flex()
                .gap_5()
                .w_full()
                .items_start()
                .child(
                    div()
                        .w(px(220.))
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .children(items),
                )
                .child(detail)
                .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .gap_4()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .w_full()
                    .child(page_title(t(locale, Key::HistoryTitle), p))
                    .child(icon_tool_button(
                        "history-refresh",
                        IconName::RotateCw,
                        false,
                        t(locale, Key::HistoryRefresh),
                        p,
                        cx.listener(|this, _, _, cx| this.refresh_history(cx)),
                    )),
            )
            .child(body)
            .into_any_element()
    }
}
