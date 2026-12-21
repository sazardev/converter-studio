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
//! - `app::shell` — template (collapsible drawer + page slot)
//! - `app::welcome/documents/convert/history/themes/doctor/settings` — pages
//! - `app::explorer` — custom file explorer modal
//! - `app::block_editor` — live Notion-style block editing

mod actions;
mod block_editor;
mod convert;
mod doctor;
mod documents;
mod editor;
mod explorer;
mod history;
mod notebook;
mod palette;
mod settings;
mod shell;
mod themes;
mod welcome;

use std::path::PathBuf;

use cs_domain::doctor::Finding;
use cs_domain::frontmatter::{DocumentEntry, Frontmatter};
use cs_domain::history::Revision;
use cs_domain::memory::Session;
use cs_domain::project::Project;
use cs_domain::settings::Settings;
use cs_domain::settings::user_themes_dir;
use cs_domain::templates::TemplateKind;
use cs_engine::themes::builtin_themes;
use cs_engine::types::CustomTheme;
use cs_engine::{AnalyzeReport, CancelFlag};
use cs_i18n::{Key, Locale, t};
use cs_ui::omarchy::OmarchyTheme;
use cs_ui::{AppTheme, ThemeStore};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Subscription, Task, Window};

pub(super) const MIN_EDITOR_FONT: u32 = 13;
pub(super) const MAX_EDITOR_FONT: u32 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Documents,
    Convert,
    History,
    Themes,
    Doctor,
    Settings,
}

impl View {
    const fn id(self) -> &'static str {
        match self {
            Self::Documents => "nav-documents",
            Self::Convert => "nav-convert",
            Self::History => "nav-history",
            Self::Themes => "nav-themes",
            Self::Doctor => "nav-doctor",
            Self::Settings => "nav-settings",
        }
    }

    const fn session_id(self) -> &'static str {
        match self {
            Self::Documents => "documents",
            Self::Convert => "convert",
            Self::History => "history",
            Self::Themes => "themes",
            Self::Doctor => "doctor",
            Self::Settings => "settings",
        }
    }

    fn from_session(raw: &str) -> Self {
        match raw {
            "convert" => Self::Convert,
            "history" => Self::History,
            "themes" => Self::Themes,
            "doctor" => Self::Doctor,
            "settings" => Self::Settings,
            _ => Self::Documents,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SettingsPage {
    General,
    Appearance,
    Editor,
    Engine,
    History,
    About,
}

impl SettingsPage {
    pub(super) const ALL: [Self; 6] = [
        Self::General,
        Self::Appearance,
        Self::Editor,
        Self::Engine,
        Self::History,
        Self::About,
    ];

    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::General => "settings-general",
            Self::Appearance => "settings-appearance",
            Self::Editor => "settings-editor",
            Self::Engine => "settings-engine",
            Self::History => "settings-history",
            Self::About => "settings-about",
        }
    }

    pub(super) const fn session_id(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Appearance => "appearance",
            Self::Editor => "editor",
            Self::Engine => "engine",
            Self::History => "history",
            Self::About => "about",
        }
    }

    pub(super) fn from_session(raw: &str) -> Self {
        match raw {
            "appearance" => Self::Appearance,
            "editor" => Self::Editor,
            "engine" => Self::Engine,
            "history" => Self::History,
            "about" => Self::About,
            _ => Self::General,
        }
    }

    pub(super) const fn key(self) -> Key {
        match self {
            Self::General => Key::SettingsGeneral,
            Self::Appearance => Key::SettingsAppearance,
            Self::Editor => Key::SettingsEditor,
            Self::Engine => Key::SettingsEngine,
            Self::History => Key::SettingsRetention,
            Self::About => Key::SettingsAbout,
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
pub(super) struct OmarchyInfo {
    pub detected: bool,
    pub name: String,
    pub dark: bool,
    pub path: String,
}

impl OmarchyInfo {
    pub(super) fn from_theme(theme: Option<&OmarchyTheme>) -> Self {
        match theme {
            Some(theme) => Self {
                detected: true,
                name: theme.name.clone(),
                dark: theme.palette.is_dark(),
                path: theme.source.display().to_string(),
            },
            None => Self {
                detected: false,
                name: String::new(),
                dark: false,
                path: String::new(),
            },
        }
    }
}

pub(super) fn omarchy_signature(theme: &OmarchyTheme) -> String {
    format!("{}|{:?}", theme.source.display(), theme.palette)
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
    logs_open: bool,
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
            logs_open: false,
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
    omarchy_info: Option<OmarchyInfo>,
    last_omarchy_sig: Option<String>,
    engine_info: EngineInfo,
    view: View,
    project: Option<Project>,
    documents: Vec<DocumentEntry>,
    show_book_overview: bool,
    selected_doc: Option<PathBuf>,
    editor: Option<Entity<block_editor::BlockEditor>>,
    subscriptions: Vec<Subscription>,
    dirty: bool,
    busy: bool,
    status: String,
    error: Option<String>,
    confirm_delete_doc: bool,
    diagnostics: DiagnosticsState,
    template: TemplateKind,
    settings_page: SettingsPage,
    history_warnings_open: bool,
    palette_open: bool,
    palette_query: Entity<InputState>,
    session: Session,
    restore: Option<Session>,
    explorer: explorer::ExplorerState,
    explorer_path_input: Entity<InputState>,
    explorer_title_input: Entity<InputState>,
    doctor_findings: Vec<Finding>,
    doctor_running: bool,
    doctor_note: Option<String>,
    doctor_error: Option<String>,
    doctor_ran: bool,
    draft_recovered: bool,
    doc_meta: Option<Frontmatter>,
    doc_header: String,
    editor_words: usize,
    edit_generation: u64,
    renaming_chapter: bool,
    new_title_input: Entity<InputState>,
    rename_title_input: Entity<InputState>,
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
    _save_task: Option<Task<()>>,
    _autosave_task: Option<Task<()>>,
    _draft_task: Option<Task<()>>,
    _doctor_task: Option<Task<()>>,
    _explorer_task: Option<Task<()>>,
    _omarchy_task: Option<Task<()>>,
    _rename_sub: Option<Subscription>,
    _new_doc_sub: Option<Subscription>,
    _palette_sub: Option<Subscription>,
    _explorer_sub: Option<Subscription>,
    _explorer_title_sub: Option<Subscription>,
}

impl StudioApp {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        settings: Settings,
        session: Session,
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
        let omarchy_current = OmarchyTheme::load_current().ok();
        let last_omarchy_sig = omarchy_current.as_ref().map(omarchy_signature);
        let omarchy_info = Some(OmarchyInfo::from_theme(omarchy_current.as_ref()));

        let new_title_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t(locale, Key::NotebookChapterTitlePlaceholder))
        });
        let rename_title_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t(locale, Key::EditorRenamePlaceholder))
        });
        let explorer_path_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t(locale, Key::ExplorerPathPlaceholder))
        });
        let explorer_title_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t(locale, Key::ExplorerNewNamePlaceholder))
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
        let palette_query = cx.new(|cx| {
            InputState::new(window, cx).placeholder(t(locale, Key::CommandPalettePlaceholder))
        });

        let rename_sub = cx.subscribe_in(
            &rename_title_input,
            window,
            |this: &mut Self, _input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.apply_rename_chapter(window, cx);
                }
            },
        );
        let new_doc_sub = cx.subscribe_in(
            &new_title_input,
            window,
            |this: &mut Self, _input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.create_chapter(window, cx);
                }
            },
        );
        let palette_sub = cx.subscribe_in(
            &palette_query,
            window,
            |this: &mut Self, _input, event: &InputEvent, window, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => {
                    let query = this.palette_query.read(cx).value().to_string();
                    if let Some(command) = palette::PaletteCommand::first_match(&query, this.locale)
                    {
                        this.run_palette_command(command, window, cx);
                    }
                },
                _ => {},
            },
        );
        let explorer_sub = cx.subscribe_in(
            &explorer_path_input,
            window,
            |this: &mut Self, _input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let value = this.explorer_path_input.read(cx).value().trim().to_owned();
                    if !value.is_empty() {
                        let target = explorer::expand_path(&value);
                        this.navigate_explorer(target, window, cx);
                    }
                }
            },
        );
        let explorer_title_sub = cx.subscribe_in(
            &explorer_title_input,
            window,
            |this: &mut Self, _input, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.explorer_confirm_new(window, cx);
                }
            },
        );

        let home = cs_domain::settings::user_home_dir().unwrap_or_else(|| PathBuf::from("/"));
        let restore = if initial_project.is_some() {
            Some(session.clone())
        } else {
            None
        };
        let mut app = Self {
            settings,
            locale,
            theme,
            theme_store,
            app_themes,
            omarchy_info,
            last_omarchy_sig,
            engine_info: EngineInfo {
                available: false,
                path: String::new(),
                version: String::new(),
                error: None,
            },
            view: View::Documents,
            project: None,
            documents: Vec::new(),
            show_book_overview: true,
            selected_doc: None,
            editor: None,
            subscriptions: Vec::new(),
            dirty: false,
            busy: false,
            status: String::new(),
            error: None,
            confirm_delete_doc: false,
            diagnostics: DiagnosticsState::Hidden,
            template: TemplateKind::default(),
            settings_page: SettingsPage::General,
            history_warnings_open: false,
            palette_open: false,
            palette_query,
            session,
            restore,
            explorer: explorer::ExplorerState::new(home),
            explorer_path_input,
            explorer_title_input,
            doctor_findings: Vec::new(),
            doctor_running: false,
            doctor_note: None,
            doctor_error: None,
            doctor_ran: false,
            draft_recovered: false,
            doc_meta: None,
            doc_header: String::new(),
            editor_words: 0,
            edit_generation: 0,
            renaming_chapter: false,
            new_title_input,
            rename_title_input,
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
            _save_task: None,
            _autosave_task: None,
            _draft_task: None,
            _doctor_task: None,
            _explorer_task: None,
            _omarchy_task: None,
            _rename_sub: Some(rename_sub),
            _new_doc_sub: Some(new_doc_sub),
            _palette_sub: Some(palette_sub),
            _explorer_sub: Some(explorer_sub),
            _explorer_title_sub: Some(explorer_title_sub),
        };
        app.refresh_engine(cx);
        app.watch_omarchy(cx);
        if let Some(root) = initial_project {
            app.open_project(root, window, cx);
        }
        app
    }
}

#[derive(Clone, Copy)]
enum FormatToggle {
    Pdf,
    Epub,
    Kindle,
}

#[derive(Clone, Copy)]
enum SettingToggle {
    Autosave,
}
