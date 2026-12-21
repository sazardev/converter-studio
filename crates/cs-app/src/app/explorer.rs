//! Custom file explorer modal: open an existing notebook, start a new one, or
//! turn a folder of documents into a notebook (in place or copied).

use std::path::{Path, PathBuf};

use super::StudioApp;
use crate::theme::{Palette, tint};
use crate::ui::atoms::{flat_button, flat_input, ghost_button, icon_tile, segment_button};
use crate::ui::molecules::{Tone, notice};
use cs_domain::adopt::find_documents;
use cs_domain::config::CONFIG_FILE;
use cs_domain::project::slugify;
use cs_domain::settings::user_home_dir;
use cs_i18n::{Key, Locale, t, t_args};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, Role, SharedString, div, px};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ExplorerMode {
    Open,
    New,
    Import,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ImportMode {
    Adopt,
    Copy,
}

#[derive(Debug, Clone)]
pub(super) struct ExplorerEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_project: bool,
}

#[derive(Debug, Clone)]
pub(super) struct ExplorerListing {
    pub entries: Vec<ExplorerEntry>,
    pub is_project: bool,
    pub docs: usize,
}

#[derive(Debug, Clone)]
pub(super) struct ExplorerState {
    pub open: bool,
    pub mode: ExplorerMode,
    pub import_mode: ImportMode,
    pub dir: PathBuf,
    pub entries: Vec<ExplorerEntry>,
    pub is_project: bool,
    pub docs: usize,
    pub loading: bool,
    pub busy: bool,
    pub error: Option<String>,
}

impl ExplorerState {
    pub(super) fn new(home: PathBuf) -> Self {
        Self {
            open: false,
            mode: ExplorerMode::Open,
            import_mode: ImportMode::Adopt,
            dir: home,
            entries: Vec::new(),
            is_project: false,
            docs: 0,
            loading: false,
            busy: false,
            error: None,
        }
    }
}

fn docs_count_label(count: usize) -> String {
    if count >= 500 {
        "500+".to_owned()
    } else {
        count.to_string()
    }
}

/// Expand `~` and strip surrounding quotes from a typed folder path.
pub(super) fn expand_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    if trimmed == "~" {
        return user_home_dir().unwrap_or_else(|| PathBuf::from("/"));
    }
    if let Some(rest) = trimmed.strip_prefix("~/")
        && let Some(home) = user_home_dir()
    {
        return home.join(rest);
    }
    PathBuf::from(trimmed)
}

/// List child folders and summarize a directory. Runs on a background worker.
pub(super) fn list_directory(dir: &Path) -> Result<(PathBuf, ExplorerListing), String> {
    let canonical =
        std::fs::canonicalize(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    if !canonical.is_dir() {
        return Err(format!("not a folder: {}", canonical.display()));
    }
    let read =
        std::fs::read_dir(&canonical).map_err(|err| format!("{}: {err}", canonical.display()))?;
    let mut entries = Vec::new();
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let path = entry.path();
        entries.push(ExplorerEntry {
            name,
            is_project: path.join(CONFIG_FILE).is_file(),
            path,
        });
    }
    entries.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
    });
    entries.truncate(400);
    let docs = find_documents(&canonical).len();
    let is_project = canonical.join(CONFIG_FILE).is_file();
    Ok((
        canonical,
        ExplorerListing {
            entries,
            is_project,
            docs,
        },
    ))
}

impl StudioApp {
    pub(super) fn render_explorer(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let locale = self.locale;
        let ex = &self.explorer;
        let busy = ex.busy;
        let close_button: AnyElement = if busy {
            div().into_any_element()
        } else {
            let label = SharedString::from(t(locale, Key::CommonClose));
            div()
                .id("explorer-close")
                .size(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(p.radius))
                .cursor_pointer()
                .hover(move |s| s.bg(p.hover))
                .role(Role::Button)
                .aria_label(label)
                .child(
                    Icon::new(IconName::Close)
                        .size(px(15.))
                        .text_color(p.text_faint),
                )
                .on_click(cx.listener(|this, _, window, cx| this.close_explorer(window, cx)))
                .into_any_element()
        };

        let title_key = match ex.mode {
            ExplorerMode::Open => Key::WelcomeOpenProject,
            ExplorerMode::New => Key::WelcomeNewProject,
            ExplorerMode::Import => Key::WelcomeImportProject,
        };

        let mode_tab = |mode: ExplorerMode, id: &'static str, key: Key| -> AnyElement {
            segment_button(
                id,
                t(locale, key),
                ex.mode == mode,
                p,
                cx.listener(move |this, _, window, cx| {
                    this.set_explorer_mode(mode, window, cx);
                }),
            )
        };
        let tabs = div()
            .flex()
            .items_center()
            .gap(px(1.))
            .bg(p.field)
            .rounded(px(p.radius))
            .p(px(2.))
            .child(mode_tab(
                ExplorerMode::Open,
                "explorer-mode-open",
                Key::ExplorerModeOpen,
            ))
            .child(mode_tab(
                ExplorerMode::New,
                "explorer-mode-new",
                Key::ExplorerModeNew,
            ))
            .child(mode_tab(
                ExplorerMode::Import,
                "explorer-mode-import",
                Key::ExplorerModeImport,
            ));

        let path_bar = div()
            .flex()
            .items_center()
            .gap_2()
            .child(ghost_button(
                "explorer-up",
                t(locale, Key::ExplorerUp),
                p,
                cx.listener(|this, _, window, cx| this.explorer_go_up(window, cx)),
            ))
            .child(ghost_button(
                "explorer-home",
                t(locale, Key::ExplorerHome),
                p,
                cx.listener(|this, _, window, cx| this.explorer_go_home(window, cx)),
            ))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .child(flat_input(&self.explorer_path_input, p)),
            );

        let summary: AnyElement = if ex.loading {
            div()
                .text_size(px(12.))
                .text_color(p.text_faint)
                .child(t(locale, Key::ExplorerLoading))
                .into_any_element()
        } else if ex.is_project {
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_size(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_color(p.accent)
                        .child(
                            Icon::new(IconName::FolderOpen)
                                .size(px(13.))
                                .text_color(p.accent),
                        )
                        .child(t(locale, Key::ExplorerCurrentProject)),
                )
                .child(div().text_color(p.text_faint).child("·"))
                .child(div().text_color(p.text_muted).child(t_args(
                    locale,
                    Key::ExplorerCurrentDocs,
                    &[("count", &docs_count_label(ex.docs))],
                )))
                .into_any_element()
        } else {
            div()
                .flex()
                .items_center()
                .gap_2()
                .text_size(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_color(p.text_muted)
                        .child(
                            Icon::new(IconName::FolderClosed)
                                .size(px(13.))
                                .text_color(p.text_faint),
                        )
                        .child(t(locale, Key::ExplorerCurrentNotProject)),
                )
                .child(div().text_color(p.text_faint).child("·"))
                .child(div().text_color(p.text_muted).child(t_args(
                    locale,
                    Key::ExplorerCurrentDocs,
                    &[("count", &docs_count_label(ex.docs))],
                )))
                .into_any_element()
        };

        let entries: Vec<AnyElement> = ex
            .entries
            .iter()
            .enumerate()
            .map(|(idx, entry)| {
                let path = entry.path.clone();
                let badge = entry.is_project.then(|| {
                    div()
                        .px(px(6.))
                        .py(px(1.))
                        .rounded(px(4.))
                        .bg(tint(p.canvas, p.accent, 0.14))
                        .text_color(p.accent)
                        .text_size(px(10.5))
                        .font_weight(FontWeight::MEDIUM)
                        .child(t(locale, Key::ExplorerProjectBadge))
                });
                let aria = entry.name.clone();
                div()
                    .id(SharedString::from(format!("explorer-entry-{idx}")))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py(px(5.))
                    .rounded(px(p.radius))
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .role(Role::Button)
                    .aria_label(aria)
                    .child(
                        Icon::new(if entry.is_project {
                            IconName::FolderOpen
                        } else {
                            IconName::Folder
                        })
                        .size(px(15.))
                        .text_color(if entry.is_project {
                            p.accent
                        } else {
                            p.text_muted
                        }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .truncate()
                            .text_size(px(13.))
                            .text_color(p.text)
                            .child(entry.name.clone()),
                    )
                    .when_some(badge, |el, badge| el.child(badge))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.navigate_explorer(path.clone(), window, cx);
                    }))
                    .into_any_element()
            })
            .collect();

        let listing: AnyElement = if ex.loading {
            div()
                .flex()
                .items_center()
                .justify_center()
                .py_3()
                .text_size(px(12.5))
                .text_color(p.text_faint)
                .child(t(locale, Key::ExplorerLoading))
                .into_any_element()
        } else if entries.is_empty() {
            div()
                .flex()
                .items_center()
                .justify_center()
                .py_3()
                .text_size(px(12.5))
                .text_color(p.text_faint)
                .child(t(locale, Key::ExplorerEmpty))
                .into_any_element()
        } else {
            div()
                .id("explorer-list")
                .flex_1()
                .min_h(px(140.))
                .max_h(px(290.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap(px(1.))
                .children(entries)
                .into_any_element()
        };

        let mode_panel = self.render_explorer_mode_panel(p, locale, cx);

        let body_error = ex.error.clone().map(|error| notice(error, Tone::Danger, p));

        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .flex()
            .justify_center()
            .items_start()
            .pt(px(58.))
            .child(
                div()
                    .id("explorer-backdrop")
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .size_full()
                    .bg(tint(p.canvas, p.text, 0.18))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.close_explorer(window, cx);
                    })),
            )
            .child(
                div()
                    .id("explorer-panel")
                    .occlude()
                    .w(px(640.))
                    .max_h(px(760.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .bg(p.surface)
                    .rounded(px(p.radius + 4.0))
                    .p_3()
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
                                    .child(icon_tile(
                                        IconName::FolderOpen,
                                        28.,
                                        p.selection,
                                        p.accent,
                                    ))
                                    .child(
                                        div()
                                            .text_size(px(16.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(p.text)
                                            .child(t(locale, title_key)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(tabs)
                                    .child(close_button),
                            ),
                    )
                    .child(path_bar)
                    .child(summary)
                    .child(listing)
                    .when_some(body_error, |el, error| el.child(error))
                    .child(div().flex().flex_col().gap_2().pt_1().child(mode_panel)),
            )
            .into_any_element()
    }

    fn render_explorer_mode_panel(
        &self,
        p: Palette,
        locale: Locale,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let ex = &self.explorer;
        let busy = ex.busy;
        let loading = ex.loading;
        let actions = |primary: AnyElement| -> AnyElement {
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap_2()
                .when(busy, |el| {
                    el.child(
                        div()
                            .text_size(px(12.))
                            .text_color(p.text_faint)
                            .child(t(locale, Key::CommonLoading)),
                    )
                })
                .when(!busy, |el| el.child(primary))
                .into_any_element()
        };

        match ex.mode {
            ExplorerMode::Open => {
                let content: AnyElement = if loading {
                    div().into_any_element()
                } else if ex.is_project {
                    actions(flat_button(
                        "explorer-confirm-open",
                        t(locale, Key::ExplorerOpenAction),
                        true,
                        p,
                        cx.listener(|this, _, window, cx| this.explorer_confirm_open(window, cx)),
                    ))
                } else {
                    notice(t(locale, Key::ExplorerOpenNotProject), Tone::Warning, p)
                };
                content
            },
            ExplorerMode::New => {
                let title_value = self.explorer_title_input.read(cx).value().trim().to_owned();
                let destination = if title_value.is_empty() {
                    None
                } else {
                    Some(ex.dir.join(slugify(&title_value)))
                };
                let destination_line: Option<AnyElement> = destination.map(|path| {
                    div()
                        .text_size(px(11.5))
                        .text_color(p.text_faint)
                        .child(t_args(
                            locale,
                            Key::ExplorerNewDestination,
                            &[("path", &path.display().to_string())],
                        ))
                        .into_any_element()
                });
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text_muted)
                            .child(t(locale, Key::ExplorerNewNameLabel)),
                    )
                    .child(flat_input(&self.explorer_title_input, p))
                    .when_some(destination_line, |el, line| el.child(line))
                    .child(actions(flat_button(
                        "explorer-confirm-new",
                        t(locale, Key::WelcomeNewProjectCreate),
                        true,
                        p,
                        cx.listener(|this, _, window, cx| this.explorer_confirm_new(window, cx)),
                    )))
                    .into_any_element()
            },
            ExplorerMode::Import => {
                let adopt = ex.import_mode == ImportMode::Adopt;
                let segmented = div()
                    .flex()
                    .items_center()
                    .gap(px(1.))
                    .bg(p.field)
                    .rounded(px(p.radius))
                    .p(px(2.))
                    .child(segment_button(
                        "explorer-import-adopt",
                        t(locale, Key::ExplorerImportAdopt),
                        adopt,
                        p,
                        cx.listener(|this, _, _, cx| {
                            this.explorer.import_mode = ImportMode::Adopt;
                            this.explorer.error = None;
                            cx.notify();
                        }),
                    ))
                    .child(segment_button(
                        "explorer-import-copy",
                        t(locale, Key::ExplorerImportCopy),
                        !adopt,
                        p,
                        cx.listener(|this, _, _, cx| {
                            this.explorer.import_mode = ImportMode::Copy;
                            this.explorer.error = None;
                            cx.notify();
                        }),
                    ));
                let hint_key = if adopt {
                    Key::ExplorerImportAdoptHint
                } else {
                    Key::ExplorerImportCopyHint
                };
                let has_docs = ex.docs > 0;
                let already_project_adopt = ex.is_project && adopt;
                let action: AnyElement = if loading || busy {
                    actions(div().into_any_element())
                } else if !has_docs && !already_project_adopt {
                    notice(t(locale, Key::ExplorerImportNoDocs), Tone::Warning, p)
                } else {
                    actions(flat_button(
                        "explorer-confirm-import",
                        t(
                            locale,
                            if adopt {
                                Key::ExplorerImportAdoptAction
                            } else {
                                Key::ExplorerImportCopyAction
                            },
                        ),
                        true,
                        p,
                        cx.listener(|this, _, window, cx| {
                            this.explorer_confirm_import(window, cx);
                        }),
                    ))
                };
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(segmented)
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(gpui_kit::relative(1.45))
                            .text_color(p.text_muted)
                            .child(t(locale, hint_key)),
                    )
                    .when(already_project_adopt, |el| {
                        el.child(
                            div()
                                .text_size(px(11.5))
                                .text_color(p.accent)
                                .child(t(locale, Key::ExplorerImportAlreadyProject)),
                        )
                    })
                    .child(action)
                    .into_any_element()
            },
        }
    }
}
