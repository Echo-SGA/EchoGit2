#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod branches;
mod conflict;
mod console;
mod diff;
mod git;
mod help;
mod panels;
mod preferences;
mod resolve;
mod settings;
mod suggest;
mod theme;
mod ui;
mod update;

#[cfg(test)]
mod tests;

use gpui_kit::prelude::*;
use gpui_kit::*;

fn main() {
    let mut args = std::env::args().skip(1);
    let start = args.next();

    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        cx.bind_keys([gpui_kit::KeyBinding::new(
            "tab",
            app::CompleteSuggestion,
            Some("EchoGit"),
        )]);

        let app_title = settings::title();
        let initial_size = size(px(1300.0), px(872.0));
        let settings = settings::load_settings();
        theme::apply(settings.theme, settings.custom_theme);
        update::cleanup_old_executable();
        let w = settings.width.unwrap_or(1300.0);
        let h = settings.height.unwrap_or(840.0);
        let bounds = if settings.maximized {
            WindowBounds::Maximized(Bounds::centered(None, initial_size, cx))
        } else {
            WindowBounds::Windowed(Bounds::centered(None, size(px(w), px(h + 32.0)), cx))
        };
        let options = WindowOptions {
            window_bounds: Some(bounds),
            titlebar: Some(TitlebarOptions {
                title: Some(app_title.into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            window_min_size: Some(size(px(1000.0), px(660.0))),
            window_background: WindowBackgroundAppearance::Opaque,
            ..Default::default()
        };
        let start = start.clone();
        gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| app::EchoApp::new(start.clone(), window, cx))
        })
        .expect("failed to open window");
    });
}
