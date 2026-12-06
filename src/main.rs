#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod branches;
mod conflict;
mod console;
mod diff;
mod git;
mod help;
mod panels;
mod policy;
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
        let settings = settings::load_settings();
        theme::apply(settings.theme, settings.custom_theme);
        update::cleanup_old_executable();

        const DEFAULT_W: f32 = 1300.0;
        const DEFAULT_H: f32 = 840.0;
        let mut w = settings.width.unwrap_or(DEFAULT_W);
        let mut h = settings.height.unwrap_or(DEFAULT_H);

        // Older builds never updated the saved bounds after a resize and could
        // leave a maximized window stored as `max=0` with full-screen dimensions.
        // The `windowLayout` marker lets us clean that up once; from then on the
        // saved window state is trusted.
        let legacy_layout = !settings.layout_saved;
        if legacy_layout {
            if let Some(display) = cx.primary_display() {
                let visible = display.visible_bounds();
                let display_w = f32::from(visible.size.width);
                let display_h = f32::from(visible.size.height);
                if w >= display_w - 2.0 && h >= display_h - 100.0 {
                    w = DEFAULT_W;
                    h = DEFAULT_H;
                }
            }
        }
        let restore_size = size(px(w), px(h));
        let maximized = !legacy_layout && settings.maximized;
        let bounds = if maximized {
            WindowBounds::Maximized(Bounds::centered(None, restore_size, cx))
        } else {
            WindowBounds::Windowed(Bounds::centered(None, restore_size, cx))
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
