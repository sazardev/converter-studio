//! Controller actions: project, editor, conversion, history, themes, settings.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::block_editor::{BlockEditor, BlockEditorEvent};
use super::explorer::{ExplorerListing, ExplorerMode, ImportMode, list_directory};
use super::palette::PaletteCommand;
use super::{
    DiagnosticsState, EngineInfo, MAX_EDITOR_FONT, MIN_EDITOR_FONT, OmarchyInfo, OutcomeUi,
    SettingToggle, SettingsPage, StudioApp, View, omarchy_signature,
};
use crate::theme::{Palette, apply_kit_theme};
use crate::util::{format_label, non_empty, open_in_os};
use cs_domain::DomainError;
use cs_domain::adopt::{adopt_folder, import_into_new_project};
use cs_domain::blocks::InlineToggle;
use cs_domain::doctor::{DoctorOptions, FixId, diagnose};
use cs_domain::drafts::DraftStore;
use cs_domain::frontmatter::{
    DocumentEntry, Frontmatter, compose_document, editable_source, render_frontmatter,
};
use cs_domain::history::{
    HistoryStore, HistoryWarning, NewArtifact, NewRevision, Revision, RevisionStatus,
    source_manifest,
};
use cs_domain::memory::Session;
use cs_domain::notebook::{ChapterStatus, NotebookStats, notebook_stats};
use cs_domain::project::{Project, slugify};
use cs_domain::templates::TemplateKind;
use cs_engine::themes::builtin_themes;
use cs_engine::{CancelFlag, ConvertEvent, ConvertRequest, Engine, Format, StreamKind, ThemeList};
use cs_i18n::{Key, Locale, format_duration, t, t_args};
use cs_ui::omarchy::OmarchyTheme;
use cs_ui::{AppTheme, ThemeStore};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Window};

struct OpenedProject {
    project: Project,
    docs: Vec<DocumentEntry>,
    document: Option<(PathBuf, String, bool)>,
    view: String,
    settings_page: String,
    show_overview: bool,
    used_restore: bool,
}

fn same_canonical(saved: &Path, canonical: &Path) -> bool {
    saved == canonical || std::fs::canonicalize(saved).is_ok_and(|path| path == canonical)
}

fn relative_slash_path(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative
        .components()
        .filter_map(|component| match component {
            std::path::Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

impl StudioApp {
    pub(super) fn refresh_engine(&mut self, cx: &mut Context<Self>) {
        let override_path = if self.settings.engine_path.trim().is_empty() {
            None
        } else {
            Some(self.settings.engine_path.trim().to_owned())
        };
        self._side_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let engine = Engine::discover(override_path.as_deref())?;
                    let path = engine.binary().to_string_lossy().into_owned();
                    let version = engine.version()?;
                    Ok::<(String, String), cs_engine::EngineError>((path, version))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok((path, version)) => {
                        this.engine_info = EngineInfo {
                            available: true,
                            path,
                            version,
                            error: None,
                        };
                    },
                    Err(err) => {
                        this.engine_info = EngineInfo {
                            available: false,
                            path: String::new(),
                            version: String::new(),
                            error: Some(err.to_string()),
                        };
                    },
                }
                if this.view == View::Doctor && !this.doctor_running {
                    this.run_doctor(cx);
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn engine(&self) -> Option<Engine> {
        if !self.engine_info.available {
            return None;
        }
        Engine::discover(if self.settings.engine_path.trim().is_empty() {
            None
        } else {
            Some(self.settings.engine_path.trim())
        })
        .ok()
    }

    pub(super) fn set_view(&mut self, view: View, cx: &mut Context<Self>) {
        if self.view == view {
            return;
        }
        if self.view == View::Documents && self.dirty && self.editor.is_some() {
            self.save_document_now(cx);
        }
        self.view = view;
        self.error = None;
        self.confirm_delete_doc = false;
        match view {
            View::History => self.refresh_history(cx),
            View::Themes => self.load_engine_themes(cx),
            View::Doctor => {
                self.doctor_note = None;
                self.doctor_error = None;
                self.doctor_ran = false;
                self.doctor_findings.clear();
                self.run_doctor(cx);
            },
            _ => {},
        }
        self.persist_session();
        cx.notify();
    }

    pub(super) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.project.is_none() {
            return;
        }
        self.palette_open = true;
        self.error = None;
        self.confirm_delete_doc = false;
        let placeholder = t(self.locale, Key::CommandPalettePlaceholder);
        self.palette_query.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.set_placeholder(placeholder, window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    pub(super) fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette_open = false;
        window.blur(cx);
        cx.notify();
    }

    pub(super) fn toggle_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette_open {
            self.close_palette(window, cx);
        } else {
            self.open_palette(window, cx);
        }
    }

    pub(super) fn run_palette_command(
        &mut self,
        command: PaletteCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.palette_open = false;
        window.blur(cx);
        match command {
            PaletteCommand::Overview => self.open_notebook_overview(window, cx),
            PaletteCommand::NewChapter => self.open_new_chapter(window, cx),
            PaletteCommand::Convert => {
                window.blur(cx);
                self.set_view(View::Convert, cx);
            },
            PaletteCommand::History => {
                window.blur(cx);
                self.set_view(View::History, cx);
            },
            PaletteCommand::Themes => {
                window.blur(cx);
                self.set_view(View::Themes, cx);
            },
            PaletteCommand::Doctor => {
                window.blur(cx);
                self.set_view(View::Doctor, cx);
            },
            PaletteCommand::Settings => {
                let page = self.settings_page;
                self.open_settings_page(page, window, cx);
            },
            PaletteCommand::Appearance => {
                self.open_settings_page(SettingsPage::Appearance, window, cx);
            },
            PaletteCommand::Engine => {
                self.open_settings_page(SettingsPage::Engine, window, cx);
            },
            PaletteCommand::ToggleSidebar => {
                self.toggle_sidebar(cx);
            },
            PaletteCommand::Save => self.save_document_now(cx),
            PaletteCommand::Analyze => self.analyze_documents(cx),
            PaletteCommand::Bold => {
                self.toggle_inline_format(InlineToggle::Bold, cx);
                if let Some(editor) = self.editor.clone() {
                    editor.update(cx, |editor, cx| editor.focus_active(window, cx));
                }
            },
            PaletteCommand::Italic => {
                self.toggle_inline_format(InlineToggle::Italic, cx);
                if let Some(editor) = self.editor.clone() {
                    editor.update(cx, |editor, cx| editor.focus_active(window, cx));
                }
            },
            PaletteCommand::InlineCode => {
                self.toggle_inline_format(InlineToggle::Code, cx);
                if let Some(editor) = self.editor.clone() {
                    editor.update(cx, |editor, cx| editor.focus_active(window, cx));
                }
            },
            PaletteCommand::SwitchNotebook => {
                self.open_explorer(ExplorerMode::Open, window, cx);
            },
            PaletteCommand::NewNotebook => {
                self.open_explorer(ExplorerMode::New, window, cx);
            },
            PaletteCommand::ImportFolder => {
                self.open_explorer(ExplorerMode::Import, window, cx);
            },
            PaletteCommand::SwitchLanguage => {
                let next = if self.locale == Locale::En {
                    Locale::Es
                } else {
                    Locale::En
                };
                self.set_language(next, window, cx);
            },
        }
        cx.notify();
    }

    pub(super) fn open_settings_page(
        &mut self,
        page: SettingsPage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.blur(cx);
        self.view = View::Settings;
        self.settings_page = page;
        self.error = None;
        self.confirm_delete_doc = false;
        self.persist_session();
        cx.notify();
    }

    pub(super) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.settings.sidebar_collapsed = !self.settings.sidebar_collapsed;
        let _ = self.settings.save();
        cx.notify();
    }

    pub(super) fn persist_session(&mut self) {
        let root = self
            .project
            .as_ref()
            .map(|project| project.root().to_path_buf());
        self.session.last_project = root.clone();
        self.session.last_document = match (&root, &self.selected_doc) {
            (Some(root), Some(document)) => Some(relative_slash_path(root, document)),
            _ => None,
        };
        self.session.last_view = self.view.session_id().to_owned();
        self.session.last_settings_page = self.settings_page.session_id().to_owned();
        self.session.show_overview = self.view == View::Documents && self.show_book_overview;
        let _ = self.session.save();
    }

    pub(super) fn open_project(
        &mut self,
        root: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let trimmed = root.to_string_lossy().trim().to_owned();
        if trimmed.is_empty() {
            self.error = Some(t(self.locale, Key::WelcomeOpenError).to_owned());
            cx.notify();
            return;
        }
        let root = PathBuf::from(trimmed);
        window.blur(cx);
        if self.dirty
            && self.editor.is_some()
            && let (Some(project), Some(path)) = (self.project.clone(), self.selected_doc.clone())
            && let Some(source) = self.current_source(cx)
        {
            let draft_root = project.root().to_path_buf();
            cx.spawn(async move |_this, cx| {
                cx.background_spawn(async move {
                    if project.write_document(&path, &source).is_ok() {
                        let _ = DraftStore::for_project(&draft_root).remove(&draft_root, &path);
                    }
                })
                .await;
            })
            .detach();
            self.dirty = false;
        }
        self.busy = true;
        self.error = None;
        self.status = t(self.locale, Key::CommonLoading).to_owned();
        cx.notify();

        let restore = self.restore.clone();
        self._open_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let project = Project::open(&root)?;
                    let docs = project.list_documents()?;
                    let matching = restore.as_ref().filter(|session: &&Session| {
                        session
                            .last_project
                            .as_ref()
                            .is_some_and(|saved| same_canonical(saved, project.root()))
                    });
                    let mut view = "documents".to_owned();
                    let mut settings_page = String::new();
                    let mut show_overview = false;
                    let mut target = None;
                    if let Some(session) = matching {
                        if !session.last_view.is_empty() {
                            view = session.last_view.clone();
                        }
                        settings_page = session.last_settings_page.clone();
                        show_overview = session.show_overview;
                        target = session.last_document.as_ref().and_then(|saved| {
                            docs.iter()
                                .find(|doc| {
                                    relative_slash_path(project.root(), &doc.path) == *saved
                                })
                                .map(|doc| doc.path.clone())
                        });
                    }
                    if target.is_none() {
                        target = docs.first().map(|doc| doc.path.clone());
                    }
                    let document = if let Some(path) = target {
                        let disk = project.read_document(&path)?;
                        let draft = DraftStore::for_project(project.root())
                            .read(project.root(), &path)
                            .ok()
                            .flatten();
                        match draft {
                            Some(draft) if draft.content != disk => {
                                Some((path, draft.content, true))
                            },
                            _ => Some((path, disk, false)),
                        }
                    } else {
                        None
                    };
                    Ok::<_, DomainError>(OpenedProject {
                        project,
                        docs,
                        document,
                        view,
                        settings_page,
                        show_overview,
                        used_restore: matching.is_some(),
                    })
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.busy = false;
                match result {
                    Ok(opened) => {
                        this.restore = None;
                        this.settings.touch_recent(opened.project.root());
                        let _ = this.settings.save();
                        let theme = opened.project.config().theme.clone();
                        if !theme.is_empty() {
                            this.convert.theme = theme;
                        }
                        let output = opened.project.config().output.clone();
                        this.output_input.update(cx, |state, cx| {
                            state.set_value(output, window, cx);
                        });
                        this.project = Some(opened.project);
                        this.documents = opened.docs;
                        this.status.clear();
                        this.error = None;
                        this.history.clear();
                        this.selected_revision = None;
                        this.confirm_delete_doc = false;
                        this.diagnostics = DiagnosticsState::Hidden;
                        this.editor = None;
                        this.subscriptions.clear();
                        this.dirty = false;
                        this.draft_recovered = false;
                        this.selected_doc = None;
                        this.show_book_overview = false;
                        this.doc_meta = None;
                        this.doc_header.clear();
                        this.editor_words = 0;
                        this.edit_generation = 0;
                        this.renaming_chapter = false;
                        if let Some((path, content, recovered)) = opened.document {
                            this.mount_editor(window, cx, path, &content);
                            if recovered {
                                this.dirty = true;
                                this.draft_recovered = true;
                            }
                        } else {
                            this.show_book_overview = true;
                        }
                        if opened.used_restore {
                            let view = View::from_session(&opened.view);
                            this.view = view;
                            if view == View::Documents && opened.show_overview {
                                this.show_book_overview = true;
                            }
                            if view == View::Settings {
                                this.settings_page =
                                    SettingsPage::from_session(&opened.settings_page);
                            }
                        } else {
                            this.view = View::Documents;
                        }
                        match this.view {
                            View::History => this.refresh_history(cx),
                            View::Themes => this.load_engine_themes(cx),
                            View::Doctor => {
                                this.doctor_note = None;
                                this.doctor_error = None;
                                this.doctor_ran = false;
                                this.doctor_findings.clear();
                                this.run_doctor(cx);
                            },
                            _ => {},
                        }
                        this.persist_session();
                    },
                    Err(err) => {
                        this.error =
                            Some(format!("{}: {err}", t(this.locale, Key::WelcomeOpenError)));
                        this.status.clear();
                    },
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn mount_editor(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        path: PathBuf,
        content: &str,
    ) {
        window.blur(cx);
        let (meta, header, body) = match editable_source(content) {
            Ok(source) => (source.frontmatter, source.header, source.body),
            Err(_) => (None, String::new(), content.to_owned()),
        };
        let palette = Palette::from_theme(&self.theme);
        let locale = self.locale;
        let font_size = self.editor_font_size();
        let chapter_title = meta
            .as_ref()
            .map(|meta| meta.title.clone())
            .filter(|title| !title.trim().is_empty());
        let editor = cx.new(|cx| {
            BlockEditor::new(
                window,
                cx,
                &body,
                chapter_title.as_deref(),
                palette,
                locale,
                font_size,
            )
        });
        let sub = cx.subscribe(
            &editor,
            |this: &mut Self, _editor, event: &BlockEditorEvent, cx| {
                let BlockEditorEvent::Changed { words } = event;
                this.on_editor_changed(*words, cx);
            },
        );
        self.subscriptions.clear();
        self.subscriptions.push(sub);
        self.show_book_overview = false;
        self.selected_doc = Some(path);
        let words = editor.read(cx).word_count();
        self.editor = Some(editor);
        self.dirty = false;
        self.draft_recovered = false;
        self.confirm_delete_doc = false;
        self.diagnostics = DiagnosticsState::Hidden;
        self.doc_meta = meta;
        self.doc_header = header;
        self.editor_words = words;
        self.edit_generation = 0;
        self.renaming_chapter = false;
    }

    fn editor_font_size(&self) -> f32 {
        self.settings
            .editor_font_size
            .clamp(MIN_EDITOR_FONT, MAX_EDITOR_FONT) as f32
    }

    pub(super) fn selected_entry(&self) -> Option<&DocumentEntry> {
        let selected = self.selected_doc.as_ref()?;
        self.documents.iter().find(|doc| &doc.path == selected)
    }

    pub(super) fn selected_title(&self) -> Option<String> {
        if let Some(meta) = &self.doc_meta
            && !meta.title.trim().is_empty()
        {
            return Some(meta.title.clone());
        }
        let entry = self.selected_entry()?;
        if entry.title.trim().is_empty() {
            Some(entry.file_name.clone())
        } else {
            Some(entry.title.clone())
        }
    }

    pub(super) fn selected_status(&self) -> ChapterStatus {
        let raw = self
            .doc_meta
            .as_ref()
            .map(|meta| meta.status.as_str())
            .or_else(|| self.selected_entry().map(|entry| entry.status.as_str()))
            .unwrap_or_default();
        ChapterStatus::from_raw(raw)
    }

    pub(super) fn notebook_stats(&self) -> NotebookStats {
        notebook_stats(&self.documents)
    }

    pub(super) fn current_body(&self, cx: &Context<Self>) -> Option<String> {
        self.editor
            .as_ref()
            .map(|editor| editor.read(cx).body_markdown())
    }

    pub(super) fn current_source(&self, cx: &Context<Self>) -> Option<String> {
        let body = self.current_body(cx)?;
        Some(compose_document(&self.doc_header, &body))
    }

    fn ensure_meta(&mut self) {
        if self.doc_meta.is_some() {
            return;
        }
        let Some(entry) = self.selected_entry().cloned() else {
            return;
        };
        let status = if entry.status.trim().is_empty() {
            "Draft".to_owned()
        } else {
            entry.status
        };
        self.doc_meta = Some(Frontmatter {
            id: entry.id,
            title: entry.title,
            status,
            ..Frontmatter::default()
        });
    }

    fn refresh_header(&mut self) {
        if let Some(meta) = &self.doc_meta
            && let Ok(header) = render_frontmatter(meta)
        {
            self.doc_header = header;
        }
    }

    pub(super) fn on_editor_changed(&mut self, words: usize, cx: &mut Context<Self>) {
        self.editor_words = words;
        self.dirty = true;
        self.edit_generation = self.edit_generation.wrapping_add(1);
        let generation = self.edit_generation;
        let draft_path = self.selected_doc.clone();
        self._draft_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(320))
                .await;
            let payload = this.update(cx, |this, cx| {
                if this.edit_generation != generation
                    || !this.dirty
                    || this.selected_doc != draft_path
                {
                    return None;
                }
                let project = this.project.clone()?;
                let path = this.selected_doc.clone()?;
                let source = this.current_source(cx)?;
                Some((project.root().to_path_buf(), path, source))
            });
            let Ok(Some((root, path, source))) = payload else {
                return;
            };
            let _ = cx
                .background_spawn(async move {
                    let store = DraftStore::for_project(&root);
                    let _ = store.write(&root, &path, &source);
                })
                .await;
        }));
        if self.settings.autosave {
            let path = self.selected_doc.clone();
            self._autosave_task = Some(cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(900))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.dirty
                        && this.edit_generation == generation
                        && this.editor.is_some()
                        && this.selected_doc == path
                    {
                        this.save_document_now(cx);
                    }
                });
            }));
        }
        cx.notify();
    }

    pub(super) fn open_notebook_overview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.blur(cx);
        if self.dirty && self.selected_doc.is_some() && self.editor.is_some() {
            self.save_document_now(cx);
        }
        self.view = View::Documents;
        self.show_book_overview = true;
        self.error = None;
        self.confirm_delete_doc = false;
        self.renaming_chapter = false;
        self.persist_session();
        cx.notify();
    }

    pub(super) fn open_new_chapter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_notebook_overview(window, cx);
        self.new_title_input
            .update(cx, |state, cx| state.focus(window, cx));
        cx.notify();
    }

    pub(super) fn select_document(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.selected_doc.as_ref() == Some(&path) && self.editor.is_some() {
            window.blur(cx);
            self.view = View::Documents;
            self.show_book_overview = false;
            self.error = None;
            self.persist_session();
            cx.notify();
            return;
        }
        window.blur(cx);
        let Some(project) = self.project.clone() else {
            return;
        };
        let pending_save = if self.dirty {
            self.selected_doc.clone().zip(self.current_source(cx))
        } else {
            None
        };
        self.error = None;
        self._side_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let store = DraftStore::for_project(project.root());
                    if let Some((current_path, source)) = pending_save {
                        project.write_document(&current_path, &source)?;
                        let _ = store.remove(project.root(), &current_path);
                    }
                    let disk = project.read_document(&path)?;
                    let (content, recovered) =
                        match store.read(project.root(), &path).ok().flatten() {
                            Some(draft) if draft.content != disk => (draft.content, true),
                            _ => (disk, false),
                        };
                    let docs = project.list_documents()?;
                    Ok::<(Vec<DocumentEntry>, PathBuf, String, bool), DomainError>((
                        docs, path, content, recovered,
                    ))
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                match result {
                    Ok((docs, path, content, recovered)) => {
                        this.documents = docs;
                        this.view = View::Documents;
                        this.mount_editor(window, cx, path, &content);
                        if recovered {
                            this.dirty = true;
                            this.draft_recovered = true;
                        }
                        this.persist_session();
                    },
                    Err(err) => {
                        this.error = Some(format!(
                            "{}: {err}",
                            t(this.locale, Key::DocumentsMissingFile)
                        ));
                    },
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn create_chapter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        let typed = self.new_title_input.read(cx).value().trim().to_owned();
        let template = self.template;
        let locale = self.locale;
        let pending_save = if self.dirty {
            self.selected_doc.clone().zip(self.current_source(cx))
        } else {
            None
        };
        self.error = None;
        self._side_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    if let Some((current_path, source)) = pending_save {
                        project.write_document(&current_path, &source)?;
                        let _ = DraftStore::for_project(project.root())
                            .remove(project.root(), &current_path);
                    }
                    let title = if typed.is_empty() {
                        let number = project.next_id()?.major.to_string();
                        t_args(locale, Key::ChapterDefaultTitle, &[("number", &number)])
                    } else {
                        typed
                    };
                    let created = project.create_chapter(&title, template, locale)?;
                    let content = project.read_document(&created.path)?;
                    let docs = project.list_documents()?;
                    Ok::<(Vec<DocumentEntry>, PathBuf, String), DomainError>((
                        docs,
                        created.path,
                        content,
                    ))
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                match result {
                    Ok((docs, path, content)) => {
                        this.documents = docs;
                        this.view = View::Documents;
                        this.new_title_input
                            .update(cx, |state, cx| state.set_value("", window, cx));
                        this.mount_editor(window, cx, path, &content);
                        this.persist_session();
                    },
                    Err(err) => this.error = Some(err.to_string()),
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn start_rename_chapter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(title) = self.selected_title() else {
            return;
        };
        self.renaming_chapter = true;
        self.rename_title_input.update(cx, |state, cx| {
            state.set_value(title, window, cx);
            state.focus(window, cx);
        });
        cx.notify();
    }

    pub(super) fn cancel_rename_chapter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.blur(cx);
        self.renaming_chapter = false;
        cx.notify();
    }

    pub(super) fn apply_rename_chapter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.renaming_chapter {
            return;
        }
        let new_title = self.rename_title_input.read(cx).value().trim().to_owned();
        if new_title.is_empty() {
            return;
        }
        let old_title = self.selected_title().unwrap_or_default();
        if new_title != old_title {
            self.ensure_meta();
            if let Some(meta) = &mut self.doc_meta {
                meta.title.clone_from(&new_title);
            }
            self.refresh_header();
            if let Some(editor) = self.editor.clone() {
                editor.update(cx, |editor, cx| {
                    editor.rename_heading(&old_title, &new_title, window, cx);
                });
                self.editor_words = editor.read(cx).word_count();
            }
        }
        window.blur(cx);
        self.renaming_chapter = false;
        self.save_document_now(cx);
    }

    pub(super) fn set_chapter_status(&mut self, status: ChapterStatus, cx: &mut Context<Self>) {
        self.ensure_meta();
        if let Some(meta) = &mut self.doc_meta {
            meta.status = status.canonical().to_owned();
        }
        self.refresh_header();
        self.save_document_now(cx);
    }

    pub(super) fn move_chapter(&mut self, delta: i32, cx: &mut Context<Self>) {
        if let Some(path) = self.selected_doc.clone() {
            self.move_chapter_path(path, delta, cx);
        }
    }

    pub(super) fn move_chapter_path(&mut self, path: PathBuf, delta: i32, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        let pending_save = if self.dirty {
            self.selected_doc.clone().zip(self.current_source(cx))
        } else {
            None
        };
        let generation = self.edit_generation;
        self.error = None;
        let task_path = path.clone();
        self._side_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    if let Some((current_path, source)) = pending_save {
                        project.write_document(&current_path, &source)?;
                    }
                    project.move_document(&task_path, delta)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(docs) => {
                        this.documents = docs;
                        if this.selected_doc.as_ref() == Some(&path) {
                            if this.edit_generation == generation {
                                this.dirty = false;
                            }
                            if let Some(new_id) = this
                                .documents
                                .iter()
                                .find(|doc| doc.path == path)
                                .map(|doc| doc.id.clone())
                            {
                                this.ensure_meta();
                                if let Some(meta) = &mut this.doc_meta {
                                    meta.id = new_id;
                                }
                                this.refresh_header();
                            }
                        }
                        this.status = t(this.locale, Key::DocumentsSaved).to_owned();
                    },
                    Err(err) => this.error = Some(err.to_string()),
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn delete_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = self.selected_doc.clone() else {
            return;
        };
        if !self.confirm_delete_doc {
            self.confirm_delete_doc = true;
            cx.notify();
            return;
        }
        let Some(project) = self.project.clone() else {
            return;
        };
        self.confirm_delete_doc = false;
        self.error = None;
        self._side_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    project.delete_document(&path)?;
                    let _ = DraftStore::for_project(project.root()).remove(project.root(), &path);
                    let docs = project.list_documents()?;
                    let first = match docs.first() {
                        Some(doc) => Some((doc.path.clone(), project.read_document(&doc.path)?)),
                        None => None,
                    };
                    Ok::<(Vec<DocumentEntry>, Option<(PathBuf, String)>), DomainError>((
                        docs, first,
                    ))
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                match result {
                    Ok((docs, first)) => {
                        this.documents = docs;
                        if let Some((path, content)) = first {
                            this.mount_editor(window, cx, path, &content);
                        } else {
                            this.show_book_overview = true;
                            this.selected_doc = None;
                            this.editor = None;
                            this.subscriptions.clear();
                            this.dirty = false;
                            this.doc_meta = None;
                            this.doc_header.clear();
                            this.editor_words = 0;
                            this.renaming_chapter = false;
                        }
                        this.persist_session();
                    },
                    Err(err) => this.error = Some(err.to_string()),
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn save_document(&mut self, _window: &Window, cx: &mut Context<Self>) {
        self.save_document_now(cx);
    }

    pub(super) fn save_document_now(&mut self, cx: &mut Context<Self>) {
        let (Some(project), Some(path), Some(editor)) = (
            self.project.clone(),
            self.selected_doc.clone(),
            self.editor.clone(),
        ) else {
            return;
        };
        let body = editor.read(cx).body_markdown();
        let source = compose_document(&self.doc_header, &body);
        let generation = self.edit_generation;
        let root = project.root().to_path_buf();
        self.error = None;
        self.status = t(self.locale, Key::DocumentsSaving).to_owned();
        cx.notify();
        self._save_task = Some(cx.spawn(async move |this, cx| {
            let task_path = path.clone();
            let result = cx
                .background_spawn(async move {
                    project.write_document(&task_path, &source)?;
                    let docs = project.list_documents()?;
                    Ok::<_, DomainError>(docs)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(docs) => {
                        this.documents = docs;
                        if this.selected_doc.as_ref() == Some(&path)
                            && this.edit_generation == generation
                        {
                            this.dirty = false;
                            this.draft_recovered = false;
                            this._draft_task = None;
                            let draft_path = path.clone();
                            let draft_root = root.clone();
                            this._draft_task = Some(cx.spawn(async move |_this, cx| {
                                cx.background_spawn(async move {
                                    let _ = DraftStore::for_project(&draft_root)
                                        .remove(&draft_root, &draft_path);
                                })
                                .await;
                            }));
                        }
                        this.status = t(this.locale, Key::DocumentsSaved).to_owned();
                    },
                    Err(err) => {
                        this.status.clear();
                        this.error = Some(format!(
                            "{}: {err}",
                            t(this.locale, Key::DocumentsSaveError)
                        ));
                    },
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn toggle_inline_format(&mut self, toggle: InlineToggle, cx: &mut Context<Self>) {
        if let Some(editor) = self.editor.clone() {
            editor.update(cx, |editor, cx| {
                editor.toggle_inline_format(toggle, cx);
            });
        }
    }

    pub(super) fn adjust_editor_font(&mut self, delta: i32, cx: &mut Context<Self>) {
        let current = i32::try_from(self.settings.editor_font_size).unwrap_or(17);
        let min = i32::try_from(MIN_EDITOR_FONT).unwrap_or(13);
        let max = i32::try_from(MAX_EDITOR_FONT).unwrap_or(24);
        let next = (current + delta).clamp(min, max);
        self.settings.editor_font_size = u32::try_from(next).unwrap_or(17);
        let _ = self.settings.save();
        let size = self.editor_font_size();
        if let Some(editor) = self.editor.clone() {
            editor.update(cx, |editor, cx| editor.set_font_size(size, cx));
        }
        cx.notify();
    }

    pub(super) fn set_template(&mut self, template: TemplateKind, cx: &mut Context<Self>) {
        self.template = template;
        cx.notify();
    }

    pub(super) fn publish_document(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        if !self.dirty || self.editor.is_none() {
            self.set_view(View::Convert, cx);
            return;
        }
        let (Some(path), Some(editor)) = (self.selected_doc.clone(), self.editor.clone()) else {
            return;
        };
        let body = editor.read(cx).body_markdown();
        let source = compose_document(&self.doc_header, &body);
        let generation = self.edit_generation;
        let root = project.root().to_path_buf();
        self.error = None;
        self._save_task = Some(cx.spawn(async move |this, cx| {
            let task_path = path.clone();
            let result = cx
                .background_spawn(async move {
                    project.write_document(&task_path, &source)?;
                    let docs = project.list_documents()?;
                    Ok::<_, DomainError>(docs)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(docs) => {
                        this.documents = docs;
                        if this.selected_doc.as_ref() == Some(&path)
                            && this.edit_generation == generation
                        {
                            this.dirty = false;
                            this.draft_recovered = false;
                            this._draft_task = None;
                            let draft_path = path.clone();
                            let draft_root = root.clone();
                            this._draft_task = Some(cx.spawn(async move |_this, cx| {
                                cx.background_spawn(async move {
                                    let _ = DraftStore::for_project(&draft_root)
                                        .remove(&draft_root, &draft_path);
                                })
                                .await;
                            }));
                        }
                        this.status = t(this.locale, Key::DocumentsSaved).to_owned();
                        this.set_view(View::Convert, cx);
                    },
                    Err(err) => {
                        this.status.clear();
                        this.error = Some(format!(
                            "{}: {err}",
                            t(this.locale, Key::DocumentsSaveError)
                        ));
                    },
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn analyze_documents(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        let Some(engine) = self.engine() else {
            self.diagnostics =
                DiagnosticsState::Failed(t(self.locale, Key::EngineNotFound).to_owned());
            cx.notify();
            return;
        };
        let pending_save = if self.dirty {
            self.selected_doc.clone().zip(self.current_source(cx))
        } else {
            None
        };
        let pending_path = pending_save.as_ref().map(|(path, _)| path.clone());
        let generation = self.edit_generation;
        self._side_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let mut docs = None;
                    if let Some((path, source)) = pending_save {
                        project.write_document(&path, &source)?;
                        let _ =
                            DraftStore::for_project(project.root()).remove(project.root(), &path);
                        docs = Some(project.list_documents()?);
                    }
                    let cancel = CancelFlag::new();
                    let report =
                        engine.analyze(&project, &cs_engine::AnalyzeOptions::default(), &cancel);
                    Ok::<_, DomainError>((docs, report))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok((docs, report)) => {
                        if let Some(docs) = docs {
                            this.documents = docs;
                            if this.selected_doc == pending_path
                                && this.edit_generation == generation
                            {
                                this.dirty = false;
                                this.draft_recovered = false;
                            }
                        }
                        this.diagnostics = match report {
                            Ok(report) => DiagnosticsState::Loaded(report),
                            Err(err) => DiagnosticsState::Failed(err.to_string()),
                        };
                    },
                    Err(err) => this.diagnostics = DiagnosticsState::Failed(err.to_string()),
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn refresh_history(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            self.history.clear();
            return;
        };
        self._side_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let store = HistoryStore::open(project.root())?;
                    store.list_revisions()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(revisions) => {
                        if this.selected_revision.is_none()
                            || !revisions
                                .iter()
                                .any(|r| Some(r.id) == this.selected_revision)
                        {
                            this.selected_revision = revisions.first().map(|r| r.id);
                        }
                        this.history = revisions;
                    },
                    Err(err) => this.error = Some(err.to_string()),
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn load_engine_themes(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            self.engine_themes = builtin_themes();
            self.engine_custom_themes.clear();
            return;
        };
        let Some(engine) = self.engine() else { return };
        let root = project.root().to_path_buf();
        self._side_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let cancel = CancelFlag::new();
                    engine.theme_list(&root, &cancel)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Ok(ThemeList { builtin, custom }) = result {
                    this.engine_themes = builtin;
                    this.engine_custom_themes = custom;
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn start_convert(&mut self, cx: &mut Context<Self>) {
        if self.convert.running {
            return;
        }
        let Some(project) = self.project.clone() else {
            self.convert.error = Some(t(self.locale, Key::ConvertNotProject).to_owned());
            cx.notify();
            return;
        };
        let Some(engine) = self.engine() else {
            self.convert.error = Some(t(self.locale, Key::EngineNotFound).to_owned());
            cx.notify();
            return;
        };
        let mut formats = Vec::new();
        if self.convert.pdf {
            formats.push(Format::Pdf);
        }
        if self.convert.epub {
            formats.push(Format::Epub);
        }
        if self.convert.kindle {
            formats.push(Format::Kindle);
        }
        if formats.is_empty() {
            self.convert.error = Some(t(self.locale, Key::ConvertSelectFormat).to_owned());
            cx.notify();
            return;
        }
        let output = self.output_input.read(cx).value().trim().to_string();
        let settings = self.settings.clone();
        let theme = if self.convert.theme.trim().is_empty() {
            None
        } else {
            Some(self.convert.theme.clone())
        };
        let request = ConvertRequest {
            formats,
            output: if output.is_empty() {
                None
            } else {
                Some(output)
            },
            theme,
            fast: self.convert.fast,
            allow_network_fonts: self.convert.allow_network_fonts,
            kindle_extension: if self.convert.kindle && self.convert.kindle_azw3 {
                Some("azw3".to_owned())
            } else {
                None
            },
            chrome_path: non_empty(&settings.chrome_path),
            calibre_path: non_empty(&settings.calibre_path),
            ..ConvertRequest::default()
        };
        let cancel = CancelFlag::new();
        let locale = self.locale;
        self.convert.running = true;
        self.convert.cancel = Some(cancel.clone());
        self.convert.error = None;
        self.convert.logs.clear();
        self.convert.outcomes.clear();
        self.convert.status = t(locale, Key::ConvertStagePreparing).to_owned();
        cx.notify();

        let (tx, rx) = async_channel::unbounded::<ConvertEvent>();
        let max_versions = self.settings.history_max_versions;
        let engine_version = self.engine_info.version.clone();

        self._convert_task = Some(cx.spawn(async move |this, cx| {
            let background = cx
                .background_spawn(async move {
                    let outcome = {
                        let mut emit = |event: ConvertEvent| {
                            let _ = tx.try_send(event);
                        };
                        engine.convert(&project, &request, &cancel, Some(&mut emit))
                    };
                    drop(tx);

                    let mut history_error = None;
                    let mut recorded_history = None;
                    match outcome {
                        Ok(outcome) => {
                            let status = if outcome.cancelled {
                                RevisionStatus::Cancelled
                            } else if outcome.outputs.iter().all(|o| o.result.is_ok()) {
                                RevisionStatus::Success
                            } else {
                                RevisionStatus::Failed
                            };
                            let mut artifacts = Vec::new();
                            let mut warnings = Vec::new();
                            let mut documents = 0_u32;
                            let mut duration_ms = 0_u64;
                            let mut formats = Vec::new();
                            for item in &outcome.outputs {
                                formats.push(item.format.as_str().to_owned());
                                duration_ms += item.duration_ms;
                                if let Ok(result) = &item.result {
                                    documents = documents.max(result.documents as u32);
                                    for warning in &result.warnings {
                                        warnings.push(HistoryWarning {
                                            check: warning.check.clone(),
                                            message: warning.message.clone(),
                                        });
                                    }
                                    for output in &result.outputs {
                                        let output_path = Path::new(&output.path).to_path_buf();
                                        artifacts.push(NewArtifact {
                                            format: output.format.clone(),
                                            original_path: output_path.clone(),
                                            source_path: output_path,
                                        });
                                    }
                                }
                            }
                            let config_snapshot = std::fs::read_to_string(project.config_path())
                                .unwrap_or_else(|_| project.config().to_yaml().unwrap_or_default());
                            let manifest = source_manifest(project.root(), &project.source_dir());
                            let note = if status == RevisionStatus::Failed {
                                outcome
                                    .outputs
                                    .iter()
                                    .find_map(|o| o.result.as_ref().err().cloned())
                                    .unwrap_or_default()
                            } else {
                                String::new()
                            };
                            let new_revision = NewRevision {
                                status,
                                formats,
                                documents,
                                duration_ms,
                                theme: request.theme.clone().unwrap_or_default(),
                                config_snapshot,
                                source_manifest: manifest,
                                warnings,
                                engine_version,
                                note,
                                artifacts,
                            };
                            let record = (|| -> Result<Vec<Revision>, DomainError> {
                                let mut store = HistoryStore::open(project.root())?;
                                store.record_revision(new_revision)?;
                                let _ = store.prune(max_versions);
                                store.list_revisions()
                            })();
                            match record {
                                Ok(revisions) => recorded_history = Some(revisions),
                                Err(err) => history_error = Some(err.to_string()),
                            }
                            Some(outcome)
                        },
                        Err(err) => {
                            history_error = Some(err.to_string());
                            None
                        },
                    };
                    (recorded_history, history_error)
                })
                .await;

            while let Ok(event) = rx.recv().await {
                let _ = this.update(cx, |this, cx| {
                    this.apply_convert_event(event);
                    cx.notify();
                });
            }

            let _ = this.update(cx, |this, cx| {
                this.convert.running = false;
                this.convert.cancel = None;
                let (history, history_error) = background;
                if let Some(revisions) = history {
                    this.selected_revision = revisions.first().map(|r| r.id);
                    this.history = revisions;
                }
                if let Some(err) = history_error
                    && this.convert.error.is_none()
                {
                    this.convert.error = Some(err);
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn apply_convert_event(&mut self, event: ConvertEvent) {
        let locale = self.locale;
        match event {
            ConvertEvent::FormatStarted { format, .. } => {
                let label = format_label(format);
                self.convert.status =
                    t_args(locale, Key::ConvertStageRunning, &[("format", label)]);
            },
            ConvertEvent::FormatLog {
                format,
                stream,
                line,
            } => {
                if line.trim().is_empty() {
                    return;
                }
                if matches!(stream, StreamKind::Stderr) || self.convert.logs.len() < 4 {
                    let prefix = match stream {
                        StreamKind::Stdout => format.as_str(),
                        StreamKind::Stderr => "!",
                    };
                    self.convert.logs.push(format!("{prefix}: {line}"));
                    if self.convert.logs.len() > 400 {
                        self.convert.logs.drain(0..100);
                    }
                }
            },
            ConvertEvent::FormatFinished {
                format,
                output_path,
                result,
                duration_ms,
            } => {
                let outcome = match result {
                    Ok(build) => OutcomeUi {
                        format: format.as_str().to_owned(),
                        ok: true,
                        path: output_path.to_string_lossy().into_owned(),
                        duration_ms,
                        warnings: build
                            .warnings
                            .iter()
                            .map(|w| format!("[{}] {}", w.check, w.message))
                            .collect(),
                        error: None,
                    },
                    Err(err) => OutcomeUi {
                        format: format.as_str().to_owned(),
                        ok: false,
                        path: output_path.to_string_lossy().into_owned(),
                        duration_ms,
                        warnings: Vec::new(),
                        error: Some(err),
                    },
                };
                if outcome.ok {
                    let label = format_label(format);
                    let duration = format_duration(locale, duration_ms);
                    self.convert.status = t_args(
                        locale,
                        Key::ConvertCompleted,
                        &[("format", label), ("duration", &duration)],
                    );
                } else {
                    self.convert.status = t(locale, Key::ConvertFailed).to_owned();
                }
                self.convert.outcomes.push(outcome);
            },
            ConvertEvent::Finished { cancelled } => {
                self.convert.running = false;
                self.convert.cancel = None;
                if cancelled {
                    self.convert.status = t(locale, Key::CommonCancelled).to_owned();
                }
            },
        }
    }

    pub(super) fn cancel_convert(&mut self, cx: &mut Context<Self>) {
        if let Some(cancel) = &self.convert.cancel {
            cancel.cancel();
            self.convert.status = t(self.locale, Key::CommonCancelled).to_owned();
            cx.notify();
        }
    }

    fn apply_theme(&mut self, theme: AppTheme, cx: &mut Context<Self>) {
        self.theme = theme.clone();
        if let Some(slot) = self
            .app_themes
            .iter_mut()
            .find(|entry| entry.name == theme.name)
        {
            *slot = theme.clone();
        } else if AppTheme::is_reserved_name(&theme.name) {
            self.app_themes.push(theme.clone());
        }
        apply_kit_theme(cx, &theme);
        let palette = Palette::from_theme(&theme);
        if let Some(editor) = self.editor.clone() {
            editor.update(cx, |editor, cx| editor.set_palette(palette, cx));
        }
        cx.notify();
    }

    pub(super) fn select_app_theme(&mut self, name: &str, cx: &mut Context<Self>) {
        let theme = self.theme_store.resolve(name);
        self.settings.app_theme = theme.name.clone();
        let _ = self.settings.save();
        if theme.name == cs_ui::omarchy::OMARCHY_THEME_NAME {
            let current = OmarchyTheme::load_current().ok();
            self.last_omarchy_sig = current.as_ref().map(omarchy_signature);
            self.omarchy_info = Some(OmarchyInfo::from_theme(current.as_ref()));
        }
        self.apply_theme(theme, cx);
    }

    pub(super) fn reload_omarchy(&mut self, cx: &mut Context<Self>) {
        let current = OmarchyTheme::load_current();
        self.last_omarchy_sig = current.as_ref().ok().map(omarchy_signature);
        self.omarchy_info = Some(OmarchyInfo::from_theme(current.as_ref().ok()));
        let theme = match current {
            Ok(theme) => theme.app_theme(),
            Err(_) => cs_ui::omarchy::current_app_theme(),
        };
        if let Some(slot) = self
            .app_themes
            .iter_mut()
            .find(|entry| entry.name == cs_ui::omarchy::OMARCHY_THEME_NAME)
        {
            *slot = theme.clone();
        }
        if self.settings.app_theme == cs_ui::omarchy::OMARCHY_THEME_NAME {
            self.apply_theme(theme, cx);
        } else {
            cx.notify();
        }
    }

    pub(super) fn watch_omarchy(&mut self, cx: &mut Context<Self>) {
        self._omarchy_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(2200))
                    .await;
                let observing = this.update(cx, |this, _| this.settings.app_theme == "omarchy");
                let Ok(observing) = observing else {
                    break;
                };
                if !observing {
                    continue;
                }
                let (signature, theme, info) = cx
                    .background_spawn(async move {
                        match OmarchyTheme::load_current() {
                            Ok(theme) => {
                                let signature = Some(omarchy_signature(&theme));
                                let app_theme = theme.app_theme();
                                let info = OmarchyInfo::from_theme(Some(&theme));
                                (signature, app_theme, info)
                            },
                            Err(_) => {
                                let app_theme = cs_ui::omarchy::current_app_theme();
                                (None, app_theme, OmarchyInfo::from_theme(None))
                            },
                        }
                    })
                    .await;
                let alive = this
                    .update(cx, |this, cx| {
                        this.omarchy_info = Some(info);
                        let changed = this.last_omarchy_sig != signature;
                        this.last_omarchy_sig = signature;
                        if changed && this.settings.app_theme == "omarchy" {
                            this.apply_theme(theme, cx);
                        }
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        }));
    }

    pub(super) fn duplicate_active_theme(&mut self, cx: &mut Context<Self>) {
        let mut copy = self.theme.clone();
        let base = copy.name.trim_end_matches("-custom").to_owned();
        let mut n = 1;
        loop {
            let candidate = format!("{base}-custom{n}");
            if self.app_themes.iter().all(|t| t.name != candidate) {
                copy.name = candidate;
                break;
            }
            n += 1;
        }
        copy.label = format!("{} copy", self.theme.label);
        if self.theme_store.save_custom(&copy).is_ok() {
            self.app_themes = self.theme_store.list_all();
            self.select_app_theme(&copy.name, cx);
        } else {
            self.error = Some("could not save custom theme".to_owned());
            cx.notify();
        }
    }

    pub(super) fn delete_active_custom_theme(&mut self, cx: &mut Context<Self>) {
        let name = self.theme.name.clone();
        if AppTheme::is_reserved_name(&name) {
            return;
        }
        let _ = self.theme_store.delete_custom(&name);
        self.app_themes = self.theme_store.list_all();
        self.select_app_theme("paper", cx);
        self.error = None;
    }

    pub(super) fn toggle_setting(
        &mut self,
        key: SettingToggle,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match key {
            SettingToggle::Autosave => self.settings.autosave = !self.settings.autosave,
        }
        let _ = self.settings.save();
        cx.notify();
    }

    pub(super) fn set_language(
        &mut self,
        locale: Locale,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.locale == locale {
            return;
        }
        self.locale = locale;
        self.settings.set_locale(locale);
        let _ = self.settings.save();
        self.status.clear();
        let chapter_placeholder = t(locale, Key::NotebookChapterTitlePlaceholder);
        let rename_placeholder = t(locale, Key::EditorRenamePlaceholder);
        let engine_placeholder = t(locale, Key::SettingsEngineAutoPlaceholder);
        let palette_placeholder = t(locale, Key::CommandPalettePlaceholder);
        let explorer_path_placeholder = t(locale, Key::ExplorerPathPlaceholder);
        let explorer_title_placeholder = t(locale, Key::ExplorerNewNamePlaceholder);
        self.explorer_path_input.update(cx, |state, cx| {
            state.set_placeholder(explorer_path_placeholder, window, cx);
        });
        self.explorer_title_input.update(cx, |state, cx| {
            state.set_placeholder(explorer_title_placeholder, window, cx);
        });
        self.new_title_input.update(cx, |state, cx| {
            state.set_placeholder(chapter_placeholder, window, cx);
        });
        self.rename_title_input.update(cx, |state, cx| {
            state.set_placeholder(rename_placeholder, window, cx);
        });
        self.engine_path_input.update(cx, |state, cx| {
            state.set_placeholder(engine_placeholder, window, cx);
        });
        self.palette_query.update(cx, |state, cx| {
            state.set_placeholder(palette_placeholder, window, cx);
        });
        if let Some(editor) = self.editor.clone() {
            editor.update(cx, |editor, cx| editor.set_locale(locale, window, cx));
        }
        cx.notify();
    }

    pub(super) fn apply_engine_path(&mut self, cx: &mut Context<Self>) {
        let path = self.engine_path_input.read(cx).value().trim().to_owned();
        self.settings.engine_path = path;
        let _ = self.settings.save();
        self.refresh_engine(cx);
        cx.notify();
    }

    pub(super) fn save_tool_paths(&mut self, cx: &mut Context<Self>) {
        self.settings.engine_path = self.engine_path_input.read(cx).value().trim().to_owned();
        self.settings.chrome_path = self.chrome_path_input.read(cx).value().trim().to_owned();
        self.settings.calibre_path = self.calibre_path_input.read(cx).value().trim().to_owned();
        let _ = self.settings.save();
        self.status = t(self.locale, Key::SettingsSaved).to_owned();
        cx.notify();
    }

    pub(super) fn set_retention(&mut self, versions: u32, cx: &mut Context<Self>) {
        self.settings.history_max_versions = versions;
        let _ = self.settings.save();
        cx.notify();
    }

    pub(super) fn open_artifact(&mut self, path: &str, cx: &mut Context<Self>) {
        if !open_in_os(Path::new(path)) {
            self.error = Some(format!("could not open {path}"));
            cx.notify();
        }
    }

    pub(super) fn toggle_pin(&mut self, id: i64, pinned: bool, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        self._side_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let mut store = HistoryStore::open(project.root())?;
                    store.set_pinned(id, pinned)?;
                    store.list_revisions()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Ok(revisions) = result {
                    this.history = revisions;
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn delete_revision(&mut self, id: i64, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        self._side_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let mut store = HistoryStore::open(project.root())?;
                    store.delete_revision(id)?;
                    store.list_revisions()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(revisions) => {
                        this.selected_revision = revisions.first().map(|r| r.id);
                        this.history = revisions;
                    },
                    Err(err) => this.error = Some(err.to_string()),
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn restore_config(&mut self, revision_id: i64, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        let Some(revision) = self.history.iter().find(|r| r.id == revision_id).cloned() else {
            return;
        };
        self._side_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    cs_domain::atomic_write(
                        project.config_path(),
                        revision.config_snapshot.as_bytes(),
                    )?;
                    Ok::<PathBuf, DomainError>(project.source_dir())
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(_) => {
                        this.status = t(this.locale, Key::HistoryRestoreConfig).to_owned();
                        this.error = None;
                    },
                    Err(err) => this.error = Some(err.to_string()),
                }
                cx.notify();
            });
        }));
    }

    // ---- Custom file explorer ----

    pub(super) fn open_explorer(
        &mut self,
        mode: ExplorerMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.blur(cx);
        self.palette_open = false;
        self.error = None;
        self.explorer.open = true;
        self.explorer.mode = mode;
        self.explorer.import_mode = ImportMode::Adopt;
        self.explorer.error = None;
        self.explorer.busy = false;
        self.explorer.loading = false;
        self.explorer.entries.clear();
        self.explorer.is_project = false;
        self.explorer.docs = 0;
        let start = self
            .session
            .last_explorer_dir
            .clone()
            .filter(|path| path.is_dir())
            .or_else(|| {
                self.project
                    .as_ref()
                    .and_then(|project| project.root().parent().map(Path::to_path_buf))
            })
            .or_else(cs_domain::settings::user_home_dir)
            .unwrap_or_else(|| PathBuf::from("/"));
        self.explorer.dir = start.clone();
        let text = start.display().to_string();
        let default_title = t(self.locale, Key::ExplorerNewNamePlaceholder).to_owned();
        self.explorer_path_input
            .update(cx, |state, cx| state.set_value(text, window, cx));
        self.explorer_title_input
            .update(cx, |state, cx| state.set_value(default_title, window, cx));
        match mode {
            ExplorerMode::New => self
                .explorer_title_input
                .update(cx, |state, cx| state.focus(window, cx)),
            ExplorerMode::Open | ExplorerMode::Import => self
                .explorer_path_input
                .update(cx, |state, cx| state.focus(window, cx)),
        }
        self.request_explorer_listing(start, window, cx);
        cx.notify();
    }

    fn request_explorer_listing(
        &mut self,
        target: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.explorer.loading = true;
        self.explorer.error = None;
        self._explorer_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move { list_directory(&target) })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.explorer.loading = false;
                if !this.explorer.open {
                    cx.notify();
                    return;
                }
                match result {
                    Ok((canonical, listing)) => {
                        let ExplorerListing {
                            entries,
                            is_project,
                            docs,
                        } = listing;
                        this.explorer.dir = canonical.clone();
                        this.explorer.entries = entries;
                        this.explorer.is_project = is_project;
                        this.explorer.docs = docs;
                        this.explorer.error = None;
                        this.session.last_explorer_dir = Some(canonical.clone());
                        let _ = this.session.save();
                        let text = canonical.display().to_string();
                        this.explorer_path_input
                            .update(cx, |state, cx| state.set_value(text, window, cx));
                    },
                    Err(err) => {
                        this.explorer.error = Some(err);
                        let text = this.explorer.dir.display().to_string();
                        this.explorer_path_input
                            .update(cx, |state, cx| state.set_value(text, window, cx));
                    },
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn navigate_explorer(
        &mut self,
        target: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.explorer.open || self.explorer.busy {
            return;
        }
        let text = target.display().to_string();
        self.explorer_path_input
            .update(cx, |state, cx| state.set_value(text, window, cx));
        self.request_explorer_listing(target, window, cx);
        cx.notify();
    }

    pub(super) fn explorer_go_up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(parent) = self.explorer.dir.parent().map(Path::to_path_buf) {
            self.navigate_explorer(parent, window, cx);
        }
    }

    pub(super) fn explorer_go_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let home = cs_domain::settings::user_home_dir().unwrap_or_else(|| PathBuf::from("/"));
        self.navigate_explorer(home, window, cx);
    }

    pub(super) fn set_explorer_mode(
        &mut self,
        mode: ExplorerMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.explorer.busy {
            return;
        }
        self.explorer.mode = mode;
        self.explorer.error = None;
        match mode {
            ExplorerMode::New => self
                .explorer_title_input
                .update(cx, |state, cx| state.focus(window, cx)),
            ExplorerMode::Open | ExplorerMode::Import => self
                .explorer_path_input
                .update(cx, |state, cx| state.focus(window, cx)),
        }
        cx.notify();
    }

    pub(super) fn close_explorer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.explorer.busy {
            return;
        }
        self.explorer.open = false;
        self.explorer.error = None;
        window.blur(cx);
        cx.notify();
    }

    pub(super) fn explorer_confirm_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.explorer.loading || self.explorer.busy {
            return;
        }
        if !self.explorer.is_project {
            self.explorer.error = Some(t(self.locale, Key::ExplorerOpenNotProject).to_owned());
            cx.notify();
            return;
        }
        let root = self.explorer.dir.clone();
        self.explorer.open = false;
        self.explorer.error = None;
        window.blur(cx);
        self.open_project(root, window, cx);
    }

    pub(super) fn explorer_confirm_new(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.explorer.loading || self.explorer.busy {
            return;
        }
        let title = self.explorer_title_input.read(cx).value().trim().to_owned();
        if title.is_empty() {
            self.explorer.error = Some(t(self.locale, Key::ExplorerNewNameRequired).to_owned());
            cx.notify();
            return;
        }
        let Some(engine) = self.engine() else {
            self.explorer.error = Some(t(self.locale, Key::EngineNotFound).to_owned());
            cx.notify();
            return;
        };
        let root = self.explorer.dir.join(slugify(&title));
        if root.exists() {
            self.explorer.error = Some(t(self.locale, Key::ExplorerTargetExists).to_owned());
            cx.notify();
            return;
        }
        let author = "go-pretty-converter".to_owned();
        self.explorer.busy = true;
        self.explorer.error = None;
        cx.notify();
        self._explorer_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let cancel = CancelFlag::new();
                    engine.init_project(&root, &title, &author, "default", &cancel)?;
                    Ok::<PathBuf, cs_engine::EngineError>(root)
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.explorer.busy = false;
                match result {
                    Ok(root) => {
                        this.explorer.open = false;
                        this.explorer.error = None;
                        window.blur(cx);
                        this.open_project(root, window, cx);
                    },
                    Err(err) => this.explorer.error = Some(err.to_string()),
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn explorer_confirm_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.explorer.loading || self.explorer.busy {
            return;
        }
        let locale = self.locale;
        let dir = self.explorer.dir.clone();
        let mode = self.explorer.import_mode;
        if mode == ImportMode::Adopt && self.explorer.is_project {
            self.explorer.open = false;
            self.explorer.error = None;
            window.blur(cx);
            self.open_project(dir, window, cx);
            return;
        }
        if self.explorer.docs == 0 {
            self.explorer.error = Some(t(locale, Key::ExplorerImportNoDocs).to_owned());
            cx.notify();
            return;
        }
        self.explorer.busy = true;
        self.explorer.error = None;
        cx.notify();
        self._explorer_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    match mode {
                        ImportMode::Adopt => adopt_folder(&dir, None)
                            .map(|outcome| outcome.project.root().to_path_buf()),
                        ImportMode::Copy => import_into_new_project(&dir, None)
                            .map(|outcome| outcome.project.root().to_path_buf()),
                    }
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.explorer.busy = false;
                match result {
                    Ok(root) => {
                        this.explorer.open = false;
                        this.explorer.error = None;
                        window.blur(cx);
                        this.open_project(root, window, cx);
                    },
                    Err(err) => this.explorer.error = Some(err.to_string()),
                }
                cx.notify();
            });
        }));
    }

    // ---- Workspace Doctor ----

    pub(super) fn run_doctor(&mut self, cx: &mut Context<Self>) {
        self.doctor_running = true;
        self.doctor_error = None;
        let project = self.project.clone();
        let settings = self.settings.clone();
        let engine_available = self.engine_info.available;
        self._doctor_task = Some(cx.spawn(async move |this, cx| {
            let findings = cx
                .background_spawn(async move {
                    let omarchy_available = cs_ui::omarchy::available();
                    let theme_available = ThemeStore::platform()
                        .map(|store| {
                            store
                                .list_all()
                                .iter()
                                .any(|theme| theme.name == settings.app_theme)
                        })
                        .unwrap_or(true);
                    let options = DoctorOptions {
                        settings: &settings,
                        project: project.as_ref(),
                        engine_available,
                        omarchy_available,
                        theme_available,
                    };
                    diagnose(&options)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.doctor_running = false;
                this.doctor_ran = true;
                this.doctor_error = None;
                this.doctor_findings = findings;
                cx.notify();
            });
        }));
    }

    pub(super) fn apply_doctor_fix(&mut self, fix: FixId, cx: &mut Context<Self>) {
        if self.doctor_running {
            return;
        }
        self.apply_doctor_fixes(vec![fix], cx);
    }

    pub(super) fn apply_all_doctor_fixes(&mut self, cx: &mut Context<Self>) {
        if self.doctor_running {
            return;
        }
        let mut fixes = Vec::new();
        for finding in &self.doctor_findings {
            if let Some(fix) = finding.fix
                && !fixes.contains(&fix)
            {
                fixes.push(fix);
            }
        }
        if fixes.is_empty() {
            return;
        }
        self.apply_doctor_fixes(fixes, cx);
    }

    fn apply_doctor_fixes(&mut self, fixes: Vec<FixId>, cx: &mut Context<Self>) {
        if fixes.is_empty() {
            return;
        }
        self.doctor_running = true;
        self.doctor_error = None;
        cx.notify();
        let project = self.project.clone();
        let settings = self.settings.clone();
        let selected_doc = self.selected_doc.clone();
        let locale = self.locale;
        let needs_engine_refresh = fixes
            .iter()
            .any(|fix| matches!(fix, FixId::RedetectEngine | FixId::ClearEnginePath));
        let theme_reset = fixes.iter().any(|fix| matches!(fix, FixId::ResetAppTheme));
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_spawn(async move {
                    let mut settings = settings;
                    let mut applied = 0_usize;
                    let mut error: Option<String> = None;
                    let mut seen: Vec<FixId> = Vec::new();
                    for fix in fixes {
                        if seen.contains(&fix) {
                            continue;
                        }
                        seen.push(fix);
                        match cs_domain::doctor::apply_fix(project.as_ref(), fix, &mut settings) {
                            Ok(count) => applied += count,
                            Err(err) => {
                                if error.is_none() {
                                    error = Some(err.to_string());
                                }
                            },
                        }
                    }
                    if let Err(err) = settings.save()
                        && error.is_none()
                    {
                        error = Some(err.to_string());
                    }
                    let mut reopened = None;
                    let mut documents = None;
                    let mut selected_source = None;
                    if let Some(current) = project.as_ref() {
                        match Project::open(current.root()) {
                            Ok(opened) => {
                                documents = opened.list_documents().ok();
                                if let Some(path) = selected_doc.as_ref()
                                    && let Ok(content) = opened.read_document(path)
                                {
                                    selected_source = Some((path.clone(), content));
                                }
                                reopened = Some(opened);
                            },
                            Err(err) => {
                                if error.is_none() {
                                    error = Some(err.to_string());
                                }
                            },
                        }
                    }
                    (
                        settings,
                        applied,
                        error,
                        reopened,
                        documents,
                        selected_source,
                    )
                })
                .await;
            let (settings, applied, error, reopened, documents, selected_source) = outcome;
            let _ = this.update(cx, |this, cx| {
                this.settings = settings;
                this.doctor_running = false;
                if let Some(reopened) = reopened {
                    this.project = Some(reopened);
                }
                if let Some(documents) = documents {
                    this.documents = documents;
                }
                if let Some((path, content)) = selected_source
                    && this.selected_doc.as_ref() == Some(&path)
                    && let Ok(source) = editable_source(&content)
                {
                    this.doc_meta = source.frontmatter;
                    this.doc_header = source.header;
                }
                if let Some(err) = error {
                    this.doctor_error = Some(err);
                } else if applied > 0 {
                    this.doctor_note = Some(t_args(
                        locale,
                        Key::DoctorFixed,
                        &[("count", &applied.to_string())],
                    ));
                }
                if theme_reset {
                    let theme = this.theme_store.resolve(&this.settings.app_theme);
                    this.apply_theme(theme, cx);
                }
                this.persist_session();
                if needs_engine_refresh {
                    this.refresh_engine(cx);
                }
                this.run_doctor(cx);
                cx.notify();
            });
        })
        .detach();
    }
}
