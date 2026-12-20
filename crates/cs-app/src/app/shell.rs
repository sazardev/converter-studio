//! Template layer: sidebar + topbar + active page slot.

use super::{StudioApp, View};
use crate::theme::Palette;
use crate::ui::atoms::{flat_button, icon, toggle_button};
use crate::ui::organisms::{SidebarProps, SidebarSlots, page_surface, sidebar, topbar};
use cs_i18n::{Key, Locale, t};
use gpui_kit::component::IconName;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, IntoElement, Render, SharedString, Window, div, px};

impl StudioApp {
    fn render_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;

        let nav = [
            (View::Documents, Key::NavDocuments, IconName::FileText),
            (View::Convert, Key::NavConvert, IconName::Play),
            (View::History, Key::NavHistory, IconName::RotateCw),
            (View::Themes, Key::NavThemes, IconName::Palette),
            (View::Settings, Key::NavSettings, IconName::Settings),
        ];
        let mut nav_items: Vec<AnyElement> = Vec::with_capacity(nav.len());
        for (view, key, icon_name) in nav {
            let active = self.view == view;
            let bg = if active { p.surface_alt } else { p.surface };
            let fg = if active { p.text } else { p.text_muted };
            let icon_color = if active { p.accent } else { p.text_muted };
            nav_items.push(
                div()
                    .id(view.id())
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .py_2()
                    .rounded(px(p.radius))
                    .cursor_pointer()
                    .bg(bg)
                    .text_color(fg)
                    .hover(move |s| s.bg(p.hover))
                    .child(icon(icon_name, icon_color))
                    .child(t(locale, key))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_view(view, cx)))
                    .into_any_element(),
            );
        }

        let recent_items: Vec<AnyElement> = self
            .settings
            .recent_projects
            .iter()
            .take(5)
            .enumerate()
            .map(|(idx, path)| {
                let label = path.file_name().map_or_else(
                    || path.to_string_lossy().into_owned(),
                    |n| n.to_string_lossy().into_owned(),
                );
                let root = path.clone();
                div()
                    .id(SharedString::from(format!("recent-{idx}")))
                    .px_3()
                    .py_1()
                    .rounded(px(p.radius))
                    .cursor_pointer()
                    .text_size(px(12.))
                    .text_color(p.text_muted)
                    .hover(move |s| s.bg(p.hover))
                    .truncate()
                    .child(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_project(root.clone(), window, cx);
                    }))
                    .into_any_element()
            })
            .collect();

        let language = div()
            .flex()
            .gap_1()
            .child(toggle_button(
                "lang-en",
                "EN",
                locale == Locale::En,
                p,
                cx.listener(|this, _, window, cx| this.set_language(Locale::En, window, cx)),
            ))
            .child(toggle_button(
                "lang-es",
                "ES",
                locale == Locale::Es,
                p,
                cx.listener(|this, _, window, cx| this.set_language(Locale::Es, window, cx)),
            ))
            .into_any_element();

        sidebar(
            p,
            SidebarProps {
                locale,
                project_title: self.project.as_ref().map(|pr| pr.config().title.as_str()),
                engine_ready: self.engine_info.available,
                engine_version: &self.engine_info.version,
                recent_empty: self.settings.recent_projects.is_empty(),
            },
            SidebarSlots {
                nav: nav_items,
                recent: recent_items,
                language,
            },
        )
    }

    fn render_topbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        let locale = self.locale;
        let title = self
            .project
            .as_ref()
            .map_or("", |pr| pr.config().title.as_str());
        let root = self
            .project
            .as_ref()
            .map_or_else(String::new, |pr| pr.root().to_string_lossy().into_owned());
        let status = self.error.as_deref().unwrap_or(&self.status);
        let busy = self.busy.then(|| t(locale, Key::CommonLoading).to_owned());
        let change = flat_button(
            "change-project",
            t(locale, Key::HeaderChangeProject),
            false,
            p,
            cx.listener(|this, _, _, cx| this.change_project(cx)),
        );
        topbar(
            p,
            title,
            &root,
            status,
            self.error.is_some(),
            busy.as_deref(),
            change,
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
        let page = match self.view {
            View::Convert => self.render_convert(cx),
            View::History => self.render_history(cx),
            View::Themes => self.render_themes(cx),
            View::Settings => self.render_settings(cx),
            View::Documents => unreachable!(),
        };
        page_surface(p, page)
    }
}

impl Render for StudioApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::from_theme(&self.theme);
        if self.project.is_none() {
            return div()
                .id("studio-root")
                .size_full()
                .bg(p.canvas)
                .text_color(p.text)
                .on_action(cx.listener(|this, _: &crate::SaveDocument, window, cx| {
                    this.save_document(window, cx);
                }))
                .child(self.render_welcome(cx));
        }
        let sidebar = self.render_sidebar(cx);
        let topbar = self.render_topbar(cx);
        let content = self.render_content(cx);
        div()
            .id("studio-root")
            .flex()
            .size_full()
            .bg(p.canvas)
            .text_color(p.text)
            .on_action(cx.listener(|this, _: &crate::SaveDocument, window, cx| {
                this.save_document(window, cx);
            }))
            .child(sidebar)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(topbar)
                    .child(content),
            )
    }
}
