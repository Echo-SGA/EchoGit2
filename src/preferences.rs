//! Settings window: theme selection and the custom palette editor.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use gpui_kit::{InteractiveElement, ParentElement, StatefulInteractiveElement, Styled};

use crate::app::EchoApp;
use crate::theme::{self, Palette, ThemeKind, ThemeRole};
use crate::theme::*;
use crate::ui::*;
use crate::update::{self, ReleaseInfo, UpdateStatus};

const TRACK_H: f32 = 24.0;
const THUMB_W: f32 = 12.0;
const PRESETS: [u32; 24] = [
    0x000000, 0x101215, 0x16181c, 0x1c1f24, 0x22262d, 0x2b3038, 0x5b9dff, 0x2f68bf,
    0x1a2430, 0x526274, 0x98a0ac, 0xe6e9ee, 0xffffff, 0x70ca84, 0x2f7d46, 0xe2b85c,
    0x9a6a00, 0xf06e6e, 0xc23b32, 0xbe91f5, 0x7446b8, 0x78d2dc, 0x0b6f7b, 0x5a8c64,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsPage {
    General,
    Appearance,
}

impl SettingsPage {
    const ALL: [SettingsPage; 2] = [SettingsPage::General, SettingsPage::Appearance];

    fn key(self) -> &'static str {
        match self {
            SettingsPage::General => "general",
            SettingsPage::Appearance => "appearance",
        }
    }

    fn label(self) -> &'static str {
        match self {
            SettingsPage::General => "General",
            SettingsPage::Appearance => "Appearance",
        }
    }

    fn description(self) -> &'static str {
        match self {
            SettingsPage::General => "Updates and behaviour.",
            SettingsPage::Appearance => "Themes and colours.",
        }
    }
}

pub struct SettingsView {
    theme: ThemeKind,
    custom: Palette,
    auto_update: bool,
    refresh_on_focus: bool,
    page: SettingsPage,
    role: ThemeRole,
    tracks: [Rc<Cell<(f32, f32)>>; 3],
    drag: Option<usize>,
    role_scroll: ScrollHandle,
    main: Option<WeakEntity<EchoApp>>,
    focus_handle: FocusHandle,
}

impl SettingsView {
    pub fn new(
        theme: ThemeKind,
        custom: Palette,
        auto_update: bool,
        refresh_on_focus: bool,
        main: Option<WeakEntity<EchoApp>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        window.set_window_title(&format!("Settings - {}", crate::settings::NAME));
        let view = Self {
            theme,
            custom,
            auto_update,
            refresh_on_focus,
            page: SettingsPage::General,
            role: ThemeRole::Bg,
            tracks: std::array::from_fn(|_| Rc::new(Cell::new((0.0, 1.0)))),
            drag: None,
            role_scroll: ScrollHandle::new(),
            main,
            focus_handle: cx.focus_handle(),
        };
        window.focus(&view.focus_handle, cx);
        view
    }

    // ------------------------------------------------------------ state

    fn sync_main(&self, cx: &mut Context<Self>, save: bool) {
        let Some(main) = &self.main else { return };
        let theme = self.theme;
        let custom = self.custom;
        let auto_update = self.auto_update;
        let refresh_on_focus = self.refresh_on_focus;
        let new_palette = crate::theme::palette();
        let _ = main.update(cx, move |app, app_cx| {
            app.settings.theme = theme;
            app.settings.custom_theme = custom;
            app.settings.auto_update = auto_update;
            app.settings.refresh_on_focus = refresh_on_focus;
            if app.theme_palette != new_palette {
                let old_palette = app.theme_palette;
                app.console.recolor(&old_palette, &new_palette);
                app.diff.recolor(&old_palette, &new_palette);
                app.commit_diff.recolor(&old_palette, &new_palette);
                app.theme_palette = new_palette;
            }
            if save {
                app.persist_settings();
            }
            app_cx.notify();
        });
    }

    fn set_auto_update(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.auto_update = enabled;
        self.sync_main(cx, true);
        cx.refresh_windows();
        cx.notify();
    }

    fn set_refresh_on_focus(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.refresh_on_focus = enabled;
        self.sync_main(cx, true);
        cx.notify();
    }

    fn check_updates(&mut self, cx: &mut Context<Self>) {
        if let Some(main) = &self.main {
            let _ = main.update(cx, |app, app_cx| app.check_for_updates(false, app_cx));
        }
        cx.refresh_windows();
        cx.notify();
    }

    fn install_release(&mut self, release: ReleaseInfo, cx: &mut Context<Self>) {
        if let Some(main) = &self.main {
            let _ = main.update(cx, |app, app_cx| app.install_update(release, false, app_cx));
        }
        cx.refresh_windows();
        cx.notify();
    }

    fn apply_custom(&mut self, save: bool, cx: &mut Context<Self>) {
        if self.theme == ThemeKind::Custom {
            theme::set_palette(self.custom);
        }
        self.sync_main(cx, save);
        cx.refresh_windows();
        cx.notify();
    }

    fn choose_theme(&mut self, kind: ThemeKind, cx: &mut Context<Self>) {
        if self.theme == kind {
            return;
        }
        self.theme = kind;
        theme::set_palette(Palette::for_theme(kind, self.custom));
        self.sync_main(cx, true);
        cx.refresh_windows();
        cx.notify();
    }

    fn reset_custom(&mut self, cx: &mut Context<Self>) {
        self.custom = Palette::DEFAULT;
        self.apply_custom(true, cx);
    }

    fn selected_color(&self) -> u32 {
        self.role.get(&self.custom) & 0xffffff
    }

    fn channel_value(&self, channel: usize) -> u8 {
        let color = self.selected_color();
        ((color >> (16 - channel * 8)) & 0xff) as u8
    }

    fn set_channel(&mut self, channel: usize, value: u8, save: bool, cx: &mut Context<Self>) {
        let shift = 16 - channel * 8;
        let color = (self.selected_color() & !(0xffu32 << shift)) | ((value as u32) << shift);
        self.role.set(&mut self.custom, color & 0xffffff);
        self.apply_custom(save, cx);
    }

    fn adjust_channel(&mut self, channel: usize, delta: i32, cx: &mut Context<Self>) {
        let value = (self.channel_value(channel) as i32 + delta).clamp(0, 255) as u8;
        self.set_channel(channel, value, true, cx);
    }

    fn set_role_color(&mut self, color: u32, cx: &mut Context<Self>) {
        self.role.set(&mut self.custom, color & 0xffffff);
        self.apply_custom(true, cx);
    }

    fn value_at(&self, channel: usize, x: f32) -> u8 {
        let (left, width) = self.tracks[channel].get();
        let fraction = ((x - left) / width.max(1.0)).clamp(0.0, 1.0);
        (fraction * 255.0).round() as u8
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
            self.sync_main(cx, true);
            window.remove_window();
        }
    }

    // ------------------------------------------------------------ pieces

    fn swatch(color: u32, size: f32) -> Div {
        div()
            .w(px(size))
            .h(px(size))
            .flex_none()
            .rounded(px(3.0))
            .bg(rgb(color))
            .border_1()
            .border_color(rgb(c_border()))
    }

    fn theme_row(&self, kind: ThemeKind, cx: &mut Context<Self>) -> Stateful<Div> {
        let selected = self.theme == kind;
        let palette = Palette::for_theme(kind, self.custom);
        div()
            .id(format!("theme-row-{}", kind.key()))
            .w_full()
            .rounded(px(7.0))
            .p(px(9.0))
            .border_1()
            .border_color(if selected { rgb(c_accent()) } else { rgb(c_border()) })
            .bg(if selected { rgb(c_selection()) } else { rgb(c_surface()) })
            .when(!selected, |d| d.hover(|s| s.bg(rgb(c_surface3()))))
            .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                this.choose_theme(kind, cx);
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.0))
                    .child(
                        div()
                            .flex()
                            .gap(px(2.0))
                            .child(Self::swatch(palette.bg, 11.0))
                            .child(Self::swatch(palette.surface, 11.0))
                            .child(Self::swatch(palette.accent, 11.0))
                            .child(Self::swatch(palette.green, 11.0)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(UI_SEMI)
                                    .font_family(UI_SEMI_FAMILY)
                                    .text_color(rgb(if selected { c_text() } else { c_muted() }))
                                    .child(kind.label()),
                            )
                            .child(
                                div()
                                    .text_size(UI_SMALL)
                                    .text_color(rgb(c_faint()))
                                    .child(kind.description()),
                            ),
                    ),
            )
    }

    fn channel_row(&self, channel: usize, label: &'static str, cx: &mut Context<Self>) -> Div {
        let value = self.channel_value(channel);
        let (_, width) = self.tracks[channel].get();
        let fraction = value as f32 / 255.0;
        let fill = (width * fraction).max(0.0);
        let thumb = (fill - THUMB_W / 2.0).clamp(0.0, (width - THUMB_W).max(0.0));
        let track_measure = {
            let cell = self.tracks[channel].clone();
            canvas(
                move |bounds, window, _| {
                    let left = f32::from(bounds.origin.x);
                    let width = f32::from(bounds.size.width);
                    if (cell.get().0 - left).abs() > 0.5 || (cell.get().1 - width).abs() > 0.5 {
                        cell.set((left, width));
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .size_full()
        };

        div()
            .flex()
            .items_center()
            .gap(px(9.0))
            .child(
                div()
                    .w(px(14.0))
                    .text_size(UI)
                    .font_family(UI_SEMI_FAMILY)
                    .text_color(rgb(c_muted()))
                    .child(label),
            )
            .child(
                div()
                    .w(px(22.0))
                    .h(px(22.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.0))
                    .bg(rgb(c_surface2()))
                    .border_1()
                    .border_color(rgb(c_border()))
                    .text_size(UI)
                    .text_color(rgb(c_muted()))
                    .hover(|s| s.bg(rgb(c_surface3())).text_color(rgb(c_text())))
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.adjust_channel(channel, -1, cx);
                    }))
                    .child("\u{2212}"),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h(px(TRACK_H))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(8.0))
                            .rounded(px(4.0))
                            .bg(rgb(c_surface3()))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(0.0))
                                    .top(px(0.0))
                                    .h_full()
                                    .w(px(fill))
                                    .rounded(px(4.0))
                                    .bg(rgb(c_accent())),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(thumb))
                                    .top(px(-4.0))
                                    .w(px(THUMB_W))
                                    .h(px(16.0))
                                    .rounded(px(4.0))
                                    .bg(rgb(c_text()))
                                    .border_1()
                                    .border_color(rgb(c_border())),
                            )
                            .child(track_measure)
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this: &mut Self, ev: &MouseDownEvent, _, cx| {
                                this.drag = Some(channel);
                                let value = this.value_at(channel, f32::from(ev.position.x));
                                this.set_channel(channel, value, false, cx);
                            })),
                    ),
            )
            .child(
                div()
                    .w(px(30.0))
                    .text_size(UI)
                    .font_family(MONO_FAMILY)
                    .text_color(rgb(c_text()))
                    .child(format!("{value:3}")),
            )
            .child(
                div()
                    .w(px(22.0))
                    .h(px(22.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.0))
                    .bg(rgb(c_surface2()))
                    .border_1()
                    .border_color(rgb(c_border()))
                    .text_size(UI)
                    .text_color(rgb(c_muted()))
                    .hover(|s| s.bg(rgb(c_surface3())).text_color(rgb(c_text())))
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.adjust_channel(channel, 1, cx);
                    }))
                    .child("+"),
            )
    }

    fn presets(&self, cx: &mut Context<Self>) -> Div {
        let mut grid = div().flex().flex_wrap().gap(px(4.0));
        for color in PRESETS {
            grid = grid.child(
                div()
                    .w(px(20.0))
                    .h(px(20.0))
                    .rounded(px(4.0))
                    .bg(rgb(color))
                    .border_1()
                    .border_color(rgb(c_border()))
                    .hover(|s| s.border_color(rgb(c_accent())))
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.set_role_color(color, cx);
                    })),
            );
        }
        grid
    }

    fn custom_editor(&self, cx: &mut Context<Self>) -> Div {
        let color = self.selected_color();
        let r = self.channel_value(0);
        let g = self.channel_value(1);
        let b = self.channel_value(2);
        let mut roles = div().flex().flex_col();
        for role in ThemeRole::ALL {
            let selected = self.role == *role;
            let role = *role;
            roles = roles.child(
                div()
                    .id(format!("theme-role-{}", role.key()))
                    .h(px(28.0))
                    .w_full()
                    .rounded(px(4.0))
                    .px(px(7.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .when(selected, |d| d.bg(rgb(c_selection())))
                    .when(!selected, |d| d.hover(|s| s.bg(rgb(c_surface3()))))
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.role = role;
                        cx.notify();
                    }))
                    .child(Self::swatch(role.get(&self.custom), 13.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .text_size(UI)
                            .text_color(rgb(if selected { c_text() } else { c_muted() }))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(role.label()),
                    )
                    .child(
                        div()
                            .text_size(UI_SMALL)
                            .font_family(MONO_FAMILY)
                            .text_color(rgb(c_faint()))
                            .child(format!("#{:06X}", role.get(&self.custom))),
                    ),
            );
        }

        div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .font_family(UI_SEMI_FAMILY)
                            .text_size(px(17.0))
                            .text_color(rgb(c_text()))
                            .child("Custom colours"),
                    )
                    .child(
                        div()
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.reset_custom(cx);
                            }))
                            .child(button(
                                "reset-custom-theme",
                                "Reset to default",
                                BtnKind::Ghost,
                                true,
                                true,
                                Some(28.0),
                            )),
                    ),
            )
            .child(
                div()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_muted()))
                    .child("Pick an element, then drag the RGB sliders, use the arrows, or choose a quick colour."),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap(px(22.0))
                    .child(
                        div()
                            .id("settings-roles")
                            .w(px(292.0))
                            .h_full()
                            .flex_none()
                            .rounded(px(7.0))
                            .bg(rgb(c_surface2()))
                            .border_1()
                            .border_color(rgb(c_border()))
                            .p(px(6.0))
                            .overflow_y_scroll()
                            .track_scroll(&self.role_scroll)
                            .child(roles),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(14.0))
                                    .child(
                                        div()
                                            .w(px(76.0))
                                            .h(px(76.0))
                                            .flex_none()
                                            .rounded(px(10.0))
                                            .bg(rgb(color))
                                            .border_2()
                                            .border_color(rgb(c_border())),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(3.0))
                                            .child(
                                                div()
                                                    .font_family(UI_SEMI_FAMILY)
                                                    .text_size(UI_TITLE)
                                                    .text_color(rgb(c_text()))
                                                    .child(self.role.label()),
                                            )
                                            .child(
                                                div()
                                                    .font_family(MONO_FAMILY)
                                                    .text_size(px(17.0))
                                                    .text_color(rgb(c_text()))
                                                    .child(format!("#{:06X}", color)),
                                            )
                                            .child(
                                                div()
                                                    .text_size(UI_SMALL)
                                                    .text_color(rgb(c_muted()))
                                                    .child(format!("R {r}   G {g}   B {b}")),
                                            ),
                                    ),
                            )
                            .child(self.channel_row(0, "R", cx))
                            .child(self.channel_row(1, "G", cx))
                            .child(self.channel_row(2, "B", cx))
                            .child(
                                div()
                                    .pt(px(6.0))
                                    .text_size(UI_SMALL)
                                    .text_color(rgb(c_faint()))
                                    .child("Quick colours"),
                            )
                            .child(self.presets(cx)),
                    ),
            )
    }

    fn page_nav(&self, cx: &mut Context<Self>) -> Div {
        let mut list = div().flex().flex_col().gap(px(6.0));
        for page in SettingsPage::ALL {
            let selected = self.page == page;
            list = list.child(
                div()
                    .id(format!("settings-nav-{}", page.key()))
                    .h(px(48.0))
                    .w_full()
                    .rounded(px(6.0))
                    .px(px(10.0))
                    .flex()
                    .flex_col()
                    .justify_center()
                    .cursor_pointer()
                    .when(selected, |d| d.bg(rgb(c_selection())))
                    .when(!selected, |d| d.hover(|s| s.bg(rgb(c_surface3()))))
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_size(UI_SEMI)
                            .font_family(UI_SEMI_FAMILY)
                            .text_color(rgb(if selected { c_text() } else { c_muted() }))
                            .child(page.label()),
                    )
                    .child(
                        div()
                            .text_size(UI_SMALL)
                            .text_color(rgb(c_faint()))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(page.description()),
                    ),
            );
        }

        div()
            .w(px(196.0))
            .h_full()
            .flex_none()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .bg(rgb(c_surface()))
            .border_r_1()
            .border_color(rgb(c_border()))
            .child(
                div()
                    .px(px(4.0))
                    .pb(px(4.0))
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(UI_SEMI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child("SETTINGS"),
            )
            .child(list)
            .child(div().flex_1())
            .child(
                div()
                    .px(px(4.0))
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child(format!("EchoGit2 {}", update::current_version())),
            )
    }

    fn general_page(&self, cx: &mut Context<Self>) -> Div {
        let status = update::status();
        let current = update::current_version();
        let busy = matches!(
            status,
            UpdateStatus::Checking
                | UpdateStatus::Downloading { .. }
                | UpdateStatus::Installing { .. }
        );
        let (status_text, status_color) = match &status {
            UpdateStatus::Idle => {
                let mut text = format!(
                    "Automatic updates are {}. Check whenever you want.",
                    if self.auto_update { "on" } else { "off" }
                );
                if cfg!(debug_assertions) {
                    text.push_str(" Automatic checks run in release builds.");
                }
                (text, c_muted())
            }
            UpdateStatus::Checking => (
                "Checking GitHub for a newer release\u{2026}".to_string(),
                c_accent(),
            ),
            UpdateStatus::UpToDate { current } => {
                (format!("You are up to date (v{current})."), c_green())
            }
            UpdateStatus::Available { release } => (
                format!("EchoGit2 v{} is available.", release.version),
                c_yellow(),
            ),
            UpdateStatus::Downloading { version } => (
                format!("Downloading EchoGit2 v{version}\u{2026}"),
                c_accent(),
            ),
            UpdateStatus::Installing { version } => (
                format!("Installing EchoGit2 v{version}\u{2026}"),
                c_accent(),
            ),
            UpdateStatus::Error(err) => (format!("Update check failed: {err}"), c_red()),
        };

        let mut buttons = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.check_updates(cx);
                    }))
                    .child(button(
                        "settings-check-updates",
                        "Check for updates",
                        BtnKind::Primary,
                        false,
                        !busy,
                        Some(30.0),
                    )),
            );
        if let UpdateStatus::Available { release } = &status {
            let release = release.clone();
            let label = format!("Install v{}", release.version);
            buttons = buttons.child(
                div()
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.install_release(release.clone(), cx);
                    }))
                    .child(button(
                        "settings-install-update",
                        label,
                        BtnKind::Primary,
                        false,
                        true,
                        Some(30.0),
                    )),
            );
        }
        buttons = buttons
            .child(
                div()
                    .on_mouse_up(MouseButton::Left, cx.listener(|_this, _, _, _cx| {
                        update::open_releases_page();
                    }))
                    .child(button(
                        "settings-open-releases",
                        "Open releases",
                        BtnKind::Ghost,
                        false,
                        true,
                        Some(30.0),
                    )),
            );

        div()
            .flex_1()
            .min_w(px(0.0))
            .h_full()
            .p(px(22.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(px(17.0))
                    .text_color(rgb(c_text()))
                    .child("General"),
            )
            .child(
                div()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_muted()))
                    .child("Application behaviour and automatic updates."),
            )
            .child(
                div()
                    .w_full()
                    .max_w(px(720.0))
                    .rounded(px(8.0))
                    .bg(rgb(c_surface()))
                    .border_1()
                    .border_color(rgb(c_border()))
                    .p(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        this.set_auto_update(!this.auto_update, cx);
                                    }))
                                    .child(checkbox(
                                        "chk-auto-update",
                                        "Automatically update EchoGit2",
                                        self.auto_update,
                                        true,
                                    )),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .pt(px(2.0))
                                    .text_size(UI_SMALL)
                                    .text_color(rgb(c_muted()))
                                    .line_height(px(18.0))
                                    .child(
                                        "Check GitHub on startup and install new releases automatically. \
                                         When off, use the button below to check by hand.",
                                    ),
                            ),
                    )
                    .child(div().h(px(1.0)).w_full().bg(rgb(c_border())))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        this.set_refresh_on_focus(!this.refresh_on_focus, cx);
                                    }))
                                    .child(checkbox(
                                        "chk-refresh-focus",
                                        "Refresh when the window regains focus",
                                        self.refresh_on_focus,
                                        true,
                                    )),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .pt(px(2.0))
                                    .text_size(UI_SMALL)
                                    .text_color(rgb(c_muted()))
                                    .line_height(px(18.0))
                                    .child(
                                        "Re-read the working tree and branches when you switch \
                                         back to EchoGit2 from another app.",
                                    ),
                            ),
                    )
                    .child(div().h(px(1.0)).w_full().bg(rgb(c_border())))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(18.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.0))
                                    .child(
                                        div()
                                            .text_size(UI_SMALL)
                                            .text_color(rgb(c_muted()))
                                            .child("Current version"),
                                    )
                                    .child(
                                        div()
                                            .font_family(MONO_FAMILY)
                                            .text_size(UI)
                                            .text_color(rgb(c_text()))
                                            .child(format!("v{current}")),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .text_size(UI_SMALL)
                                    .text_color(rgb(status_color))
                                    .child(status_text),
                            ),
                    )
                    .child(buttons),
            )
    }

    fn appearance_page(&self, cx: &mut Context<Self>) -> Div {
        let custom = self.theme == ThemeKind::Custom;
        let mut themes = div().flex().flex_col().gap(px(8.0));
        for kind in ThemeKind::ALL {
            themes = themes.child(self.theme_row(kind, cx));
        }

        let body = if custom {
            self.custom_editor(cx)
        } else {
            self.preview()
        };

        div()
            .flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(
                div()
                    .w(px(252.0))
                    .h_full()
                    .flex_none()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .bg(rgb(c_surface()))
                    .border_r_1()
                    .border_color(rgb(c_border()))
                    .child(
                        div()
                            .pb(px(4.0))
                            .font_family(UI_SEMI_FAMILY)
                            .text_size(UI_SEMI_SMALL)
                            .text_color(rgb(c_faint()))
                            .child("THEME"),
                    )
                    .child(themes)
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(UI_SMALL)
                            .text_color(rgb(c_faint()))
                            .line_height(px(17.0))
                            .child("Changes apply immediately and are saved automatically."),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .h_full()
                    .p(px(22.0))
                    .flex()
                    .flex_col()
                    .child(body),
            )
    }

    fn preview(&self) -> Div {
        let palette = Palette::for_theme(self.theme, self.custom);
        div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(px(17.0))
                    .text_color(rgb(c_text()))
                    .child("Preview"),
            )
            .child(
                div()
                    .w_full()
                    .max_w(px(580.0))
                    .rounded(px(9.0))
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(palette.border))
                    .child(
                        div()
                            .h(px(44.0))
                            .px(px(12.0))
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .bg(rgb(palette.surface))
                            .border_b_1()
                            .border_color(rgb(palette.border))
                            .child(
                                div()
                                    .w(px(22.0))
                                    .h(px(22.0))
                                    .rounded(px(6.0))
                                    .bg(rgb(palette.accent)),
                            )
                            .child(
                                div()
                                    .font_family(UI_SEMI_FAMILY)
                                    .text_size(UI)
                                    .text_color(rgb(palette.text))
                                    .child("EchoGit2"),
                            )
                            .child(div().flex_1())
                            .child(
                                div()
                                    .h(px(24.0))
                                    .px(px(10.0))
                                    .rounded(px(5.0))
                                    .bg(rgb(palette.surface2))
                                    .border_1()
                                    .border_color(rgb(palette.border))
                                    .flex()
                                    .items_center()
                                    .text_size(UI_SMALL)
                                    .text_color(rgb(palette.muted))
                                    .child("Help"),
                            ),
                    )
                    .child(
                        div()
                            .p(px(16.0))
                            .flex()
                            .flex_col()
                            .gap(px(9.0))
                            .bg(rgb(palette.bg))
                            .child(
                                div()
                                    .text_size(UI)
                                    .text_color(rgb(palette.text))
                                    .child("Repository dashboard"),
                            )
                            .child(
                                div()
                                    .text_size(UI_SMALL)
                                    .text_color(rgb(palette.muted))
                                    .child("Stage, commit and push without leaving the app."),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .px(px(8.0))
                                            .h(px(22.0))
                                            .rounded(px(4.0))
                                            .bg(rgb(palette.surface2))
                                            .flex()
                                            .items_center()
                                            .font_family(MONO_FAMILY)
                                            .text_size(UI_SMALL)
                                            .text_color(rgb(palette.yellow))
                                            .child("M"),
                                    )
                                    .child(
                                        div()
                                            .px(px(8.0))
                                            .h(px(22.0))
                                            .rounded(px(4.0))
                                            .bg(rgb(palette.surface2))
                                            .flex()
                                            .items_center()
                                            .font_family(MONO_FAMILY)
                                            .text_size(UI_SMALL)
                                            .text_color(rgb(palette.green))
                                            .child("A"),
                                    )
                                    .child(
                                        div()
                                            .px(px(8.0))
                                            .h(px(22.0))
                                            .rounded(px(4.0))
                                            .bg(rgb(palette.surface2))
                                            .flex()
                                            .items_center()
                                            .font_family(MONO_FAMILY)
                                            .text_size(UI_SMALL)
                                            .text_color(rgb(palette.red))
                                            .child("D"),
                                    ),
                            )
                            .child(div().h(px(1.0)).w_full().bg(rgb(palette.border)))
                            .child(
                                div()
                                    .font_family(MONO_FAMILY)
                                    .text_size(UI_SMALL)
                                    .text_color(rgb(palette.accent))
                                    .child("git status"),
                            ),
                    ),
            )
            .child(
                div()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child("The whole app updates immediately when you pick a theme."),
            )
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.page {
            SettingsPage::General => self.general_page(cx),
            SettingsPage::Appearance => self.appearance_page(cx),
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c_bg()))
            .font_family(UI_FAMILY)
            .text_size(UI)
            .text_color(rgb(c_text()))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                this.on_key(ev, window, cx);
            }))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                if let Some(channel) = this.drag {
                    let value = this.value_at(channel, f32::from(ev.position.x));
                    this.set_channel(channel, value, false, cx);
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                if this.drag.take().is_some() {
                    this.sync_main(cx, true);
                    cx.notify();
                }
            }))
            .child(
                div()
                    .h(px(66.0))
                    .w_full()
                    .flex_none()
                    .px(px(20.0))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .bg(rgb(c_surface()))
                    .border_b_1()
                    .border_color(rgb(c_border()))
                    .child(
                        div()
                            .font_family(UI_SEMI_FAMILY)
                            .text_size(px(19.0))
                            .text_color(rgb(c_text()))
                            .child("Settings"),
                    )
                    .child(
                        div()
                            .text_size(UI_SMALL)
                            .text_color(rgb(c_muted()))
                            .child("General, updates and appearance"),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, window, cx| {
                                this.sync_main(cx, true);
                                window.remove_window();
                            }))
                            .child(button(
                                "settings-close",
                                "Close",
                                BtnKind::Ghost,
                                false,
                                true,
                                Some(30.0),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.page_nav(cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .h_full()
                            .flex()
                            .flex_col()
                            .child(body),
                    ),
            )
    }
}
