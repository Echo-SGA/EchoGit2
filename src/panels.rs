//! Rendering for the main window: top bar, panels, pages and overlays.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;
use gpui_kit::{InteractiveElement, ParentElement, StatefulInteractiveElement, Styled};

use crate::app::*;
use crate::app::Menu;
use crate::settings;
use crate::theme::*;
use crate::ui::*;
use crate::update::{self, UpdateStatus};

const ROW: f32 = 30.0;
const HEAD: f32 = 28.0;
const STASH_ROW_H: f32 = 52.0;

impl EchoApp {
    pub fn top_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let w = f32::from(self.window_size.width);
        let busy = self.busy;
        let has_repo = self.repo.is_some();
        let push_blocked = self.protected_main_blocked();
        let repo_name = self
            .repo
            .as_deref()
            .map(|r| {
                let n = crate::settings::file_name(r);
                if n.is_empty() { r.to_string() } else { n }
            })
            .unwrap_or_else(|| settings_title());
        let repo_path = self.repo.clone().unwrap_or_else(|| "No repository open".into());
        let branch = match &self.status {
            Some(s) if s.detached => "detached".to_string(),
            Some(s) if s.branch.is_empty() => "\u{2014}".to_string(),
            Some(s) => s.branch.clone(),
            None => "\u{2014}".to_string(),
        };

        let mut bar = div()
            .relative()
            .h(px(56.0))
            .w_full()
            .flex_none()
            .bg(rgb(c_surface()))
            .border_b_1()
            .border_color(rgb(c_border()));

        bar = bar.child(div().absolute().left(px(16.0)).top(px(14.0)).child(app_logo(
            28.0,
            8.0,
            window.scale_factor(),
        )));
        bar = bar.child(
            div()
                .absolute()
                .left(px(54.0))
                .top(px(8.0))
                .w(px((w - 470.0).max(120.0)))
                .h(px(24.0))
                .font_family(UI_SEMI_FAMILY)
                .text_size(REPO_TITLE)
                .text_color(rgb(c_text()))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(repo_name),
        );
        bar = bar.child(
            div()
                .absolute()
                .left(px(55.0))
                .top(px(30.0))
                .w(px((w - 470.0).max(120.0)))
                .h(px(18.0))
                .text_size(UI_SMALL)
                .text_color(rgb(c_faint()))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .child(repo_path),
        );

        let y = (56.0 - 30.0) / 2.0;
        // Dropdown anchors are fixed to their buttons instead of following the
        // pointer, so a click near the window edge cannot push the menu around.
        let open_menu_x = w - 16.0 - 220.0;
        let mut right = w - 16.0;
        // Repository menu
        right -= 98.0;
        bar = bar.child(
            div()
                .absolute()
                .left(px(right))
                .top(px(y))
                .w(px(98.0))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this: &mut Self, _, _, cx| {
                    this.show_open_menu_at(open_menu_x, 60.0, cx);
                }))
                .child(button("btn-open-repo", "Repo  \u{25be}", BtnKind::Primary, false, true, Some(30.0)).w(px(98.0))),
        );
        right -= 8.0;
        right -= 62.0;
        bar = bar.child(
            div()
                .absolute()
                .left(px(right))
                .top(px(y))
                .w(px(62.0))
                .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.open_help(cx)))
                .child(button("btn-help", "Help", BtnKind::Ghost, false, true, Some(30.0)).w(px(62.0))),
        );
        right -= 6.0;
        right -= 72.0;
        bar = bar.child(
            div()
                .absolute()
                .left(px(right))
                .top(px(y))
                .w(px(72.0))
                .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.open_settings(cx)))
                .child(button("btn-settings", "Settings", BtnKind::Ghost, false, true, Some(30.0)).w(px(72.0))),
        );
        right -= 6.0;
        right -= 62.0;
        bar = bar.child(
            div()
                .absolute()
                .left(px(right))
                .top(px(y))
                .w(px(62.0))
                .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    let mut args = vec!["push".to_string()];
                    if let Some(st) = &this.status {
                        if !st.detached && st.upstream.is_empty() && !st.branch.is_empty() {
                            args.push("-u".to_string());
                            args.push("origin".to_string());
                            args.push(st.branch.clone());
                        }
                    }
                    args.push("--progress".to_string());
                    this.run_console_git(args, Some("Push complete".into()), cx);
                }))
                .child(button("btn-push", "Push", BtnKind::Ghost, false, has_repo && !busy && !push_blocked, Some(30.0)).w(px(62.0))),
        );
        right -= 6.0;
        right -= 58.0;
        bar = bar.child(
            div()
                .absolute()
                .left(px(right))
                .top(px(y))
                .w(px(58.0))
                .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.run_console_command("git pull --progress --no-edit".into(), Some("Pull complete".into()), cx)
                }))
                .child(button("btn-pull", "Pull", BtnKind::Ghost, false, has_repo && !busy, Some(30.0)).w(px(58.0))),
        );
        right -= 6.0;
        right -= 66.0;
        bar = bar.child(
            div()
                .absolute()
                .left(px(right))
                .top(px(y))
                .w(px(66.0))
                .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.run_console_command("git fetch --progress".into(), Some("Fetch complete".into()), cx)
                }))
                .child(button("btn-fetch", "Fetch", BtnKind::Ghost, false, has_repo && !busy, Some(30.0)).w(px(66.0))),
        );
        right -= 10.0;
        let bw = f32::max(120.0, f32::min(210.0, right - 430.0));
        let bx = right - bw;
        let branch_menu_x = bx + bw - 260.0;
        bar = bar.child(
            div()
                .absolute()
                .left(px(bx))
                .top(px(y))
                .w(px(bw))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this: &mut Self, _, _, cx| {
                    this.show_branch_menu_at(branch_menu_x, 60.0, cx);
                }))
                .child(
                    button("btn-branch", format!("{branch}  \u{25be}"), BtnKind::Ghost, false, has_repo && !busy, Some(30.0))
                        .w(px(bw)),
                ),
        );
        if busy {
            bar = bar.child(top_progress(w, c_accent()));
        }
        let _ = window;
        bar
    }

    pub fn main_area(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let w = f32::from(self.window_size.width);
        let mut split = self.split;
        if split < 0.0 {
            split = (w * 0.32).clamp(330.0, (w - 460.0).max(330.0));
        }
        split = split.clamp(320.0, (w - 6.0 - 420.0).max(320.0));
        self.split = split;

        let left = self.left_panel(split, window, cx);
        let right = self.right_panel(window, cx);
        let splitter = div()
            .w(px(6.0))
            .h_full()
            .flex_none()
            .relative()
            .child(div().absolute().left(px(2.5)).top(px(0.0)).w(px(1.0)).h_full().bg(rgb(c_border_soft())))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.drag_split = Some(0);
                cx.notify();
            }));

        div()
            .flex()
            .flex_row()
            .flex_1()
            .w_full()
            .min_h_0()
            .on_mouse_move(cx.listener(|this: &mut Self, ev: &MouseMoveEvent, _, cx| {
                if this.drag_split == Some(0) {
                    let w = f32::from(this.window_size.width);
                    this.split = f32::from(ev.position.x).clamp(320.0, (w - 6.0 - 420.0).max(320.0));
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.drag_split.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(div().w(px(split)).h_full().flex_none().child(left))
            .child(splitter)
            .child(div().flex_1().min_w_0().h_full().child(right))
    }

    // ------------------------------------------------------------ left panel

    fn left_panel(&mut self, _width: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let head = self.changes_head(window, cx);
        let list = self.changes_list(window, cx);
                let commit = self.commit_area(window, cx);
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(c_surface()))
            .child(head)
            .child(div().flex_1().min_h_0().w_full().relative().child(list))
            .child(commit)
    }

    fn changes_head(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let w = f32::from(self.window_size.width);
        // Count what the list actually shows (a partially staged file appears
        // in both sections), not the number of unique status entries.
        let count = self.change_rows.iter().filter(|r| !r.is_header()).count();
        let title = if count > 0 {
            format!("CHANGES  \u{00b7}  {count}")
        } else {
            "CHANGES".to_string()
        };
        let enabled = self.repo.is_some() && !self.busy;
        let stage_w = button_width(window, "Stage all", true);
        let refresh_w = 28.0;
        let right = (w - 16.0).min(1200.0);
        let _ = right;
        div()
            .relative()
            .h(px(46.0))
            .w_full()
            .flex_none()
            .bg(rgb(c_surface()))
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(0.0))
                    .w(px(220.0))
                    .h(px(46.0))
                    .flex()
                    .items_center()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(UI_SEMI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child(title),
            )
            .child(
                div()
                    .absolute()
                    .right(px(16.0))
                    .top(px(11.0))
                    .flex()
                    .gap(px(6.0))
                    .child(
                        div()
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                if this.repo.is_some() && !this.busy {
                                    this.stage_all(cx)
                                }
                            }))
                            .child(button("btn-stage-all", "Stage all", BtnKind::Subtle, true, enabled, Some(24.0)).w(px(stage_w))),
                    )
                    .child(
                        div()
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                if this.repo.is_some() && !this.busy {
                                    this.refresh_all(true, cx)
                                }
                            }))
                            .child(button("btn-refresh", "\u{21bb}", BtnKind::Subtle, true, enabled, Some(24.0)).w(px(refresh_w))),
                    ),
            )
    }

    fn changes_list(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let view_h = { let v = self.changes.view_h.get(); if v <= 0.0 { 500.0 } else { v } };
        let content_h = self.change_offsets.last().copied().unwrap_or(0.0);
        self.changes.content_h = content_h;
        let scroll = self.changes.scroll.clamp(0.0, (content_h - view_h).max(0.0));
        self.changes.scroll = scroll;

        let mut container = div()
            .relative()
            .w_full()
            .h_full()
            .overflow_hidden()
            .bg(rgb(c_surface()))
            
            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(ROW)).y);
                let content = this.changes.content_h();
                let maxs = (content - this.changes.view_h.get()).max(0.0);
                this.changes.scroll = (this.changes.scroll - dy).clamp(0.0, maxs);
                cx.notify();
            }))
            .on_mouse_move(cx.listener(|this: &mut Self, ev: &MouseMoveEvent, _, cx| {
                if this.changes.dragging {
                    let view_h = this.changes.view_h.get();
                    let content = this.changes.content_h();
                    let track_h = (view_h - 8.0).max(1.0);
                    let thumb_h = f32::max(30.0, track_h * view_h / content.max(1.0));
                    let span = (track_h - thumb_h).max(1.0);
                    let maxs = (content - view_h).max(0.0);
                    let py = f32::from(ev.position.y) - 4.0 - this.changes.drag_off;
                    let py = py.clamp(0.0, span);
                    this.changes.scroll = maxs * py / span;
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.changes.dragging {
                        this.changes.dragging = false;
                        cx.notify();
                    }
                }),
            );

        if self.change_rows.is_empty() {
            container = container.child(
                div()
                    .absolute()
                    .left(px(12.0))
                    .top(px(0.0))
                    .w(px((self.split - 12.0).max(40.0)))
                    .h(px(view_h.max(40.0)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(UI)
                    .text_color(rgb(c_faint()))
                    .child("Working tree clean"),
            );
        }

        for (i, row) in self.change_rows.iter().enumerate() {
            let top = self.change_offsets.get(i).copied().unwrap_or(0.0) - scroll;
            let h = if row.is_header() { HEAD } else { ROW };
            if top + h < 0.0 || top > view_h {
                continue;
            }
            let selected = self.sel_change == Some(i) && !row.is_header();
            match row {
                ChangeRow::Header(text) => {
                    container = container.child(
                        div()
                            .absolute()
                            .left(px(16.0))
                            .top(px(top))
                            .w(px(600.0))
                            .h(px(h))
                            .flex()
                            .items_center()
                            .font_family(UI_SEMI_FAMILY)
                            .text_size(UI_SEMI_SMALL)
                            .text_color(rgb(c_faint()))
                            .child(text.to_uppercase()),
                    );
                }
                ChangeRow::Item { path, name, dir, badge, color, staged, .. } => {
                    let row_el = Self::change_row_el(i, name, dir, *badge, *color, selected);
                    container = container.child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .top(px(top))
                            .w_full()
                            .h(px(h))
                            .id(("chg", i))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                                if this.sel_change != Some(i) {
                                    this.sel_change = Some(i);
                                    this.show_selected_diff(false, false, cx);
                                }
                                if ev.click_count >= 2 {
                                    this.open_selected_file(cx);
                                }
                                cx.notify();
                            }))
                            .on_mouse_down(MouseButton::Right, cx.listener(move |this: &mut Self, ev: &MouseDownEvent, _, cx| {
                                this.sel_change = Some(i);
                                this.changes_menu(f32::from(ev.position.x), f32::from(ev.position.y), cx);
                                cx.notify();
                            }))
                            .child(row_el),
                    );
                    let _ = (path, staged);
                }
            }
        }

        let view_h_cell = self.changes.view_h.clone();
        container = container.child(measure(view_h_cell));
        let bar_vh = self.changes.view_h.clone();
        let bar_el = self.scrollbar_overlay(0, content_h, bar_vh, scroll, false, cx);
        container.child(bar_el)
    }

    #[allow(clippy::too_many_arguments)]
    fn change_row_el(
        idx: usize,
        name: &str,
        dir: &str,
        badge: char,
        color: u32,
        selected: bool,
    ) -> Div {
        let chip = div()
            .w(px(18.0))
            .h(px(18.0))
            .flex_none()
            .rounded(px(4.0))
            .bg(hsla_of(color, 34.0 / 255.0))
            .flex()
            .items_center()
            .justify_center()
            .font_family(UI_SEMI_FAMILY)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(UI_SEMI_SMALL)
            .text_color(rgb(color))
            .child(badge.to_string());
        let mut inner = div()
            .id(("chg-row", idx))
            .h(px(ROW - 2.0))
            .w_full()
            .rounded(px(5.0))
            .flex()
            .flex_row()
            .items_center()
            .pl(px(9.0))
            // Leave room for the 10 px scrollbar track on the right so the
            // directory label never slides underneath it.
            .pr(px(19.0))
            .gap(px(8.0))
            .when(selected, |d| d.bg(rgb(c_selection())))
            .when(!selected, |d| d.hover(|s| s.bg(rgb(c_surface2()))))
            .child(chip)
            .child(
                div()
                    .flex_1()
                    .min_w(px(20.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(UI)
                    .text_color(rgb(c_text()))
                    .child(name.to_string()),
            );
        if !dir.is_empty() {
            inner = inner.child(
                div()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .whitespace_nowrap()
                    .child(dir.to_string()),
            );
        }
        // Padding on the wrapper (instead of margins on `inner`) keeps the row
        // exactly as wide as the panel; `w_full` plus margins used to push the
        // right-hand path 10 px outside the list.
        div().px(px(5.0)).py(px(1.0)).w_full().h(px(ROW)).child(inner)
    }

    fn commit_area(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let width = self.split.max(320.0);
        let enabled = self.repo.is_some() && !self.busy && !self.protected_main_blocked();
        let focused = self.focus == Focus::Commit;
        let edit = edit_line(
            &self.commit_edit,
            "Describe your changes\u{2026}",
            focused,
            UI_FAMILY,
            MULTILINE_INPUT,
            c_text(),
        );
        let box_el = div()
            .absolute()
            .left(px(16.0))
            .top(px(34.0))
            .w(px((width - 32.0).max(40.0)))
            .h(px(84.0))
            .p(px(9.0))
            .rounded(px(6.0))
            .bg(rgb(if focused { mix(c_surface2(), c_accent(), 0.05) } else { c_surface2() }))
            .border_1()
            .border_color(if focused { rgb(c_accent()) } else { rgb(c_border()) })
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.focus = Focus::Commit;
                cx.notify();
            }))
            .child(edit);
        div()
            .relative()
            .h(px(182.0))
            .w_full()
            .flex_none()
            .bg(rgb(c_surface()))
            .border_t_1()
            .border_color(rgb(c_border()))
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(12.0))
                    .w(px(200.0))
                    .h(px(18.0))
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(UI_SEMI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child("COMMIT MESSAGE"),
            )
            .child(
                div()
                    .absolute()
                    .right(px(16.0))
                    .top(px(12.0))
                    .w(px(220.0))
                    .h(px(18.0))
                    .text_right()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child("Ctrl+Enter"),
            )
            .child(box_el)
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(126.0))
                    .w(px(180.0))
                    .h(px(24.0))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.amend = !this.amend;
                        cx.notify();
                    }))
                    .child(checkbox("chk-amend", "Amend last commit", self.amend, true)),
            )
            .child(
                div()
                    .absolute()
                    .left(px((width - 16.0 - 112.0).max(16.0)))
                    .top(px(122.0))
                    .w(px(112.0))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        if this.repo.is_some() && !this.busy {
                            this.commit(cx)
                        }
                    }))
                    .child(button("btn-commit", "Commit", BtnKind::Primary, false, enabled, Some(34.0)).w(px(112.0))),
            )
    }

    // ------------------------------------------------------------ right panel

    fn right_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut row = div().flex().flex_row().h(px(44.0)).w_full().bg(rgb(c_surface()));
        let mut x = 10.0f32;
        for (i, item) in ["Diff", "History", "Console", "Stash"].iter().enumerate() {
            let tw = text_width(window, item, UI_SEMI, UI_SEMI_FAMILY, FontWeight::SEMIBOLD);
            let w = tw + 28.0;
            let sel = i == self.tab;
            let color = if sel { c_text() } else { c_muted() };
            let uw = f32::min(w - 12.0, tw + 2.0);
            row = row.child(
                div()
                    .id(("tab", i))
                    .relative()
                    .w(px(w))
                    .h(px(44.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(UI_SEMI_FAMILY)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(UI_SEMI)
                    .text_color(rgb(color))
                    .cursor_pointer()
                    .hover(|s| s.text_color(rgb(c_text())))
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.tab = i;
                        this.focus = if i == 2 { Focus::Console } else { Focus::None };
                        if i == 1 && this.sel_commit.is_none() && !this.commits.is_empty() {
                            this.sel_commit = Some(0);
                            this.show_commit_diff(0, false, false, cx);
                        }
                        cx.notify();
                    }))
                    .child(*item)
                    .when(sel, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left(px((w - uw) / 2.0))
                                .bottom(px(2.0))
                                .w(px(uw))
                                .h(px(2.0))
                                .rounded(px(1.0))
                                .bg(rgb(c_accent())),
                        )
                    }),
            );
            x += w;
            let _ = x;
        }
        let tabs = row
            .child(div().flex_1())
            .border_b_1()
            .border_color(rgb(c_border()));
        let page = match self.tab {
            0 => self.diff_page(window, cx),
            1 => self.history_page(window, cx),
            2 => self.console_page(window, cx),
            _ => self.stash_page(window, cx),
        };
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(c_bg()))
            .child(tabs)
            .child(div().flex_1().min_h_0().w_full().flex().flex_col().relative().child(page))
    }

    fn diff_page(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let width = f32::from(self.window_size.width) - self.split - 6.0;
        let sel = self.sel_change.and_then(|i| self.change_rows.get(i).cloned());
        let (title, sub, conflicted, staged, untracked, orig) = match &sel {
            Some(ChangeRow::Item { path, staged, untracked, conflicted, orig, .. }) => {
                let sub = if *conflicted {
                    "Conflict - pick a side or edit the marked lines".to_string()
                } else if *staged {
                    "Staged change".to_string()
                } else if *untracked {
                    "Untracked file".to_string()
                } else {
                    "Unstaged change".to_string()
                };
                (path.clone(), sub, *conflicted, *staged, *untracked, orig.clone())
            }
            _ => (
                "No file selected".to_string(),
                "Pick a file on the left to see its changes".to_string(),
                false,
                false,
                false,
                String::new(),
            ),
        };
        let sub = if !orig.is_empty() {
            format!("{sub}  \u{00b7}  renamed from {orig}")
        } else {
            sub
        };

        let y = (54.0 - 30.0) / 2.0;
        let mut right = width - 16.0;
        let mut header = div()
            .relative()
            .h(px(54.0))
            .w_full()
            .flex_none()
            .bg(rgb(c_surface()))
            .border_b_1()
            .border_color(rgb(c_border()));
        let text_w;
        if conflicted {
            let bw = button_width_unmeasured("Resolve conflict");
            right -= bw;
            header = header.child(
                div()
                    .absolute()
                    .left(px(right))
                    .top(px(y))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.resolve_selected(cx)))
                    .child(button("btn-resolve", "Resolve conflict", BtnKind::Primary, false, true, Some(30.0))),
            );
            text_w = f32::max(160.0, right - 32.0);
        } else {
            right -= 78.0;
            header = header.child(
                div()
                    .absolute()
                    .left(px(right))
                    .top(px(y))
                    .w(px(78.0))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.discard_selected(cx)))
                    .child(
                        button("btn-discard", if untracked { "Delete" } else { "Discard" }, BtnKind::Danger, false, sel.as_ref().map(|s| !s.staged()).unwrap_or(false), Some(30.0))
                            .w(px(78.0)),
                    ),
            );
            right -= 8.0;
            right -= 86.0;
            header = header.child(
                div()
                    .absolute()
                    .left(px(right))
                    .top(px(y))
                    .w(px(86.0))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.unstage_selected(cx)))
                    .child(button("btn-unstage", "Unstage", BtnKind::Ghost, false, staged, Some(30.0)).w(px(86.0))),
            );
            right -= 8.0;
            right -= 70.0;
            header = header.child(
                div()
                    .absolute()
                    .left(px(right))
                    .top(px(y))
                    .w(px(70.0))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.stage_selected(cx)))
                    .child(button("btn-stage", "Stage", BtnKind::Ghost, false, sel.is_some() && !staged, Some(30.0)).w(px(70.0))),
            );
            text_w = f32::max(160.0, right - 32.0);
        }
        header = header
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(7.0))
                    .w(px(text_w))
                    .h(px(22.0))
                    .font_family(MONO_FAMILY)
                    .text_size(MONO)
                    .text_color(rgb(c_muted()))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(title),
            )
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(28.0))
                    .w(px(text_w))
                    .h(px(18.0))
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(sub),
            );

        let body = self.doc_view("diff", cx);
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(c_surface()))
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .bg(rgb(c_surface()))
                    .pt(px(8.0))
                    .pl(px(14.0))
                    .pr(px(14.0))
                    .child(body),
            )
    }

    fn history_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let h = (f32::from(self.window_size.height) - 56.0 - 28.0 - 44.0).max(200.0);
        let mut top = (h * self.history_split).clamp(120.0, (h - 6.0 - 120.0).max(120.0));
        if self.history_split <= 0.0 {
            top = h * 0.52;
        }
        let list = self.history_list(window, cx);
        let diff = self.doc_view("commit", cx);
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(c_bg()))
            .child(div().h(px(top)).w_full().flex_none().bg(rgb(c_surface())).child(list))
            .child(
                div()
                    .h(px(6.0))
                    .w_full()
                    .flex_none()
                    .relative()
                    .bg(rgb(c_bg()))
                    .child(div().absolute().left(px(0.0)).top(px(2.5)).w_full().h(px(1.0)).bg(rgb(c_border_soft())))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.drag_split = Some(1);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .bg(rgb(c_surface()))
                    .pt(px(8.0))
                    .pl(px(14.0))
                    .pr(px(14.0))
                    .child(diff),
            )
    }

    fn history_list(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let rows = self.commits.clone();
        let view_h = { let v = self.history.view_h.get(); if v <= 0.0 { 500.0 } else { v } };
        let scroll = self.history.scroll;
        let content_h = rows.len() as f32 * 32.0;
        self.history.content_h = content_h;
        self.console_scroll.content_h = self.console.lines.len() as f32 * ROW_H;
        let mut container = div()
            .relative()
            .w_full()
            .h_full()
            .overflow_hidden()
            .bg(rgb(c_surface()))
            
            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(32.0)).y);
                let maxs = (this.commits.len() as f32 * 32.0 - this.history.view_h.get()).max(0.0);
                this.history.scroll = (this.history.scroll - dy).clamp(0.0, maxs);
                cx.notify();
            }))
            .on_mouse_move(cx.listener(|this: &mut Self, ev: &MouseMoveEvent, _, cx| {
                if this.history.dragging {
                    let view_h = this.history.view_h.get();
                    let content = this.commits.len() as f32 * 32.0;
                    let track_h = (view_h - 8.0).max(1.0);
                    let thumb_h = f32::max(30.0, track_h * view_h / content.max(1.0));
                    let span = (track_h - thumb_h).max(1.0);
                    let maxs = (content - view_h).max(0.0);
                    let py = (f32::from(ev.position.y) - 4.0 - this.history.drag_off).clamp(0.0, span);
                    this.history.scroll = maxs * py / span;
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.history.dragging {
                        this.history.dragging = false;
                        cx.notify();
                    }
                }),
            );
        if rows.is_empty() {
            container = container.child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(UI)
                    .text_color(rgb(c_faint()))
                    .child("No commits yet"),
            );
        }
        let first = (scroll / 32.0).floor().max(0.0) as usize;
        let last = (((scroll + view_h) / 32.0).ceil() as usize).min(rows.len());
        for i in first..last {
            let c = &rows[i];
            let top = i as f32 * 32.0 - scroll;
            let selected = self.sel_commit == Some(i);
            container = container.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(top))
                    .w_full()
                    .h(px(32.0))
                    .id(("hist", i))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                        if this.sel_commit != Some(i) {
                            this.sel_commit = Some(i);
                            this.show_commit_diff(i, false, false, cx);
                        }
                        if ev.click_count >= 2 {
                            if let Some(c) = this.commits.get(i).cloned() {
                                this.copy_text(&c.hash, cx);
                            }
                        }
                        cx.notify();
                    }))
                    .on_mouse_down(MouseButton::Right, cx.listener(move |this: &mut Self, ev: &MouseDownEvent, _, cx| {
                        this.sel_commit = Some(i);
                        this.history_menu(f32::from(ev.position.x), f32::from(ev.position.y), cx);
                    }))
                    .child(
                        div()
                            .px(px(5.0))
                            .py(px(1.0))
                            .h(px(32.0))
                            .w_full()
                            .child(
                                div()
                                    .id(("hist-row", i))
                                    .h(px(30.0))
                                    .w_full()
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .pl(px(9.0))
                                    .pr(px(19.0))
                                    .gap(px(8.0))
                                    .when(selected, |d| d.bg(rgb(c_selection())))
                                    .when(!selected, |d| d.hover(|s| s.bg(rgb(c_surface2()))))
                                    .child(
                                        div()
                                            .w(px(66.0))
                                            .flex_none()
                                            .font_family(MONO_FAMILY)
                                            .text_size(MONO_SMALL)
                                            .text_color(rgb(c_accent()))
                                            .child(c.short.clone()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(20.0))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_ellipsis()
                                            .text_size(UI)
                                            .text_color(rgb(c_text()))
                                            .child(c.subject.clone()),
                                    )
                                    .child(
                                        div()
                                            .min_w(px(0.0))
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .text_size(UI_SMALL)
                                            .text_color(rgb(c_faint()))
                                            .whitespace_nowrap()
                                            .child(format!("{}  \u{00b7}  {}", c.author, c.when)),
                                    ),
                            ),
                    ),
            );
        }
        let cell = self.history.view_h.clone();
        container = container.child(measure(cell));
        let bar_vh = self.history.view_h.clone();
        let bar = self.scrollbar_overlay(1, content_h, bar_vh, scroll, false, cx);
        container.child(bar)
    }

    // ------------------------------------------------------------ generic pieces

    fn doc_ref(&self, id: &str) -> &DocView {
        if id == "diff" {
            &self.diff
        } else {
            &self.commit_diff
        }
    }

    fn doc_mut(&mut self, id: &str) -> &mut DocView {
        if id == "diff" {
            &mut self.diff
        } else {
            &mut self.commit_diff
        }
    }

    fn doc_view(&mut self, id: &'static str, cx: &mut Context<Self>) -> Div {
        let (view_h, view_w, content_h, content_w, scroll, hscroll, hot, vh, vw) = {
            let v = self.doc_ref(id);
            let vh = {
                let x = v.view_h.get();
                if x <= 0.0 {
                    500.0
                } else {
                    x
                }
            };
            let vw = {
                let x = v.view_w.get();
                if x <= 0.0 {
                    600.0
                } else {
                    x
                }
            };
            let scroll = v.scroll.clamp(0.0, (v.content_h() - vh).max(0.0));
            let hscroll = v.hscroll.clamp(0.0, (v.content_w - vw).max(0.0));
            (
                vh,
                vw,
                v.content_h(),
                v.content_w,
                scroll,
                hscroll,
                v.hot,
                v.view_h.clone(),
                v.view_w.clone(),
            )
        };
        {
            let v = self.doc_mut(id);
            v.scroll = scroll;
            v.hscroll = hscroll;
        }

        let mut container = div()
            .relative()
            .w_full()
            .h_full()
            .overflow_hidden()
            .bg(rgb(c_surface()))
            .on_scroll_wheel(cx.listener(move |this: &mut Self, ev: &ScrollWheelEvent, _, cx| {
                let p = ev.delta.pixel_delta(px(ROW_H));
                let mut dx = f32::from(p.x);
                let mut dy = f32::from(p.y);
                // Shift+wheel is the mouse-only way to scroll sideways.
                if ev.modifiers.shift {
                    dx += dy;
                    dy = 0.0;
                }
                let v = this.doc_mut(id);
                v.hscroll = (v.hscroll - dx).clamp(0.0, v.max_hscroll());
                v.scroll = (v.scroll - dy).clamp(0.0, v.max_scroll());
                cx.notify();
            }))
            .on_mouse_move(cx.listener(move |this: &mut Self, ev: &MouseMoveEvent, _, cx| {
                let v = this.doc_mut(id);
                if v.dragging {
                    let view_h = v.view_h.get();
                    let content = v.content_h();
                    let track_h = (view_h - 8.0).max(1.0);
                    let thumb_h = f32::max(30.0, track_h * view_h / content.max(1.0));
                    let span = (track_h - thumb_h).max(1.0);
                    let maxs = (content - view_h).max(0.0);
                    let py = (f32::from(ev.position.y) - 4.0 - v.drag_off).clamp(0.0, span);
                    v.scroll = maxs * py / span;
                    cx.notify();
                }
                if v.hdragging {
                    let view_w = v.view_w.get().max(1.0);
                    let content = v.content_w.max(1.0);
                    let track_w = (view_w - 8.0).max(1.0);
                    let thumb_w = f32::max(30.0, track_w * view_w / content);
                    let span = (track_w - thumb_w).max(1.0);
                    let maxs = (content - view_w).max(0.0);
                    let px_ = (f32::from(ev.position.x) - 4.0 - v.hdrag_off).clamp(0.0, span);
                    v.hscroll = maxs * px_ / span;
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this: &mut Self, _, _, cx| {
                    let v = this.doc_mut(id);
                    if v.dragging || v.hdragging {
                        v.dragging = false;
                        v.hdragging = false;
                        cx.notify();
                    }
                }),
            );

        let first = (scroll / ROW_H).floor().max(0.0) as usize;
        let last = (((scroll + view_h) / ROW_H).ceil() as usize + 1)
            .min(self.doc_ref(id).lines.len());
        let row_w = content_w.max(view_w).max(1.0);
        for i in first..last {
            let v = self.doc_ref(id);
            if i >= v.lines.len() {
                break;
            }
            let line = &v.lines[i];
            let top = i as f32 * ROW_H - scroll;
            let mut row = div()
                .absolute()
                .left(px(-hscroll))
                .top(px(top))
                .w(px(row_w))
                .h(px(ROW_H))
                .font_family(MONO_FAMILY)
                .text_size(RTF_BODY)
                .text_color(rgb(line.color))
                .whitespace_nowrap()
                .overflow_hidden();
            if let Some(bg) = line.bg {
                row = row.bg(rgb(bg));
            }
            container = container.child(row.child(line.text.clone()));
        }
        container = container.child(measure(vh.clone()));
        container = container.child(measure_width(vw.clone()));
        let bar_id = if id == "diff" { 2 } else { 3 };
        let bar = self.scrollbar_overlay(bar_id, content_h, vh, scroll, hot, cx);
        container = container.child(bar);
        if content_w > view_w + 0.5 {
            let hhot = self.doc_ref(id).hdragging;
            let hbar = self.hscrollbar_overlay(id, content_w, view_w, hscroll, hhot, cx);
            container = container.child(hbar);
        }
        container
    }

    fn hscrollbar_overlay(
        &mut self,
        id: &'static str,
        content_w: f32,
        view_w: f32,
        scroll: f32,
        hot: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let bar = canvas(
            move |bounds, _, _| bounds,
            move |bounds, _, window, _| {
                let h = f32::from(bounds.size.height);
                let w = f32::from(bounds.size.width);
                if h <= 0.0 || w <= 0.0 || content_w <= view_w + 0.5 {
                    return;
                }
                let track_w = (w - 8.0).max(1.0);
                let thumb_w = f32::max(30.0, track_w * view_w / content_w.max(1.0));
                let maxs = (content_w - view_w).max(0.0);
                let thumb_x = 4.0
                    + if maxs <= 0.0 {
                        0.0
                    } else {
                        (track_w - thumb_w) * (scroll / maxs)
                    };
                let x = f32::from(bounds.origin.x) + thumb_x;
                let y = f32::from(bounds.origin.y) + (h - 4.0) / 2.0;
                let color = if hot { mix(c_border(), c_text(), 0.35) } else { c_border() };
                window.paint_quad(PaintQuad {
                    bounds: Bounds {
                        origin: point(px(x), px(y)),
                        size: size(px(thumb_w), px(4.0)),
                    },
                    corner_radii: Corners::all(px(2.0)),
                    background: rgb(color).into(),
                    border_widths: Edges::all(px(0.0)),
                    border_color: transparent_black(),
                    border_style: BorderStyle::default(),
                });
            },
        )
        .absolute()
        .left(px(0.0))
        .bottom(px(0.0))
        .h_full()
        .w_full();

        div()
            .absolute()
            .left(px(0.0))
            .bottom(px(0.0))
            .right(px(10.0))
            .h(px(10.0))
            .child(bar)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    let v = this.doc_mut(id);
                    let view_w = v.view_w.get().max(1.0);
                    let content = v.content_w.max(1.0);
                    if content <= view_w + 0.5 {
                        return;
                    }
                    let bar_w = (view_w - 10.0).max(1.0);
                    let track_w = (bar_w - 8.0).max(1.0);
                    let thumb_w = f32::max(30.0, track_w * view_w / content);
                    let maxs = (content - view_w).max(0.0);
                    let thumb_left = 4.0
                        + if maxs <= 0.0 {
                            0.0
                        } else {
                            (track_w - thumb_w) * (v.hscroll / maxs)
                        };
                    let pos = f32::from(ev.position.x);
                    if pos >= thumb_left && pos < thumb_left + thumb_w {
                        v.hdragging = true;
                        v.hdrag_off = pos - thumb_left;
                    } else {
                        let page = view_w.max(1.0);
                        let next = if pos < thumb_left {
                            v.hscroll - page
                        } else {
                            v.hscroll + page
                        };
                        v.hscroll = next.clamp(0.0, maxs);
                    }
                    cx.notify();
                }),
            )
    }


    #[allow(clippy::too_many_arguments)]
    fn scrollbar_overlay(
        &mut self,
        id: u8,
        content_h: f32,
        view_h: Rc<Cell<f32>>,
        scroll: f32,
        hot: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let cell = view_h.clone();
        let canvas_bar = canvas(
            move |bounds, _window, _cx| bounds,
            move |bounds, _bounds, window, _cx| {
                let h = f32::from(bounds.size.height);
                if h <= 0.0 {
                    return;
                }
                let view_h = if cell.get() > 0.0 { cell.get() } else { h };
                if content_h <= view_h + 0.5 {
                    return;
                }
                let track_top = 4.0;
                let track_h = (view_h - 8.0).max(1.0);
                let thumb_h = f32::max(30.0, track_h * view_h / content_h.max(1.0));
                let maxs = (content_h - view_h).max(0.0);
                let thumb_y = track_top + if maxs <= 0.0 { 0.0 } else { (track_h - thumb_h) * (scroll / maxs) };
                let x = f32::from(bounds.origin.x) + f32::from(bounds.size.width) - 8.0;
                let y = f32::from(bounds.origin.y) + thumb_y;
                let color = if hot { mix(c_border(), c_text(), 0.35) } else { c_border() };
                window.paint_quad(PaintQuad {
                    bounds: Bounds { origin: point(px(x), px(y)), size: size(px(4.0), px(thumb_h)) },
                    corner_radii: Corners::all(px(2.0)),
                    background: rgb(color).into(),
                    border_widths: Edges::all(px(0.0)),
                    border_color: transparent_black(),
                    border_style: BorderStyle::default(),
                });
            },
        )
        .absolute()
        .right(px(0.0))
        .top(px(0.0))
        .h_full()
        .w(px(10.0));

        div()
            .absolute()
            .right(px(0.0))
            .top(px(0.0))
            .w(px(10.0))
            .h_full()
            .child(canvas_bar)
            .child(
                div()
                    .absolute()
                    .right(px(0.0))
                    .top(px(0.0))
                    .w(px(10.0))
                    .h_full()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this: &mut Self, ev: &MouseDownEvent, _w, cx| {
                            let view_h = this.bar_view_h(id);
                            let content = this.bar_content_h(id);
                            let track_h = (view_h - 8.0).max(1.0);
                            let thumb_h = f32::max(30.0, track_h * view_h / content.max(1.0));
                            if content <= view_h + 0.5 {
                                return;
                            }
                            let thumb_top = {
                                let scroll = this.bar_scroll(id);
                                let maxs = (content - view_h).max(0.0);
                                4.0 + if maxs <= 0.0 { 0.0 } else { (track_h - thumb_h) * (scroll / maxs) }
                            };
                            let pos = f32::from(ev.position.y);
                            if pos >= thumb_top && pos < thumb_top + thumb_h {
                                this.bar_drag = Some((id, pos - thumb_top));
                            } else {
                                let maxs = (content - view_h).max(0.0);
                                let page = view_h.max(1.0);
                                let cur = this.bar_scroll(id);
                                let next = if pos < thumb_top { cur - page } else { cur + page };
                                this.bar_set_scroll(id, next.clamp(0.0, maxs));
                            }
                            cx.notify();
                        }),
                    )
                    .on_mouse_move(cx.listener(move |this: &mut Self, ev: &MouseMoveEvent, _w, cx| {
                        if let Some((drag_id, off)) = this.bar_drag {
                            if drag_id != id {
                                return;
                            }
                            let view_h = this.bar_view_h(id);
                            let content = this.bar_content_h(id);
                            let track_h = (view_h - 8.0).max(1.0);
                            let thumb_h = f32::max(30.0, track_h * view_h / content.max(1.0));
                            let span = (track_h - thumb_h).max(1.0);
                            let maxs = (content - view_h).max(0.0);
                            let py = (f32::from(ev.position.y) - 4.0 - off).clamp(0.0, span);
                            let v = maxs * py / span;
                            this.bar_set_scroll(id, v);
                            cx.notify();
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |this: &mut Self, _ev: &MouseUpEvent, _w, cx| {
                            if this.bar_drag.map(|(d, _)| d) == Some(id) {
                                this.bar_drag = None;
                                cx.notify();
                            }
                        }),
                    ),
            )
    }
    fn bar_content_h(&self, id: u8) -> f32 {
        match id {
            0 => self.change_offsets.last().copied().unwrap_or(0.0),
            1 => self.commits.len() as f32 * 32.0,
            2 => self.diff.content_h(),
            3 => self.commit_diff.content_h(),
            4 => self.console.lines.len() as f32 * ROW_H,
            _ => self.stashes.len() as f32 * STASH_ROW_H,
        }
    }

    fn bar_view_h(&self, id: u8) -> f32 {
        match id {
            0 => self.changes.view_h.get(),
            1 => self.history.view_h.get(),
            2 => self.diff.view_h.get(),
            3 => self.commit_diff.view_h.get(),
            4 => self.console_scroll.view_h.get(),
            _ => self.stash.view_h.get(),
        }
    }

    fn bar_scroll(&self, id: u8) -> f32 {
        match id {
            0 => self.changes.scroll,
            1 => self.history.scroll,
            2 => self.diff.scroll,
            3 => self.commit_diff.scroll,
            4 => self.console.scroll,
            _ => self.stash.scroll,
        }
    }

    fn bar_set_scroll(&mut self, id: u8, v: f32) {
        match id {
            0 => self.changes.scroll = v,
            1 => self.history.scroll = v,
            2 => self.diff.scroll = v,
            3 => self.commit_diff.scroll = v,
            4 => {
                self.console.scroll = v;
                // Re-enabled by the console render when the thumb reaches
                // the bottom again.
                self.console.follow_tail = false;
            }
            _ => self.stash.scroll = v,
        }
    }

    // ------------------------------------------------------------ status bar

    pub fn status_bar(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> Div {
        let left = self.status_text.clone();
        let busy = self.busy;
        let (right, color) = match &self.toast {
            Some((text, err, _)) => (text.clone(), if *err { c_red() } else { c_green() }),
            None => match &self.working_text {
                Some(t) => (t.clone(), c_accent()),
                None => (self.default_status_right.clone(), c_faint()),
            },
        };
        div()
            .relative()
            .h(px(28.0))
            .w_full()
            .flex_none()
            .bg(rgb(c_surface()))
            .border_t_1()
            .border_color(rgb(c_border()))
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(0.0))
                    .w(px((f32::from(self.window_size.width) - 440.0).max(200.0)))
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_muted()))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(left),
            )
            .child(
                div()
                    .absolute()
                    .right(px(16.0))
                    .top(px(0.0))
                    .w(px(400.0))
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .justify_end()
                    .text_size(UI_SMALL)
                    .text_color(rgb(color))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(7.0))
                            .child(
                                div()
                                    .w(px(18.0))
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .when(busy, |d| d.child(loading_dots(3.5, c_accent()))),
                            )
                            .child(right),
                    ),
            )
    }

    pub(crate) fn status_line(&self) -> String {
        let Some(st) = &self.status else {
            return String::new();
        };
        let mut s = if st.detached { "detached HEAD".to_string() } else { st.branch.clone() };
        if st.ahead > 0 {
            s.push_str(&format!("   \u{2191}{}", st.ahead));
        }
        if st.behind > 0 {
            s.push_str(&format!("   \u{2193}{}", st.behind));
        }
        let changed = st.items.len();
        if changed == 0 {
            s.push_str("   \u{00b7}   working tree clean");
        } else {
            s.push_str(&format!("   \u{00b7}   {changed} {}", if changed == 1 { "file changed" } else { "files changed" }));
        }
        if st.staged_count() > 0 {
            s.push_str(&format!("   \u{00b7}   {} staged", st.staged_count()));
        }
        let conflicted = st.conflicted_count();
        if conflicted > 0 {
            s.push_str(&format!("   \u{00b7}   {conflicted} conflicted"));
        }
        s
    }
}

fn settings_title() -> String {
    crate::settings::title()
}

fn button_width_unmeasured(label: &str) -> f32 {
    (label.chars().count() as f32 * 6.6 + 30.0).max(60.0)
}

// ------------------------------------------------------------ stash page

impl EchoApp {
    fn stash_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let enabled = self.repo.is_some() && !self.busy;
        let has_changes = self
            .status
            .as_ref()
            .map(|s| !s.items.is_empty())
            .unwrap_or(false);
        let has_stash = !self.stashes.is_empty();
        let save_w = button_width(window, "Save changes", true);
        let actions_w = button_width(window, "Actions  \u{25be}", true);
        // Anchor the menu to the Actions button instead of the pointer.
        let stash_menu_x = f32::from(self.window_size.width) - 16.0 - 220.0;
        let stash_menu_y = 142.0;
        let title = if has_stash {
            format!("STASHES  \u{00b7}  {}", self.stashes.len())
        } else {
            "STASHES".to_string()
        };
        let toolbar = div()
            .relative()
            .h(px(46.0))
            .w_full()
            .flex_none()
            .bg(rgb(c_surface()))
            .border_b_1()
            .border_color(rgb(c_border()))
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(0.0))
                    .h(px(46.0))
                    .flex()
                    .items_center()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(UI_SEMI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child(title),
            )
            .child(
                div()
                    .absolute()
                    .right(px(16.0))
                    .top(px(11.0))
                    .flex()
                    .gap(px(6.0))
                    .child(
                        div()
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                if this.repo.is_some() && !this.busy {
                                    this.prompt_stash_save(cx);
                                }
                            }))
                            .child(
                                button(
                                    "btn-stash-save",
                                    "Save changes",
                                    BtnKind::Primary,
                                    true,
                                    enabled && has_changes,
                                    Some(24.0),
                                )
                                .w(px(save_w)),
                            ),
                    )
                    .child(
                        div()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this: &mut Self, _, _, cx| {
                                    if this.sel_stash.is_none() && !this.stashes.is_empty() {
                                        this.sel_stash = Some(0);
                                    }
                                    this.show_stash_menu_at(stash_menu_x, stash_menu_y, cx);
                                }),
                            )
                            .child(
                                button(
                                    "btn-stash-actions",
                                    "Actions  \u{25be}",
                                    BtnKind::Subtle,
                                    true,
                                    enabled && has_stash,
                                    Some(24.0),
                                )
                                .w(px(actions_w)),
                            ),
                    ),
            );

        let list = self.stash_list(cx);
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(c_bg()))
            .child(toolbar)
            .child(div().flex_1().min_h_0().w_full().relative().child(list))
    }

    fn stash_list(&mut self, cx: &mut Context<Self>) -> Div {
        let view_h = {
            let v = self.stash.view_h.get();
            if v <= 0.0 {
                500.0
            } else {
                v
            }
        };
        let content_h = self.stashes.len() as f32 * STASH_ROW_H;
        let maxs = (content_h - view_h).max(0.0);
        let scroll = self.stash.scroll.clamp(0.0, maxs);
        self.stash.content_h = content_h;
        self.stash.scroll = scroll;

        let mut container = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(rgb(c_surface()))
            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(STASH_ROW_H)).y);
                let content = this.stashes.len() as f32 * STASH_ROW_H;
                let maxs = (content - this.stash.view_h.get()).max(0.0);
                this.stash.scroll = (this.stash.scroll - dy).clamp(0.0, maxs);
                cx.notify();
            }));

        if self.stashes.is_empty() {
            container = container.child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(18.0))
                    .right(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(UI)
                            .text_color(rgb(c_muted()))
                            .child("No stashes yet."),
                    )
                    .child(
                        div()
                            .text_size(UI_SMALL)
                            .text_color(rgb(c_faint()))
                            .child("Save your working changes to switch branches without committing."),
                    ),
            );
        }

        let count = self.stashes.len();
        for i in 0..count {
            let stash = self.stashes[i].clone();
            let top = i as f32 * STASH_ROW_H - scroll;
            let selected = self.sel_stash == Some(i);
            let mut row = div()
                .id(("stash-row", i))
                .absolute()
                .left(px(0.0))
                .top(px(top))
                .w_full()
                .h(px(STASH_ROW_H))
                .flex()
                .items_center()
                .gap(px(8.0))
                .pl(px(18.0))
                .pr(px(18.0))
                .cursor_pointer()
                .when(selected, |d| d.bg(rgb(c_selection())))
                .hover(|s| s.bg(rgb(c_surface2())))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.sel_stash = Some(i);
                        cx.notify();
                    }),
                )
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this: &mut Self, ev: &MouseDownEvent, _, cx| {
                        this.sel_stash = Some(i);
                        this.show_stash_menu_at(
                            f32::from(ev.position.x),
                            f32::from(ev.position.y),
                            cx,
                        );
                        cx.notify();
                    }),
                );
            if selected {
                row = row.child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .w(px(3.0))
                        .h_full()
                        .bg(rgb(c_accent())),
                );
            }
            row = row
                .child(
                    div()
                        .flex_none()
                        .w(px(110.0))
                        .font_family(MONO_FAMILY)
                        .text_size(MONO_SMALL)
                        .text_color(rgb(c_accent()))
                        .child(stash.selector),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .w_full()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(UI)
                                .text_color(rgb(c_text()))
                                .child(if stash.subject.is_empty() {
                                    "WIP on working tree".to_string()
                                } else {
                                    stash.subject
                                }),
                        )
                        .child(
                            div()
                                .text_size(UI_SMALL)
                                .text_color(rgb(c_faint()))
                                .child(stash.when),
                        ),
                );
            container = container.child(row);
        }

        let cell = self.stash.view_h.clone();
        container = container.child(measure(cell));
        let bar_vh = self.stash.view_h.clone();
        let bar = self.scrollbar_overlay(5, content_h, bar_vh, scroll, false, cx);
        container.child(bar)
    }
}

// ------------------------------------------------------------ console page

impl EchoApp {
    fn console_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let w = f32::from(self.window_size.width) - self.split - 6.0;
        let output = self.console_output(cx);
        let bar = self.console_bar(window, w, cx);
        let mut page = div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(c_console_bg()))
            .child(div().flex_1().min_h_0().relative().bg(rgb(c_console_bg())).child(output))
            .child(bar);
        if !self.console.suggestions.is_empty() && self.focus == Focus::Console && !self.console.running {
            page = page.child(self.suggestions_popup(w, cx));
        }
        page
    }

    fn console_output(&mut self, cx: &mut Context<Self>) -> Div {
        let view_h = { let v = self.console_scroll.view_h.get(); if v <= 0.0 { 500.0 } else { v } };
        let content_h = self.console.lines.len() as f32 * ROW_H;
        let maxs = (content_h - view_h).max(0.0);
        if self.console.scroll == f32::MAX {
            self.console.follow_tail = true;
        }
        let scroll = if self.console.follow_tail {
            maxs
        } else {
            self.console.scroll.clamp(0.0, maxs)
        };
        if !self.console.follow_tail && scroll + 0.5 >= maxs {
            self.console.follow_tail = true;
        }
        self.console.scroll = scroll;
        let mut container = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(rgb(c_console_bg()))
            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(ROW_H)).y);
                let content = this.console.lines.len() as f32 * ROW_H;
                let maxs = (content - this.console_scroll.view_h.get()).max(0.0);
                let next = (this.console.scroll - dy).clamp(0.0, maxs);
                this.console.scroll = next;
                this.console.follow_tail = next + 0.5 >= maxs;
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.focus = Focus::Console;
                cx.notify();
            }));

        let first = (scroll / ROW_H).floor().max(0.0) as usize;
        let last = (((scroll + view_h) / ROW_H).ceil() as usize + 1).min(self.console.lines.len());
        for i in first..last {
            if i >= self.console.lines.len() {
                break;
            }
            let line = &self.console.lines[i];
            let top = i as f32 * ROW_H - scroll;
            let mut row = div()
                .absolute()
                .left(px(4.0))
                .top(px(top))
                .w(px((f32::from(self.window_size.width) - self.split - 40.0).max(40.0)))
                .h(px(ROW_H))
                .flex()
                .flex_row()
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(MONO_FAMILY)
                .text_size(RTF_BODY);
            for (text, color) in &line.runs {
                row = row.child(div().flex_none().text_color(rgb(*color)).child(text.clone()));
            }
            container = container.child(row);
        }
        let cell = self.console_scroll.view_h.clone();
        container = container.child(measure(cell));
        let bar_vh = self.console_scroll.view_h.clone();
        let bar = self.scrollbar_overlay(4, content_h, bar_vh, scroll, false, cx);
        container.child(bar)
    }

    fn console_bar(&mut self, window: &mut Window, w: f32, cx: &mut Context<Self>) -> Div {
        let running = self.console.running;
        let focused = self.focus == Focus::Console;
        let pad = 14.0;
        let input_h = 36.0;
        let clear_w = 58.0;
        let stop_w = if running { 58.0 } else { 0.0 };
        let buttons_w = clear_w + stop_w + if running { 8.0 } else { 0.0 };
        let input_x = pad + 20.0;
        let input_w = f32::max(120.0, w - input_x - pad - buttons_w - 12.0);

        let edit = edit_line(
            &self.console.input,
            "Type a command \u{2014} git or shell.  Tab completes, \u{2191}\u{2193} history, Ctrl+C stops",
            focused && !self.console.running,
            UI_FAMILY,
            UI,
            c_text(),
        );
        let input_box = div()
            .absolute()
            .left(px(input_x))
            .top(px(10.0))
            .w(px(input_w))
            .h(px(input_h))
            .px(px(9.0))
            .py(px(7.0))
            .rounded(px(6.0))
            .bg(rgb(if focused { mix(c_surface2(), c_accent(), 0.05) } else { c_surface2() }))
            .border_1()
            .border_color(if focused { rgb(c_accent()) } else { rgb(c_border()) })
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.focus = Focus::Console;
                this.update_suggestions();
                cx.notify();
            }))
            .child(edit);

        let protected_main = self.protected_main_blocked();
        let mut quick = div()
            .absolute()
            .left(px(pad))
            .top(px(55.0))
            .w(px((w - pad * 2.0).max(100.0)))
            .flex()
            .gap(px(6.0));
        for (qi, (label, cmd)) in [
            ("status", "git status"),
            ("log", "git log --oneline -20"),
            ("fetch", "git fetch --progress"),
            ("pull", "git pull --progress --no-edit"),
            ("push", "git push --progress"),
        ]
        .into_iter()
        .enumerate()
        {
            let cmd = cmd.to_string();
            let enabled = !running && !(protected_main && label == "push");
            quick = quick.child(
                div()
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        if this.repo.is_some() && !this.busy {
                            this.start_console(cmd.clone(), None, cx);
                        }
                    }))
                    .child(button(("btn-quick", qi), label, BtnKind::Subtle, true, enabled, Some(24.0))),
            );
        }
        if w > 760.0 {
            quick = quick.child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .h(px(24.0))
                    .flex()
                    .items_center()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child("Enter runs \u{00b7} Tab completes \u{00b7} \u{2191}\u{2193} history \u{00b7} Ctrl+C stops \u{00b7} full shell: pipes, flags and stdin all work"),
            );
        }
        let cwd_visible = !self.console.work_dir.is_empty() && w > 1100.0;

        div()
            .relative()
            .h(px(88.0))
            .w_full()
            .flex_none()
            .bg(rgb(c_surface()))
            .border_t_1()
            .border_color(rgb(c_border()))
            .child(
                div()
                    .absolute()
                    .left(px(pad - 2.0))
                    .top(px(10.0))
                    .w(px(20.0))
                    .h(px(input_h))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(PROMPT)
                    .text_color(rgb(if running { c_yellow() } else { c_accent() }))
                    .child("\u{276f}"),
            )
            .child(input_box)
            .child(
                div()
                    .absolute()
                    .right(px(pad))
                    .top(px(15.0))
                    .flex()
                    .gap(px(8.0))
                    .when(running, |d| {
                        d.child(
                            div()
                                .w(px(58.0))
                                .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.stop_console(cx)))
                                .child(button("btn-stop", "Stop", BtnKind::Danger, true, true, Some(26.0)).w(px(58.0))),
                        )
                    })
                    .child(
                        div()
                            .w(px(58.0))
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.console.clear();
                                cx.notify();
                            }))
                            .child(button("btn-clear", "Clear", BtnKind::Subtle, true, true, Some(26.0)).w(px(58.0))),
                    ),
            )
            .child(quick)
            .when(cwd_visible, |d| {
                d.child(
                    div()
                        .absolute()
                        .right(px(pad))
                        .top(px(55.0))
                        .w(px(320.0))
                        .h(px(24.0))
                        .flex()
                        .items_center()
                        .justify_end()
                        .font_family(MONO_FAMILY)
                        .text_size(MONO_SMALL)
                        .text_color(rgb(c_faint()))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(self.console.work_dir.clone()),
                )
            })
    }

    fn suggestions_popup(&mut self, w: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let pad = 14.0;
        let input_x = pad + 20.0;
        let input_w = f32::max(120.0, w - input_x - pad - 58.0 - 12.0);
        let popup_w = f32::max(220.0, f32::min(input_w, 620.0));
        let row_h = 27.0;
        let h = self.console.suggestions.len() as f32 * row_h + 8.0;
        let mut popup = div()
            .absolute()
            .left(px(input_x))
            .bottom(px(92.0))
            .w(px(popup_w))
            .h(px(h))
            .rounded(px(6.0))
            .bg(rgb(c_surface2()))
            .border_1()
            .border_color(rgb(c_border()))
            .p(px(4.0));
        let items = self.console.suggestions.clone();
        let selected = self.console.suggestion.unwrap_or(0);
        for (i, item) in items.iter().enumerate() {
            let pick = item.clone();
            let pick2 = pick.clone();
            let sel = i == selected;
            popup = popup.child(
                div()
                    .id(("sugg", i))
                    .relative()
                    .h(px(row_h - 2.0))
                    .w_full()
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .px(px(11.0))
                    .font_family(MONO_FAMILY)
                    .text_size(MONO_SMALL)
                    .text_color(rgb(if sel { c_text() } else { c_muted() }))
                    .when(sel, |d| d.bg(rgb(c_selection())))
                    .hover(|s| s.bg(rgb(c_surface3())))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.console.input.set_text(pick2.clone());
                        this.console.suggestions.clear();
                        cx.notify();
                    }))
                    .when(sel, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left(px(2.0))
                                .top(px(5.0))
                                .w(px(2.0))
                                .h(px(row_h - 12.0))
                                .rounded(px(1.0))
                                .bg(rgb(c_accent())),
                        )
                    })
                    .child(pick.clone()),
            );
        }
        dropdown_enter("console-suggestions-pop", popup)
    }

    // ------------------------------------------------------------ welcome

    pub fn welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let w = f32::from(self.window_size.width);
        let h = f32::from(self.window_size.height) - 56.0 - 28.0;
        let cw = 540.0;
        let ch = 430.0;
        let x = ((w - cw) / 2.0).max(16.0);
        let y = ((h - ch) / 2.0).max(16.0);
        let recent = self.recent_paths.clone();
        let view_h = self.recent.view_h.get();
        let content_h = recent.len() as f32 * ROW;
        // The list has a fixed height; clamp here as well because a removal can
        // leave the old offset past the new end and render an empty list.
        const RECENT_LIST_H: f32 = 122.0;
        let scroll = self.recent.scroll.clamp(0.0, (content_h - RECENT_LIST_H).max(0.0));
        self.recent.scroll = scroll;

        let mut recent_list = div()
            .relative()
            .w_full()
            .h(px(RECENT_LIST_H))
            .overflow_hidden()
            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(ROW)).y);
                let maxs = (this.recent_paths.len() as f32 * ROW - RECENT_LIST_H).max(0.0);
                this.recent.scroll = (this.recent.scroll - dy).clamp(0.0, maxs);
                cx.notify();
            }));
        if recent.is_empty() {
            recent_list = recent_list.child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(UI)
                    .text_color(rgb(c_faint()))
                    .child("No recent repositories yet"),
            );
        }
        for (i, path) in recent.iter().enumerate() {
            let top = i as f32 * ROW - scroll;
            if top + ROW < 0.0 || top > 122.0 {
                continue;
            }
            let exists = std::path::Path::new(path).is_dir();
            let name = crate::settings::file_name(path);
            let path = path.clone();
            let path2 = path.clone();
            let idx = i;
            recent_list = recent_list.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(top))
                    .w_full()
                    .h(px(ROW))
                    .id(("recent", i))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                        this.recent_sel = Some(idx);
                        if ev.click_count >= 2 {
                            this.open_repo(&path2, cx, true);
                        }
                        cx.notify();
                    }))
                    .on_mouse_down(MouseButton::Right, cx.listener(move |this: &mut Self, ev: &MouseDownEvent, _, cx| {
                        this.recent_sel = Some(idx);
                        let path = this.recent_paths.get(idx).cloned().unwrap_or_default();
                        this.open_menu(
                            Menu::new(f32::from(ev.position.x), f32::from(ev.position.y))
                                .item("Open", MenuAction::OpenRecent(path.clone()))
                                .item("Remove from list", MenuAction::RemoveRecent(path)),
                        );
                        cx.notify();
                    }))
                    .child(
                        div()
                            .px(px(5.0))
                            .py(px(1.0))
                            .h(px(ROW))
                            .w_full()
                            .child(
                                div()
                                    .id(("recent-row", i))
                                    .h(px(ROW - 2.0))
                                    .w_full()
                                    .rounded(px(5.0))
                                    .flex()
                                    .items_center()
                                    .pl(px(9.0))
                                    .pr(px(19.0))
                                    .gap(px(8.0))
                                    .when(self.recent_sel == Some(i), |d| d.bg(rgb(c_selection())))
                                    .hover(|s| s.bg(rgb(c_surface2())))
                                    .child(
                                        div()
                                            .w(px(18.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(px(10.0))
                                            .text_color(rgb(if exists { c_accent() } else { c_faint() }))
                                            .child("\u{25cf}"),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(20.0))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .text_ellipsis()
                                            .text_size(UI)
                                            .text_color(rgb(c_text()))
                                            .child(if name.is_empty() { path.clone() } else { name }),
                                    )
                                    .child(
                                        div()
                                            .min_w(px(0.0))
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .text_size(UI_SMALL)
                                            .text_color(rgb(c_faint()))
                                            .whitespace_nowrap()
                                            .child(path),
                                    ),
                            ),
                    ),
            );
        }
        let cell = self.recent.view_h.clone();
        recent_list = recent_list.child(measure(cell));
        let _ = view_h;
        let _ = content_h;

        let card = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(cw))
            .h(px(ch))
            .rounded(px(14.0))
            .bg(rgb(c_surface()))
            .border_1()
            .border_color(rgb(c_border()))
            .child(
                div()
                    .absolute()
                    .left(px((cw - 56.0) / 2.0))
                    .top(px(30.0))
                    .child(app_logo(56.0, 8.0, window.scale_factor())),
            )
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(96.0))
                    .w(px(cw))
                    .h(px(38.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(TITLE_BIG)
                    .text_color(rgb(c_text()))
                    .child(crate::settings::NAME),
            )
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(134.0))
                    .w(px(cw))
                    .h(px(22.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(UI)
                    .text_color(rgb(c_muted()))
                    .child(crate::settings::TAGLINE),
            )
            .child(
                div()
                    .absolute()
                    .left(px((cw - 190.0) / 2.0))
                    .top(px(172.0))
                    .w(px(190.0))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.open_repo_dialog(cx)))
                    .child(button("btn-open-repository", "Open repository", BtnKind::Primary, false, true, Some(42.0)).w(px(190.0))),
            )
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(218.0))
                    .w(px(cw))
                    .h(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_accent()))
                    .cursor_pointer()
                    .hover(|s| s.text_color(rgb(c_text())))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.prompt_clone(cx)))
                    .child("clone from a URL"),
            )
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(242.0))
                    .w(px(cw))
                    .h(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child("or drop a folder anywhere on this window"),
            )
            .child(
                div()
                    .absolute()
                    .left(px(28.0))
                    .top(px(268.0))
                    .w(px(200.0))
                    .h(px(18.0))
                    .flex()
                    .items_center()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(UI_SEMI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child("RECENT"),
            )
            .child(
                div()
                    .absolute()
                    .left(px(20.0))
                    .top(px(290.0))
                    .w(px(cw - 40.0))
                    .child(recent_list),
            );

        div()
            .relative()
            .size_full()
            .bg(rgb(c_bg()))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                if this.focus != Focus::None {
                    this.focus = Focus::None;
                    cx.notify();
                }
            }))
            .child(card)
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px((h - 40.0).max(0.0)))
                    .w(px(w))
                    .h(px(22.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child("Git runs locally on your machine \u{00b7} Ctrl+O opens a repository"),
            )
    }
}

// ------------------------------------------------------------ menus and modal

impl EchoApp {
    pub fn menu_view(&mut self, menu: Menu, cx: &mut Context<Self>) -> Div {
        // Keep the popup inside the window. Menus are opened at the pointer
        // position, which near the right or bottom edge would otherwise clip
        // the menu off-screen.
        let viewport_w = f32::from(self.window_size.width);
        let viewport_h = f32::from(self.window_size.height);
        let margin = 8.0;
        let content_h = 10.0
            + menu
                .items
                .iter()
                .map(|item| if item.separator { 9.0 } else { 22.0 })
                .sum::<f32>();
        // Long menus (for example the branch dropdown) are capped to the
        // window height and scrolled instead of running off-screen, where the
        // last entries could never be reached.
        let available_h = (viewport_h - margin * 2.0).max(40.0);
        let view_h = content_h.min(available_h);
        let max_scroll = (content_h - view_h).max(0.0);
        let scroll = self.menu_scroll.clamp(0.0, max_scroll);
        self.menu_scroll = scroll;
        let max_x = (viewport_w - menu.width - margin).max(margin);
        let max_y = (viewport_h - view_h - margin).max(margin);
        let x = menu.x.clamp(margin, max_x);
        let y = menu.y.clamp(margin, max_y);

        let mut inner = div()
            .absolute()
            .left(px(0.0))
            .top(px(-scroll))
            .w_full()
            .py(px(5.0))
            .px(px(3.0))
            .flex()
            .flex_col();
        for (mi, item) in menu.items.clone().into_iter().enumerate() {
            if item.separator {
                inner = inner.child(
                    div()
                        .h(px(9.0))
                        .w_full()
                        .flex()
                        .items_center()
                        .px(px(5.0))
                        .child(div().h(px(1.0)).w_full().bg(rgb(c_border()))),
                );
                continue;
            }
            let action = item.action.clone();
            let label = if item.checked {
                format!("\u{2713}  {}", item.label)
            } else {
                format!("    {}", item.label)
            };
            inner = inner.child(
                div()
                    .id(("menu-item", mi))
                    .mx(px(0.0))
                    .h(px(22.0))
                    .w_full()
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .px(px(6.0))
                    .text_size(UI)
                    .text_color(rgb(c_text()))
                    .whitespace_nowrap()
                    .hover(|s| s.bg(rgb(c_surface3())))
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        this.menu = None;
                        this.run_menu_action(action.clone(), cx);
                        cx.notify();
                    }))
                    .child(label),
            );
        }
        let box_el = div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(menu.width))
            .h(px(view_h))
            .relative()
            .overflow_hidden()
            .rounded(px(6.0))
            .bg(rgb(c_surface2()))
            .border_1()
            .border_color(rgb(c_border()))
            .on_scroll_wheel(cx.listener(move |this, ev: &ScrollWheelEvent, _, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(22.0)).y);
                this.menu_scroll = (this.menu_scroll - dy).clamp(0.0, max_scroll);
                cx.stop_propagation();
                cx.notify();
            }))
            // Keep clicks inside the menu from reaching the full-screen
            // dismiss layer, which would close the menu on mouse-down before
            // the item's mouse-up handler can run its action.
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
            .child(inner);
        let box_el = dropdown_enter("menu-pop", box_el);
        div()
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .size_full()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.menu = None;
                cx.notify();
            }))
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .size_full()
                    .on_mouse_down(MouseButton::Right, cx.listener(|this, _, _, cx| {
                        this.menu = None;
                        cx.notify();
                    })),
            )
            .child(box_el)
    }

    pub fn run_menu_action(&mut self, action: MenuAction, cx: &mut Context<Self>) {
        match action {
            MenuAction::OpenRepo => self.open_repo_dialog(cx),
            MenuAction::CloneRepo => self.prompt_clone(cx),
            MenuAction::NewBranch => self.new_branch(cx),
            MenuAction::BranchInspector => self.open_branch_inspector(cx),
            MenuAction::Fetch => {
                self.run_console_command("git fetch --progress".into(), Some("Fetch complete".into()), cx)
            }
            MenuAction::Checkout(b) => self.checkout(&b, cx),
            MenuAction::StashApply(k) => {
                let selector = self.stash_selector(&k);
                self.run_git_action(
                    format!("stash apply {}", crate::git::quote(&selector)),
                    Some("Stash applied".into()),
                    cx,
                )
            }
            MenuAction::StashPop(k) => {
                let selector = self.stash_selector(&k);
                self.run_git_action(
                    format!("stash pop {}", crate::git::quote(&selector)),
                    Some("Stash popped".into()),
                    cx,
                )
            }
            MenuAction::StashDrop(k) => self.confirm_drop_stash(k, cx),
            MenuAction::CopyText(t) => self.copy_text(&t, cx),
            MenuAction::Stage => self.stage_selected(cx),
            MenuAction::Unstage => self.unstage_selected(cx),
            MenuAction::Discard => self.discard_selected(cx),
            MenuAction::Resolve => self.resolve_selected(cx),
            MenuAction::OpenFile => self.open_selected_file(cx),
            MenuAction::RevealPath(p) => self.reveal(&p, cx),
            MenuAction::CopyPath(p) => self.copy_text(&p, cx),
            MenuAction::CopyHash(h) => self.copy_text(&h, cx),
            MenuAction::CopySubject(s) => self.copy_text(&s, cx),
            MenuAction::ShowInConsole(cmd) => {
                self.tab = 2;
                self.focus = Focus::Console;
                self.start_console(cmd, None, cx);
            }
            MenuAction::OpenRecent(p) => self.open_repo(&p, cx, true),
            MenuAction::RemoveRecent(p) => {
                settings::remove_recent(&p);
                self.refresh_recent();
                cx.notify();
            }
            MenuAction::None => {}
        }
    }

    pub fn modal_view(&mut self, modal: Modal, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let danger = modal.danger;
        let mut card = div()
            .w(px(470.0))
            .rounded(px(8.0))
            .bg(rgb(c_bg()))
            .border_1()
            .border_color(rgb(c_border()))
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(px(16.0))
                    .text_color(rgb(c_text()))
                    .child(modal.title.clone()),
            )
            .child(
                div()
                    .text_size(UI)
                    .text_color(rgb(c_muted()))
                    .w_full()
                    .child(modal.message.clone()),
            );
        if let Some(prompt) = &modal.prompt {
            let focused = self.focus == Focus::Prompt;
            let edit = edit_line(prompt, "", focused, UI_FAMILY, UI, c_text());
            card = card.child(
                div()
                    .w_full()
                    .h(px(36.0))
                    .px(px(9.0))
                    .py(px(7.0))
                    .rounded(px(6.0))
                    .bg(rgb(c_surface2()))
                    .border_1()
                    .border_color(if focused { rgb(c_accent()) } else { rgb(c_border()) })
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.focus = Focus::Prompt;
                        cx.notify();
                    }))
                    .child(edit),
            );
        }
        if let Some(details) = &modal.details {
            card = card.child(
                div()
                    .w_full()
                    .h(px(130.0))
                    .rounded(px(2.0))
                    .bg(rgb(c_console_bg()))
                    .border_1()
                    .border_color(rgb(c_border()))
                    .p(px(8.0))
                    .overflow_hidden()
                    .font_family(MONO_FAMILY)
                    .text_size(MONO_SMALL)
                    .text_color(rgb(c_muted()))
                    .child(details.clone()),
            );
        }
        let ok_label = modal.ok.clone();
        let cancel_label = modal.cancel.clone();
        let mut buttons = div().flex().justify_end().gap(px(10.0)).child(
            div()
                .when_some(cancel_label, |d, label| {
                    d.child(
                        div()
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.cancel_modal(cx)))
                            .child(button("btn-modal-cancel", label, BtnKind::Ghost, false, true, Some(34.0)).w(px(90.0))),
                    )
                }),
        );
        buttons = buttons.child(
            div()
                .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.submit_modal(cx)))
                .child(
                    button("btn-modal-ok", 
                        ok_label,
                        if danger { BtnKind::Danger } else { BtnKind::Primary },
                        false,
                        true,
                        Some(34.0),
                    )
                    .w(px(96.0)),
                ),
        );
        card = card.child(buttons);

        div()
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(hsla_of(0x000000, 0.35))
            .child(card)
    }

    pub fn update_popup_view(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let status = update::status();
        let failed = matches!(status, UpdateStatus::Error(_));
        let (title, detail, version, stage) = match &status {
            UpdateStatus::Downloading { version } => (
                "Downloading update",
                "EchoGit2 is fetching the new version. The app will restart when it is ready.",
                Some(version.clone()),
                "Downloading",
            ),
            UpdateStatus::Installing { version } => (
                "Installing update",
                "The new version is ready. EchoGit2 will restart now.",
                Some(version.clone()),
                "Installing",
            ),
            UpdateStatus::Error(err) => (
                "Update failed",
                err.as_str(),
                None,
                "Update failed",
            ),
            _ => (
                "Updating EchoGit2",
                "Preparing the latest version\u{2026}",
                None,
                "Preparing",
            ),
        };

        let accent = if failed { c_red() } else { c_accent() };
        let badge = div()
            .w(px(48.0))
            .h(px(48.0))
            .flex_none()
            .rounded(px(14.0))
            .bg(hsla_of(accent, 0.13))
            .border_1()
            .border_color(hsla_of(accent, 0.35))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(px(23.0))
                    .text_color(rgb(accent))
                    .child(if failed { "!" } else { "\u{2193}" })
                    .with_animation(
                        "update-arrow",
                        Animation::new(Duration::from_millis(900))
                            .repeat()
                            .with_easing(ease_in_out),
                        move |el, t| {
                            if failed {
                                el
                            } else {
                                let bob = (t * std::f32::consts::TAU).sin() * 2.5;
                                el.mt(px(-bob))
                            }
                        },
                    ),
            );

        let mut header = div()
            .flex()
            .items_center()
            .gap(px(14.0))
            .child(badge)
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .font_family(UI_SEMI_FAMILY)
                            .text_size(px(16.0))
                            .text_color(rgb(c_text()))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(UI_SMALL)
                            .text_color(rgb(c_muted()))
                            .line_height(px(18.0))
                            .child(detail.to_string()),
                    ),
            );
        if let Some(version) = version {
            header = header.child(
                div()
                    .flex_none()
                    .h(px(22.0))
                    .px(px(8.0))
                    .rounded(px(11.0))
                    .bg(rgb(c_surface2()))
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_muted()))
                    .flex()
                    .items_center()
                    .child(format!("v{version}")),
            );
        }

        let mut card = div()
            .w(px(440.0))
            .rounded(px(12.0))
            .bg(rgb(c_surface()))
            .border_1()
            .border_color(rgb(c_border()))
            .p(px(22.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(header);

        if failed {
            card = card.child(
                div().flex().justify_end().child(
                    div()
                        .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.dismiss_update_popup(cx);
                        }))
                        .child(
                            button(
                                "update-popup-close",
                                "Close",
                                BtnKind::Ghost,
                                false,
                                true,
                                Some(32.0),
                            )
                            .w(px(92.0)),
                        ),
                ),
            );
        } else {
            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(UI_SMALL)
                                    .text_color(rgb(c_faint()))
                                    .child(stage),
                            )
                            .child(loading_dots(5.0, c_accent())),
                    )
                    .child(indeterminate_bar(396.0, 4.0, c_accent()))
                    .child(
                        div()
                            .text_size(UI_SMALL)
                            .text_color(rgb(c_faint()))
                            .child("Keep the app open while the update is running."),
                    ),
            );
        }

        div()
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(hsla_of(0x000000, 0.45))
            .occlude()
            .child(dropdown_enter("update-popup-card", card))
    }
}

// ------------------------------------------------------------ root render

impl Render for EchoApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.window_size = window.viewport_size();
        let want_title = match &self.repo {
            Some(r) => {
                let name = crate::settings::file_name(r);
                format!("{} — {}", crate::settings::title(), if name.is_empty() { r.clone() } else { name })
            }
            None => crate::settings::title(),
        };
        if want_title != self.last_title {
            window.set_window_title(&want_title);
            self.last_title = want_title;
        }
        let top = self.top_bar(window, cx);
        let weak = cx.weak_entity();
        let body = if self.repo.is_some() {
            self.main_area(window, cx)
        } else {
            self.welcome(window, cx)
        };
        let status = self.status_bar(window, cx);
        let menu = self.menu.clone().map(|m| self.menu_view(m, cx));
        let modal = self.modal.clone().map(|m| self.modal_view(m, window, cx));
        let update_popup = self
            .update_popup
            .then(|| self.update_popup_view(window, cx));
        let mut root = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c_bg()))
            .font_family(UI_FAMILY)
            .text_size(UI)
            .text_color(rgb(c_text()))
            .track_focus(&self.focus_handle)
            .key_context("EchoGit")
            .on_action(cx.listener(|this, _: &crate::app::CompleteSuggestion, _, cx| {
                this.complete_suggestion(cx);
            }))
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                this.handle_key(ev, window, cx);
            }))
            .on_mouse_move(cx.listener(|this: &mut Self, ev: &MouseMoveEvent, _, cx| {
                if let Some((id, off)) = this.bar_drag {
                    let view_h = this.bar_view_h(id);
                    let content = this.bar_content_h(id);
                    let track_h = (view_h - 8.0).max(1.0);
                    let thumb_h = f32::max(30.0, track_h * view_h / content.max(1.0));
                    let span = (track_h - thumb_h).max(1.0);
                    let maxs = (content - view_h).max(0.0);
                    let py = (f32::from(ev.position.y) - 4.0 - off).clamp(0.0, span);
                    this.bar_set_scroll(id, maxs * py / span);
                    cx.notify();
                }
            }))
            .on_drop::<gpui_kit::ExternalPaths>(move |paths, _window, app| {
                if let Some(p) = paths.0.first() {
                    let dir = if p.is_file() {
                        p.parent().map(|x| x.to_path_buf()).unwrap_or_else(|| p.clone())
                    } else {
                        p.clone()
                    };
                    let _ = weak.update(app, |this, cx| {
                        this.open_repo(&dir.to_string_lossy(), cx, true);
                    });
                }
            })
            .can_drop(|drag, _window, _cx| drag.is::<gpui_kit::ExternalPaths>())
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.bar_drag.take().is_some() {
                        cx.notify();
                    }
                    if this.drag_split.take().is_some() {
                        cx.notify();
                    }
                }),
            )
            .child(top)
            .child(div().flex_1().min_h_0().w_full().flex().flex_col().relative().child(body))
            .child(status);
        if let Some(menu) = menu {
            root = root.child(menu);
        }
        if let Some(modal) = modal {
            root = root.child(modal);
        }
        if let Some(update_popup) = update_popup {
            root = root.child(update_popup);
        }
        root
    }
}
