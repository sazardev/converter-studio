//! Notebook area: book overview page or the full-page chapter editor.

use super::StudioApp;
use crate::theme::Palette;
use crate::ui::organisms::page_surface;
use gpui_kit::{AnyElement, Context};

impl StudioApp {
    pub(super) fn render_documents(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = Palette::from_theme(&self.theme);
        if self.show_book_overview || self.selected_doc.is_none() || self.editor.is_none() {
            page_surface(p, self.render_notebook_overview(cx))
        } else {
            self.render_editor_pane(cx)
        }
    }
}
