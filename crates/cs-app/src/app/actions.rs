//! Controller actions: project, editor, conversion, history, themes, settings.

use std::path::{Path, PathBuf};

use super::{ConvertUi, DiagnosticsState, EngineInfo, OutcomeUi, SettingToggle, StudioApp, View};
use crate::theme::apply_kit_theme;
use crate::util::{format_label, non_empty, open_in_os};
use cs_domain::DomainError;
use cs_domain::frontmatter::DocumentEntry;
use cs_domain::history::{
    HistoryStore, HistoryWarning, NewArtifact, NewRevision, Revision, RevisionStatus,
    source_manifest,
};
use cs_domain::project::Project;
use cs_engine::themes::builtin_themes;
use cs_engine::{CancelFlag, ConvertEvent, ConvertRequest, Engine, Format, StreamKind, ThemeList};
use cs_i18n::{Key, Locale, format_duration, t, t_args};
use cs_ui::AppTheme;
use gpui_kit::component::input::{EditorState, InputEvent};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Window};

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
        self.view = view;
        self.error = None;
        self.confirm_delete_doc = false;
        if view == View::History {
            self.refresh_history(cx);
        }
        if view == View::Themes {
            self.load_engine_themes(cx);
        }
        cx.notify();
    }

    pub(super) fn change_project(&mut self, cx: &mut Context<Self>) {
        self.project = None;
        self.documents.clear();
        self.selected_doc = None;
        self.editor = None;
        self.subscriptions.clear();
        self.dirty = false;
        self.history.clear();
        self.selected_revision = None;
        self.diagnostics = DiagnosticsState::Hidden;
        self.error = None;
        self.status.clear();
        self.view = View::Documents;
        self.convert = ConvertUi::default();
        cx.notify();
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
        self.busy = true;
        self.error = None;
        self.status = t(self.locale, Key::CommonLoading).to_owned();
        cx.notify();

        self._open_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let project = Project::open(&root)?;
                    let docs = project.list_documents()?;
                    let first = match docs.first() {
                        Some(doc) => Some((doc.path.clone(), project.read_document(&doc.path)?)),
                        None => None,
                    };
                    Ok::<_, DomainError>((project, docs, first))
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.busy = false;
                match result {
                    Ok((project, docs, first)) => {
                        this.settings.touch_recent(project.root());
                        let _ = this.settings.save();
                        let theme = project.config().theme.clone();
                        if !theme.is_empty() {
                            this.convert.theme = theme;
                        }
                        let output = project.config().output.clone();
                        this.output_input.update(cx, |state, cx| {
                            state.set_value(output, window, cx);
                        });
                        this.project = Some(project);
                        this.documents = docs;
                        this.view = View::Documents;
                        this.status.clear();
                        this.history.clear();
                        this.selected_revision = None;
                        this.confirm_delete_doc = false;
                        if let Some((path, content)) = first {
                            this.mount_editor(window, cx, path, &content);
                        } else {
                            this.selected_doc = None;
                            this.editor = None;
                            this.subscriptions.clear();
                            this.dirty = false;
                        }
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
        let editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("markdown")
                .line_number(self.settings.line_numbers)
                .folding(self.settings.folding)
                .default_value(content.to_owned())
        });
        let sub = cx.subscribe_in(
            &editor,
            window,
            |this: &mut Self, _editor, event: &InputEvent, _window, cx| {
                if matches!(event, InputEvent::Change) && !this.dirty {
                    this.dirty = true;
                    cx.notify();
                }
            },
        );
        self.subscriptions.clear();
        self.subscriptions.push(sub);
        self.selected_doc = Some(path);
        self.editor = Some(editor);
        self.dirty = false;
        self.confirm_delete_doc = false;
        self.diagnostics = DiagnosticsState::Hidden;
    }

    pub(super) fn select_document(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.selected_doc.as_ref() == Some(&path) && self.editor.is_some() {
            return;
        }
        if self.dirty {
            self.error = Some(t(self.locale, Key::DocumentsUnsaved).to_owned());
            cx.notify();
            return;
        }
        let Some(project) = self.project.clone() else {
            return;
        };
        self.error = None;
        self._side_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let content = project.read_document(&path)?;
                    Ok::<(PathBuf, String), DomainError>((path, content))
                })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                match result {
                    Ok((path, content)) => this.mount_editor(window, cx, path, &content),
                    Err(err) => {
                        this.error = Some(format!(
                            "{}: {err}",
                            t(this.locale, Key::DocumentsMissingFile)
                        ))
                    },
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn new_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        if self.dirty {
            self.error = Some(t(self.locale, Key::DocumentsUnsaved).to_owned());
            cx.notify();
            return;
        }
        let title = self.new_title_input.read(cx).value().to_string();
        self.error = None;
        self._side_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let created = project.create_document(&title)?;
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
                        this.new_title_input
                            .update(cx, |state, cx| state.set_value("", window, cx));
                        this.mount_editor(window, cx, path, &content);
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
                            this.selected_doc = None;
                            this.editor = None;
                            this.subscriptions.clear();
                            this.dirty = false;
                        }
                    },
                    Err(err) => this.error = Some(err.to_string()),
                }
                cx.notify();
            });
        }));
    }

    pub(super) fn save_document(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (Some(project), Some(path), Some(editor)) = (
            self.project.clone(),
            self.selected_doc.clone(),
            self.editor.clone(),
        ) else {
            return;
        };
        let text = editor.read(cx).value().to_string();
        let locale = self.locale;
        self.error = None;
        self.status = t(locale, Key::DocumentsSaving).to_owned();
        cx.notify();
        let _ = window;
        self._side_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { project.write_document(&path, &text) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.dirty = false;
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
        self._side_task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    let cancel = CancelFlag::new();
                    engine.analyze(&project, &cs_engine::AnalyzeOptions::default(), &cancel)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.diagnostics = match result {
                    Ok(report) => DiagnosticsState::Loaded(report),
                    Err(err) => DiagnosticsState::Failed(err.to_string()),
                };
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

    pub(super) fn select_app_theme(&mut self, name: &str, cx: &mut Context<Self>) {
        let theme = self.theme_store.resolve(name);
        self.theme = theme.clone();
        self.settings.app_theme = theme.name.clone();
        let _ = self.settings.save();
        apply_kit_theme(cx, &theme);
        cx.notify();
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
        if AppTheme::builtin_by_name(&name).is_some() {
            return;
        }
        let _ = self.theme_store.delete_custom(&name);
        self.app_themes = self.theme_store.list_all();
        self.select_app_theme("paper", cx);
        self.error = None;
    }

    pub(super) fn toggle_setting(&mut self, key: SettingToggle, cx: &mut Context<Self>) {
        match key {
            SettingToggle::Autosave => self.settings.autosave = !self.settings.autosave,
            SettingToggle::WordWrap => self.settings.word_wrap = !self.settings.word_wrap,
            SettingToggle::LineNumbers => self.settings.line_numbers = !self.settings.line_numbers,
            SettingToggle::Folding => self.settings.folding = !self.settings.folding,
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
        let path_placeholder = t(locale, Key::WelcomeProjectPathPlaceholder);
        let doc_placeholder = t(locale, Key::DocumentsNewPlaceholder);
        let project_title_placeholder = t(locale, Key::WelcomeNewProjectName);
        let dir_placeholder = t(locale, Key::WelcomeNewProjectDir);
        let engine_placeholder = t(locale, Key::SettingsEngineAutoPlaceholder);
        self.path_input.update(cx, |state, cx| {
            state.set_placeholder(path_placeholder, window, cx)
        });
        self.new_title_input.update(cx, |state, cx| {
            state.set_placeholder(doc_placeholder, window, cx);
        });
        self.project_title_input.update(cx, |state, cx| {
            state.set_placeholder(project_title_placeholder, window, cx);
        });
        self.new_dir_input.update(cx, |state, cx| {
            state.set_placeholder(dir_placeholder, window, cx)
        });
        self.engine_path_input.update(cx, |state, cx| {
            state.set_placeholder(engine_placeholder, window, cx);
        });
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
}
