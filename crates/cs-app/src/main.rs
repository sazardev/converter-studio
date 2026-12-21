//! Converter Studio desktop application entry point.

mod app;
mod theme;
mod ui;
mod util;

use std::borrow::Cow;
use std::path::PathBuf;

use cs_domain::memory::Session;
use cs_domain::settings::Settings;
use gpui_kit::assets::icon_assets;
use gpui_kit::prelude::*;
use gpui_kit::{
    AssetSource, Bounds, KeyBinding, Result, SharedString, TitlebarOptions, WindowBounds,
    WindowOptions, open_window, px, size,
};

gpui_kit::actions!(converter_studio, [SaveDocument, TogglePalette]);

icon_assets!(
    StudioExtraIcons,
    [
        Heading1,
        Heading2,
        Heading3,
        Bold,
        Italic,
        Code,
        Quote,
        List,
        ListOrdered,
        Link,
        NotebookText,
        CircleDot,
        Pencil,
        Trash,
        Save,
        Stethoscope,
        FolderPlus,
        Import,
        Sparkles,
    ]
);

/// Asset source combining GPUI Kit's default component icons with the extra
/// page, palette and block-gutter icons used across the workspace.
struct StudioAssets;

impl AssetSource for StudioAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(bytes) = StudioExtraIcons.load(path)? {
            return Ok(Some(bytes));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut items = gpui_kit::assets::Assets.list(path)?;
        items.extend(StudioExtraIcons.list(path)?);
        Ok(items)
    }
}

fn main() {
    let settings = Settings::load();
    let session = Session::load();
    let cli_project = std::env::args().nth(1).map(PathBuf::from);
    let initial_project =
        cli_project.or_else(|| session.last_project.clone().filter(|path| path.is_dir()));
    let app_theme = theme::load_theme(&settings.app_theme);

    gpui_kit::application()
        .with_assets(StudioAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            theme::apply_kit_theme(cx, &app_theme);

            #[cfg(target_os = "macos")]
            let (save_keystroke, palette_keystroke) = ("cmd-s", "cmd-shift-p");
            #[cfg(not(target_os = "macos"))]
            let (save_keystroke, palette_keystroke) = ("ctrl-s", "ctrl-shift-p");
            cx.bind_keys([
                KeyBinding::new(save_keystroke, SaveDocument, None),
                KeyBinding::new(palette_keystroke, TogglePalette, None),
            ]);

            let bounds = Bounds::centered(None, size(px(1240.), px(820.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(960.), px(640.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Converter Studio".into()),
                    ..TitlebarOptions::default()
                }),
                app_id: Some("dev.sazardev.converter-studio".to_owned()),
                ..WindowOptions::default()
            };
            let settings = settings.clone();
            let session = session.clone();
            let app_theme = app_theme.clone();
            let initial_project = initial_project.clone();
            open_window(options, cx, move |window, cx| {
                cx.new(|cx| {
                    app::StudioApp::new(
                        window,
                        cx,
                        settings.clone(),
                        session.clone(),
                        app_theme.clone(),
                        initial_project.clone(),
                    )
                })
            })
            .detach_and_log_err(cx);
        });
}
