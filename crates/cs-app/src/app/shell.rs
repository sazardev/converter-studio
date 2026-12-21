//! Template layer: collapsible drawer, frameless page slot, floating drawer toggle and error toast.

use super::explorer::ExplorerMode;
use super::notebook::status_color;
use super::{StudioApp, View};
use crate::theme::Palette;
use crate::ui::atoms::{icon_tile, segment_button, status_dot};
use crate::ui::molecules::{Tone, notice};
use crate::ui::organisms::{SidebarProps, SidebarSlots, page_surface, sidebar};
use cs_domain::notebook::ChapterStatus;
use cs_i18n::{Key, Locale, t};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement, Render, Role, SharedString, Window, div, px,
};

impl StudioApp {
    fn render_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;

        let project_title = self.project.as_ref().map_or_else(
            || t(locale, Key::SidebarNoProject).to_owned(),
            |project| {
                let title = project.config().title.trim();
                if title.is_empty() {
                    t(locale, Key::SidebarNoProject).to_owned()
                } else {
                    title.to_owned()
                }
            },
        );

        let workspace = div()
            .id("workspace-switcher")
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py(px(5.))
            .rounded(px(p.radius))
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .role(Role::Button)
            .aria_label(t(locale, Key::HeaderChangeProject))
            .child(icon_tile(
                IconName::NotebookText,
                24.,
                p.selection,
                p.accent,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text)
                    .child(project_title),
            )
            .child(
                Icon::new(IconName::ChevronsUpDown)
                    .size(px(12.))
                    .text_color(p.text_faint),
            )
            .on_click(cx.listener(|this, _, window, cx| {
                window.blur(cx);
                this.open_explorer(ExplorerMode::Open, window, cx);
            }))
            .into_any_element();

        let nav_defs = [
            (View::Documents, Key::NavDocuments, IconName::NotebookText),
            (View::Convert, Key::NavConvert, IconName::Play),
            (View::History, Key::NavHistory, IconName::RotateCw),
            (View::Themes, Key::NavThemes, IconName::Palette),
            (View::Doctor, Key::NavDoctor, IconName::Stethoscope),
        ];
        let mut nav_items: Vec<AnyElement> = Vec::with_capacity(nav_defs.len());
        for (view, key, icon_name) in nav_defs {
            let active = self.view == view;
            let (bg, fg, icon_color) = if active {
                (p.selection, p.text, p.text)
            } else {
                (p.canvas, p.text_muted, p.text_faint)
            };
            let hover_bg = if active { p.selection } else { p.hover };
            nav_items.push(
                div()
                    .id(view.id())
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py(px(5.))
                    .rounded(px(p.radius))
                    .cursor_pointer()
                    .bg(bg)
                    .text_color(fg)
                    .text_size(px(13.))
                    .font_weight(if active {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .hover(move |s| s.bg(hover_bg))
                    .role(Role::Button)
                    .aria_label(t(locale, key))
                    .child(Icon::new(icon_name).size(px(15.)).text_color(icon_color))
                    .child(t(locale, key))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if view == View::Documents {
                            this.open_notebook_overview(window, cx);
                        } else {
                            window.blur(cx);
                            this.set_view(view, cx);
                        }
                    }))
                    .into_any_element(),
            );
        }

        let mut chapter_items: Vec<AnyElement> = Vec::with_capacity(self.documents.len());
        for (idx, doc) in self.documents.iter().enumerate() {
            let path = doc.path.clone();
            let title = if doc.title.trim().is_empty() {
                doc.file_name.clone()
            } else {
                doc.title.clone()
            };
            let selected = self.view == View::Documents
                && !self.show_book_overview
                && self.selected_doc.as_ref() == Some(&doc.path);
            let (bg, fg, icon_color) = if selected {
                (p.selection, p.text, p.text_muted)
            } else {
                (p.canvas, p.text_muted, p.text_faint)
            };
            let hover_bg = if selected { p.selection } else { p.hover };
            let status = ChapterStatus::from_raw(&doc.status);
            let aria = title.clone();
            chapter_items.push(
                div()
                    .id(SharedString::from(format!("sidebar-chapter-{idx}")))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py(px(5.))
                    .rounded(px(p.radius))
                    .cursor_pointer()
                    .bg(bg)
                    .text_color(fg)
                    .text_size(px(13.))
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .hover(move |s| s.bg(hover_bg))
                    .role(Role::Button)
                    .aria_label(aria)
                    .child(
                        Icon::new(IconName::FileText)
                            .size(px(14.))
                            .text_color(icon_color),
                    )
                    .child(div().flex_1().min_w(px(0.)).truncate().child(title))
                    .child(status_dot(status_color(status, p), 5.))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        window.blur(cx);
                        this.select_document(path.clone(), window, cx);
                    }))
                    .into_any_element(),
            );
        }

        let new_chapter = div()
            .id("sidebar-new-chapter")
            .size(px(20.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(5.))
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .role(Role::Button)
            .aria_label(t(locale, Key::NotebookNewChapter))
            .child(
                Icon::new(IconName::Plus)
                    .size(px(13.))
                    .text_color(p.text_faint),
            )
            .on_click(cx.listener(|this, _, window, cx| this.open_new_chapter(window, cx)))
            .into_any_element();

        let settings_active = self.view == View::Settings;
        let (settings_bg, settings_fg, settings_icon) = if settings_active {
            (p.selection, p.text, p.text)
        } else {
            (p.canvas, p.text_muted, p.text_faint)
        };
        let settings_hover = if settings_active {
            p.selection
        } else {
            p.hover
        };
        let settings_item = div()
            .id("sidebar-settings")
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .py(px(5.))
            .rounded(px(p.radius))
            .cursor_pointer()
            .bg(settings_bg)
            .text_color(settings_fg)
            .text_size(px(13.))
            .font_weight(if settings_active {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .hover(move |s| s.bg(settings_hover).text_color(p.text))
            .role(Role::Button)
            .aria_label(t(locale, Key::NavSettings))
            .child(
                Icon::new(IconName::Settings)
                    .size(px(15.))
                    .text_color(settings_icon),
            )
            .child(t(locale, Key::NavSettings))
            .on_click(cx.listener(|this, _, window, cx| {
                window.blur(cx);
                this.set_view(View::Settings, cx);
            }))
            .into_any_element();

        let language = div()
            .flex()
            .items_center()
            .gap(px(1.))
            .bg(p.field)
            .rounded(px(p.radius))
            .p(px(2.))
            .child(segment_button(
                "lang-en",
                "EN",
                locale == Locale::En,
                p,
                cx.listener(|this, _, window, cx| this.set_language(Locale::En, window, cx)),
            ))
            .child(segment_button(
                "lang-es",
                "ES",
                locale == Locale::Es,
                p,
                cx.listener(|this, _, window, cx| this.set_language(Locale::Es, window, cx)),
            ))
            .into_any_element();

        sidebar(
            p,
            SidebarProps { locale },
            SidebarSlots {
                workspace,
                nav: nav_items,
                chapters: chapter_items,
                new_chapter,
                settings: settings_item,
                language,
            },
        )
    }

    pub(super) fn render_content(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        if self.project.is_none() {
            return self.render_welcome(cx);
        }
        if self.view == View::Documents {
            return self.render_documents(cx);
        }
        if self.view == View::Settings {
            return self.render_settings(cx);
        }
        let page = match self.view {
            View::Convert => self.render_convert(cx),
            View::History => self.render_history(cx),
            View::Themes => self.render_themes(cx),
            View::Doctor => self.render_doctor(p, cx),
            View::Documents | View::Settings => unreachable!(),
        };
        page_surface(p, page)
    }

    fn render_floating_controls(&self, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let collapsed = self.settings.sidebar_collapsed;
        let icon_name = if collapsed {
            IconName::PanelLeft
        } else {
            IconName::PanelLeftClose
        };
        let toggle = div()
            .id("sidebar-toggle")
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(p.radius))
            .bg(p.surface)
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .role(Role::Button)
            .aria_label(t(self.locale, Key::SidebarToggle))
            .child(Icon::new(icon_name).size(px(15.)).text_color(p.text_faint))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)))
            .into_any_element();
        let search = div()
            .id("open-command-palette")
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(p.radius))
            .bg(p.surface)
            .cursor_pointer()
            .hover(move |s| s.bg(p.hover))
            .role(Role::Button)
            .aria_label(t(self.locale, Key::CommandPaletteAria))
            .child(
                Icon::new(IconName::Search)
                    .size(px(14.))
                    .text_color(p.text_faint),
            )
            .on_click(cx.listener(|this, _, window, cx| this.open_palette(window, cx)))
            .into_any_element();
        div()
            .absolute()
            .top(px(8.))
            .left(px(8.))
            .flex()
            .items_center()
            .gap(px(2.))
            .child(toggle)
            .child(search)
            .into_any_element()
    }
}

impl Render for StudioApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::from_theme(&self.theme);
        let has_project = self.project.is_some();
        let body: AnyElement = if !has_project {
            self.render_welcome(cx)
        } else {
            let collapsed = self.settings.sidebar_collapsed;
            let content = self.render_content(cx);
            let mut main = div()
                .id("main-pane")
                .flex_1()
                .min_w(px(0.))
                .h_full()
                .flex()
                .flex_col()
                .bg(p.surface)
                .child(content)
                .child(self.render_floating_controls(p, cx));
            if let Some(error) = &self.error {
                main = main.child(
                    div()
                        .absolute()
                        .bottom(px(14.))
                        .left(px(0.))
                        .right(px(0.))
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .max_w(px(520.))
                                .child(notice(error.clone(), Tone::Danger, p)),
                        ),
                );
            }
            let mut root = div().id("studio-body").flex().size_full().bg(p.surface);
            if !collapsed {
                root = root.child(self.render_sidebar(cx));
            }
            root.child(main).into_any_element()
        };
        let palette = self.palette_open.then(|| self.render_palette(p, cx));
        let explorer = self.explorer.open.then(|| self.render_explorer(p, cx));
        div()
            .id("studio-root")
            .relative()
            .size_full()
            .font_family(crate::util::ui_font_family())
            .bg(p.surface)
            .text_color(p.text)
            .on_action(cx.listener(|this, _: &crate::SaveDocument, window, cx| {
                this.save_document(window, cx);
            }))
            .on_action(cx.listener(|this, _: &crate::TogglePalette, window, cx| {
                this.toggle_palette(window, cx);
            }))
            .on_action(
                cx.listener(|this, _: &gpui_kit::component::input::Escape, window, cx| {
                    if this.explorer.open {
                        this.close_explorer(window, cx);
                    } else if this.palette_open {
                        this.close_palette(window, cx);
                    }
                }),
            )
            .child(body)
            .when_some(palette, |el, palette| el.child(palette))
            .when_some(explorer, |el, explorer| el.child(explorer))
    }
}
