//! Workspace Doctor page: environment, settings and notebook health with
//! one-click safe adjustments.

use super::StudioApp;
use crate::theme::{Palette, tint};
use crate::ui::atoms::flat_button;
use crate::ui::molecules::{Tone, notice, page_title};
use cs_domain::doctor::{Finding, FindingKind, FixId, Severity};
use cs_i18n::{Key, Locale, t, t_args};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, Role, SharedString, div, px, relative};

impl StudioApp {
    pub(super) fn render_doctor(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let locale = self.locale;
        let fixable = self
            .doctor_findings
            .iter()
            .filter(|finding| finding.fix.is_some())
            .count();
        let errors = self
            .doctor_findings
            .iter()
            .filter(|finding| finding.severity == Severity::Error)
            .count();
        let warnings = self
            .doctor_findings
            .iter()
            .filter(|finding| finding.severity == Severity::Warning)
            .count();

        let meta = if self.engine_info.available {
            t_args(
                locale,
                Key::DoctorEngineMeta,
                &[
                    ("version", &self.engine_info.version),
                    ("path", &self.engine_info.path),
                ],
            )
        } else {
            t(locale, Key::SidebarEngineMissing).to_owned()
        };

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
                    .child(page_title(t(locale, Key::NavDoctor), p))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(flat_button(
                                "doctor-run-again",
                                t(locale, Key::DoctorRunAgain),
                                false,
                                p,
                                cx.listener(|this, _, _, cx| this.run_doctor(cx)),
                            ))
                            .when(fixable > 0 && !self.doctor_running, |el| {
                                el.child(flat_button(
                                    "doctor-fix-all",
                                    t(locale, Key::DoctorFixAll),
                                    true,
                                    p,
                                    cx.listener(|this, _, _, cx| {
                                        this.apply_all_doctor_fixes(cx);
                                    }),
                                ))
                            }),
                    ),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .line_height(relative(1.45))
                    .text_color(p.text_muted)
                    .child(t(locale, Key::DoctorHint)),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(p.text_faint)
                    .truncate()
                    .child(meta),
            );

        let summary: AnyElement = if self.doctor_running && self.doctor_findings.is_empty() {
            div()
                .text_size(px(12.5))
                .text_color(p.text_faint)
                .child(t(locale, Key::DoctorRunning))
                .into_any_element()
        } else if self.doctor_ran && self.doctor_findings.is_empty() {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .bg(p.canvas)
                .rounded(px(p.radius + 4.0))
                .px_6()
                .py(px(28.))
                .child(
                    Icon::new(IconName::CircleCheck)
                        .size(px(26.))
                        .text_color(p.success),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text)
                        .child(t(locale, Key::DoctorAllGood)),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(p.text_muted)
                        .child(t(locale, Key::DoctorAllGoodHint)),
                )
                .into_any_element()
        } else if self.doctor_findings.is_empty() {
            div().into_any_element()
        } else {
            let summary_text = t_args(
                locale,
                Key::DoctorSummary,
                &[
                    ("errors", &errors.to_string()),
                    ("warnings", &warnings.to_string()),
                    ("fixable", &fixable.to_string()),
                ],
            );
            let lead_color = if errors > 0 {
                p.danger
            } else if warnings > 0 {
                p.warning
            } else {
                p.info
            };
            div()
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(p.radius + 2.0))
                .bg(p.canvas)
                .px_3()
                .py_2()
                .child(div().size(px(7.)).rounded(px(3.5)).bg(lead_color))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(p.text_muted)
                        .child(summary_text),
                )
                .into_any_element()
        };

        let cards: Vec<AnyElement> = self
            .doctor_findings
            .iter()
            .enumerate()
            .map(|(idx, finding)| {
                let (color, icon_name) = match finding.severity {
                    Severity::Error => (p.danger, IconName::CircleAlert),
                    Severity::Warning => (p.warning, IconName::TriangleAlert),
                    Severity::Info => (p.info, IconName::Info),
                    Severity::Ok => (p.success, IconName::CircleCheck),
                };
                let (title, detail) = finding_copy(locale, finding);
                let fix = finding.fix;
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .rounded(px(p.radius + 4.0))
                    .bg(p.canvas)
                    .px_3()
                    .py(px(11.))
                    .child(
                        div()
                            .pt(px(1.))
                            .child(Icon::new(icon_name).size(px(16.)).text_color(color)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .flex_1()
                            .min_w(px(0.))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text)
                                    .child(title),
                            )
                            .when_some(detail, |el, detail| {
                                el.child(
                                    div()
                                        .text_size(px(12.5))
                                        .line_height(relative(1.45))
                                        .text_color(p.text_muted)
                                        .child(detail),
                                )
                            }),
                    )
                    .when_some(fix, |el, fix| el.child(fix_button(p, locale, idx, fix, cx)))
                    .into_any_element()
            })
            .collect();

        let note = self.doctor_note.clone().map(|note| {
            div()
                .rounded(px(p.radius))
                .bg(tint(p.surface, p.success, 0.10))
                .px_3()
                .py_2()
                .text_size(px(12.5))
                .text_color(p.success)
                .child(note)
                .into_any_element()
        });
        let error = self.doctor_error.clone();

        div()
            .flex()
            .flex_col()
            .gap_4()
            .w_full()
            .child(header)
            .child(summary)
            .when_some(error, |el, error| el.child(notice(error, Tone::Danger, p)))
            .when_some(note, |el, note| el.child(note))
            .child(div().flex().flex_col().gap_2().children(cards))
            .into_any_element()
    }
}

fn fix_button(
    p: Palette,
    locale: Locale,
    idx: usize,
    fix: FixId,
    cx: &mut Context<StudioApp>,
) -> AnyElement {
    let label = t(locale, Key::DoctorFix);
    div()
        .id(SharedString::from(format!("doctor-fix-{idx}")))
        .flex_shrink_0()
        .px_2()
        .py(px(4.))
        .rounded(px(p.radius))
        .bg(p.surface)
        .text_color(p.text_muted)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| s.bg(p.hover).text_color(p.text))
        .role(Role::Button)
        .aria_label(label)
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.apply_doctor_fix(fix, cx);
        }))
        .into_any_element()
}

fn finding_copy(locale: Locale, finding: &Finding) -> (String, Option<String>) {
    let title = |key: Key| t(locale, key).to_owned();
    match &finding.kind {
        FindingKind::EngineMissing => (
            title(Key::DoctorEngineMissing),
            Some(title(Key::DoctorEngineMissingDetail)),
        ),
        FindingKind::EngineOverrideMissing { path } => (
            title(Key::DoctorEngineOverrideMissing),
            Some(t_args(
                locale,
                Key::DoctorOverrideMissingDetail,
                &[("path", path)],
            )),
        ),
        FindingKind::ChromeOverrideMissing { path } => (
            title(Key::DoctorChromeOverrideMissing),
            Some(t_args(
                locale,
                Key::DoctorOverrideMissingDetail,
                &[("path", path)],
            )),
        ),
        FindingKind::CalibreOverrideMissing { path } => (
            title(Key::DoctorCalibreOverrideMissing),
            Some(t_args(
                locale,
                Key::DoctorOverrideMissingDetail,
                &[("path", path)],
            )),
        ),
        FindingKind::RecentMissing { count } => (
            title(Key::DoctorRecentMissing),
            Some(t_args(
                locale,
                Key::DoctorRecentMissingDetail,
                &[("count", &count.to_string())],
            )),
        ),
        FindingKind::OmarchyMissing => (
            title(Key::DoctorOmarchyMissing),
            Some(title(Key::DoctorOmarchyMissingDetail)),
        ),
        FindingKind::AppThemeMissing { theme } => (
            title(Key::DoctorAppThemeMissing),
            Some(t_args(
                locale,
                Key::DoctorAppThemeMissingDetail,
                &[("theme", theme)],
            )),
        ),
        FindingKind::ConfigMissing => (
            title(Key::DoctorConfigMissing),
            Some(title(Key::DoctorConfigMissingDetail)),
        ),
        FindingKind::SourceMissing { path } => (
            title(Key::DoctorSourceMissing),
            Some(t_args(
                locale,
                Key::DoctorSourceMissingDetail,
                &[("path", path)],
            )),
        ),
        FindingKind::NoDocuments => (
            title(Key::DoctorNoDocuments),
            Some(title(Key::DoctorNoDocumentsDetail)),
        ),
        FindingKind::DocumentParseError { file, message } => (
            title(Key::DoctorDocumentParse),
            Some(t_args(
                locale,
                Key::DoctorDocumentParseDetail,
                &[("file", file), ("message", message)],
            )),
        ),
        FindingKind::InvalidDocumentId { file, id } => {
            let shown = if id.trim().is_empty() {
                "—"
            } else {
                id.as_str()
            };
            (
                title(Key::DoctorInvalidId),
                Some(t_args(
                    locale,
                    Key::DoctorInvalidIdDetail,
                    &[("file", file), ("id", shown)],
                )),
            )
        },
        FindingKind::DuplicateDocumentIds { id, files } => (
            title(Key::DoctorDuplicateIds),
            Some(t_args(
                locale,
                Key::DoctorDuplicateIdsDetail,
                &[("id", id), ("files", &files.join(", "))],
            )),
        ),
        FindingKind::DraftsPending { count } => (
            title(Key::DoctorDraftsPending),
            Some(t_args(
                locale,
                Key::DoctorDraftsPendingDetail,
                &[("count", &count.to_string())],
            )),
        ),
    }
}
