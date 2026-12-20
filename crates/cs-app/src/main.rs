//! Converter Studio desktop application entry point.

mod app;
mod theme;
mod ui;
mod util;

use std::path::PathBuf;

use cs_domain::settings::Settings;
use gpui_kit::prelude::*;
use gpui_kit::{
    Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, open_window, px, size,
};

gpui_kit::actions!(converter_studio, [SaveDocument]);

fn main() {
    let settings = Settings::load();
    let initial_project = std::env::args().nth(1).map(PathBuf::from);
    let app_theme = theme::load_theme(&settings.app_theme);

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            theme::apply_kit_theme(cx, &app_theme);

            #[cfg(target_os = "macos")]
            let save_keystroke = "cmd-s";
            #[cfg(not(target_os = "macos"))]
            let save_keystroke = "ctrl-s";
            cx.bind_keys([KeyBinding::new(save_keystroke, SaveDocument, None)]);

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
            let app_theme = app_theme.clone();
            let initial_project = initial_project.clone();
            open_window(options, cx, move |window, cx| {
                cx.new(|cx| {
                    app::StudioApp::new(
                        window,
                        cx,
                        settings.clone(),
                        app_theme.clone(),
                        initial_project.clone(),
                    )
                })
            })
            .detach_and_log_err(cx);
        });
}
