//! Zed/Notion-style command palette overlay.

use super::StudioApp;
use crate::theme::Palette;
use crate::theme::tint;
use crate::ui::atoms::icon_tile;
use cs_i18n::{Key, Locale, t};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Role, SharedString, div, px};

/// Commands available from the palette overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PaletteCommand {
    Overview,
    NewChapter,
    Convert,
    History,
    Themes,
    Doctor,
    Settings,
    Appearance,
    Engine,
    ToggleSidebar,
    Save,
    Analyze,
    Bold,
    Italic,
    InlineCode,
    SwitchNotebook,
    NewNotebook,
    ImportFolder,
    SwitchLanguage,
}

impl PaletteCommand {
    pub(super) const ALL: [Self; 19] = [
        Self::Overview,
        Self::NewChapter,
        Self::Convert,
        Self::History,
        Self::Themes,
        Self::Doctor,
        Self::Settings,
        Self::Appearance,
        Self::Engine,
        Self::ToggleSidebar,
        Self::Save,
        Self::Analyze,
        Self::Bold,
        Self::Italic,
        Self::InlineCode,
        Self::SwitchNotebook,
        Self::NewNotebook,
        Self::ImportFolder,
        Self::SwitchLanguage,
    ];

    pub(super) const fn key(self) -> Key {
        match self {
            Self::Overview => Key::NavDocuments,
            Self::NewChapter => Key::NotebookNewChapter,
            Self::Convert => Key::NavConvert,
            Self::History => Key::NavHistory,
            Self::Themes => Key::NavThemes,
            Self::Doctor => Key::NavDoctor,
            Self::Settings => Key::NavSettings,
            Self::Appearance => Key::SettingsAppearance,
            Self::Engine => Key::SettingsEngine,
            Self::ToggleSidebar => Key::SidebarToggle,
            Self::Save => Key::CommonSave,
            Self::Analyze => Key::DocumentsAnalyze,
            Self::Bold => Key::EditorActionBold,
            Self::Italic => Key::EditorActionItalic,
            Self::InlineCode => Key::EditorActionCode,
            Self::SwitchNotebook => Key::HeaderChangeProject,
            Self::NewNotebook => Key::WelcomeNewProject,
            Self::ImportFolder => Key::WelcomeImportProject,
            Self::SwitchLanguage => Key::CommandSwitchLanguage,
        }
    }

    const fn icon(self) -> IconName {
        match self {
            Self::Overview => IconName::NotebookText,
            Self::NewChapter => IconName::Plus,
            Self::Convert => IconName::Play,
            Self::History => IconName::RotateCw,
            Self::Themes => IconName::Palette,
            Self::Doctor => IconName::Stethoscope,
            Self::Settings | Self::Engine => IconName::Settings,
            Self::Appearance => IconName::Star,
            Self::ToggleSidebar => IconName::PanelLeft,
            Self::Save => IconName::Save,
            Self::Analyze => IconName::Search,
            Self::Bold => IconName::Bold,
            Self::Italic => IconName::Italic,
            Self::InlineCode => IconName::Code,
            Self::SwitchNotebook => IconName::ChevronsUpDown,
            Self::NewNotebook => IconName::FolderPlus,
            Self::ImportFolder => IconName::Import,
            Self::SwitchLanguage => IconName::Globe,
        }
    }

    fn matches(self, query: &str, locale: Locale) -> bool {
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            return true;
        }
        t(locale, self.key()).to_lowercase().contains(&query)
    }

    pub(super) fn first_match(query: &str, locale: Locale) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|command| command.matches(query, locale))
    }
}

impl StudioApp {
    pub(super) fn render_palette(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let locale = self.locale;
        let query = self.palette_query.read(cx).value().to_string();
        let matches: Vec<AnyElement> = PaletteCommand::ALL
            .into_iter()
            .filter(|command| command.matches(&query, locale))
            .enumerate()
            .map(|(idx, command)| {
                let first = idx == 0;
                let label = t(locale, command.key());
                div()
                    .id(SharedString::from(format!("palette-{:?}", command)))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py(px(6.))
                    .rounded(px(p.radius))
                    .bg(if first { p.selection } else { p.surface })
                    .cursor_pointer()
                    .hover(move |s| s.bg(p.hover))
                    .role(Role::Button)
                    .aria_label(label)
                    .child(
                        Icon::new(command.icon())
                            .size(px(15.))
                            .text_color(p.text_muted),
                    )
                    .child(div().text_size(px(13.)).text_color(p.text).child(label))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.run_palette_command(command, window, cx);
                    }))
                    .into_any_element()
            })
            .collect();

        let results: AnyElement = if matches.is_empty() {
            div()
                .px_3()
                .py_3()
                .text_size(px(12.5))
                .text_color(p.text_faint)
                .child(t(locale, Key::SlashNoResults))
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(1.))
                .p(px(4.))
                .children(matches)
                .into_any_element()
        };

        div()
            .absolute()
            .top(px(0.))
            .left(px(0.))
            .size_full()
            .flex()
            .justify_center()
            .items_start()
            .pt(px(84.))
            .child(
                div()
                    .id("palette-backdrop")
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .size_full()
                    .bg(tint(p.canvas, p.text, 0.18))
                    .on_click(cx.listener(|this, _, window, cx| this.close_palette(window, cx))),
            )
            .child(
                div()
                    .id("palette-panel")
                    .occlude()
                    .w(px(540.))
                    .bg(p.surface)
                    .rounded(px(p.radius + 4.0))
                    .p_2()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .bg(p.field)
                            .rounded(px(p.radius))
                            .px_2()
                            .py(px(4.))
                            .child(icon_tile(IconName::Search, 22., p.surface, p.text_faint))
                            .child(
                                Input::new(&self.palette_query)
                                    .bordered(false)
                                    .w_full()
                                    .font_family(crate::util::ui_font_family())
                                    .text_size(px(14.)),
                            ),
                    )
                    .child(results),
            )
            .into_any_element()
    }
}
