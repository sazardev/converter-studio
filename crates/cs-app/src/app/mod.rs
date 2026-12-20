#![allow(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::needless_pass_by_value,
    clippy::similar_names,
    clippy::items_after_statements
)]

//! Application state, controller logic, and view modules.
//!
//! Layout follows atomic design:
//! - `crate::ui::atoms` — indivisible visual primitives
//! - `crate::ui::molecules` — small composed controls
//! - `crate::ui::organisms` — larger reusable blocks
//! - `app::shell` — template (sidebar + topbar + page slot)
//! - `app::welcome/documents/convert/history/themes/settings` — pages

mod actions;
mod convert;
mod documents;
mod history;
mod settings;
mod shell;
mod themes;
mod welcome;

use std::path::PathBuf;

use cs_domain::frontmatter::DocumentEntry;
use cs_domain::history::Revision;
use cs_domain::project::Project;
use cs_domain::settings::{Settings, user_themes_dir};
use cs_engine::themes::builtin_themes;
use cs_engine::types::CustomTheme;
use cs_engine::{AnalyzeReport, CancelFlag};
use cs_i18n::{Key, Locale, t};
use cs_ui::{AppTheme, ThemeStore};
use gpui_kit::component::input::{EditorState, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Task, Window};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Documents,
    Convert,
    History,
    Themes,
    Settings,
}

impl View {
    const fn id(self) -> &'static str {
        match self {
            Self::Documents => "nav-documents",
            Self::Convert => "nav-convert",
            Self::History => "nav-history",
            Self::Themes => "nav-themes",
            Self::Settings => "nav-settings",
        }
    }
}

#[derive(Debug, Clone)]
struct EngineInfo {
    available: bool,
    path: String,
    version: String,
    error: Option<String>,
}

#[derive(Debug, Clone)]
struct OutcomeUi {
    format: String,
    ok: bool,
    path: String,
    duration_ms: u64,
    warnings: Vec<String>,
    error: Option<String>,
}

struct ConvertUi {
    pdf: bool,
    epub: bool,
    kindle: bool,
    kindle_azw3: bool,
    fast: bool,
    allow_network_fonts: bool,
    theme: String,
    running: bool,
    cancel: Option<CancelFlag>,
    status: String,
    logs: Vec<String>,
    outcomes: Vec<OutcomeUi>,
    error: Option<String>,
}

impl Default for ConvertUi {
    fn default() -> Self {
        Self {
            pdf: true,
            epub: true,
            kindle: false,
            kindle_azw3: false,
            fast: false,
            allow_network_fonts: false,
            theme: "default".to_owned(),
            running: false,
            cancel: None,
            status: String::new(),
            logs: Vec::new(),
            outcomes: Vec::new(),
            error: None,
        }
    }
}

enum DiagnosticsState {
    Hidden,
    Loaded(AnalyzeReport),
    Failed(String),
}

pub struct StudioApp {
    settings: Settings,
    locale: Locale,
    theme: AppTheme,
    theme_store: ThemeStore,
    app_themes: Vec<AppTheme>,
    engine_info: EngineInfo,
    view: View,
    project: Option<Project>,
    documents: Vec<DocumentEntry>,
    selected_doc: Option<PathBuf>,
    editor: Option<Entity<EditorState>>,
    subscriptions: Vec<gpui_kit::Subscription>,
    dirty: bool,
    busy: bool,
    status: String,
    error: Option<String>,
    confirm_delete_doc: bool,
    diagnostics: DiagnosticsState,
    path_input: Entity<InputState>,
    new_title_input: Entity<InputState>,
    project_title_input: Entity<InputState>,
    new_dir_input: Entity<InputState>,
    engine_path_input: Entity<InputState>,
    chrome_path_input: Entity<InputState>,
    calibre_path_input: Entity<InputState>,
    output_input: Entity<InputState>,
    convert: ConvertUi,
    history: Vec<Revision>,
    selected_revision: Option<i64>,
    engine_themes: Vec<cs_engine::ThemeSummary>,
    engine_custom_themes: Vec<CustomTheme>,
    _open_task: Option<Task<()>>,
    _convert_task: Option<Task<()>>,
    _side_task: Option<Task<()>>,
}

impl StudioApp {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        settings: Settings,
        theme: AppTheme,
        initial_project: Option<PathBuf>,
    ) -> Self {
        let locale = settings.locale();
        let theme_store = ThemeStore::platform()
            .or_else(|_| {
                Ok::<_, cs_ui::ThemeError>(ThemeStore::new(
                    user_themes_dir().unwrap_or_else(|_| PathBuf::from("themes")),
                ))
            })
            .unwrap_or_else(|_| ThemeStore::new(PathBuf::from("themes")));
        let app_themes = theme_store.list_all();

        let path_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t(locale, Key::WelcomeProjectPathPlaceholder))
        });
        let new_title_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t(locale, Key::DocumentsNewPlaceholder))
        });
        let project_title_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t(locale, Key::WelcomeNewProjectName))
        });
        let new_dir_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t(locale, Key::WelcomeNewProjectDir))
        });
        let engine_path_input = cx.new(|cx| {
            let state = InputState::new(window, cx)
                .placeholder(t(locale, Key::SettingsEngineAutoPlaceholder));
            if settings.engine_path.is_empty() {
                state
            } else {
                state.default_value(settings.engine_path.clone())
            }
        });
        let chrome_path_input = cx.new(|cx| {
            let state = InputState::new(window, cx);
            if settings.chrome_path.is_empty() {
                state
            } else {
                state.default_value(settings.chrome_path.clone())
            }
        });
        let calibre_path_input = cx.new(|cx| {
            let state = InputState::new(window, cx);
            if settings.calibre_path.is_empty() {
                state
            } else {
                state.default_value(settings.calibre_path.clone())
            }
        });
        let output_input = cx.new(|cx| InputState::new(window, cx).default_value("out.pdf"));

        let mut app = Self {
            settings,
            locale,
            theme,
            theme_store,
            app_themes,
            engine_info: EngineInfo {
                available: false,
                path: String::new(),
                version: String::new(),
                error: None,
            },
            view: View::Documents,
            project: None,
            documents: Vec::new(),
            selected_doc: None,
            editor: None,
            subscriptions: Vec::new(),
            dirty: false,
            busy: false,
            status: String::new(),
            error: None,
            confirm_delete_doc: false,
            diagnostics: DiagnosticsState::Hidden,
            path_input,
            new_title_input,
            project_title_input,
            new_dir_input,
            engine_path_input,
            chrome_path_input,
            calibre_path_input,
            output_input,
            convert: ConvertUi::default(),
            history: Vec::new(),
            selected_revision: None,
            engine_themes: builtin_themes(),
            engine_custom_themes: Vec::new(),
            _open_task: None,
            _convert_task: None,
            _side_task: None,
        };
        app.refresh_engine(cx);
        if let Some(root) = initial_project {
            app.open_project(root, window, cx);
        }
        app
    }
}

enum FormatToggle {
    Pdf,
    Epub,
    Kindle,
}

#[derive(Clone, Copy)]
enum SettingToggle {
    Autosave,
    WordWrap,
    LineNumbers,
    Folding,
}
