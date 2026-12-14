//! Conflict resolver window (port of `ConflictResolverForm.cs`).

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use gpui_kit::{InteractiveElement, ParentElement, StatefulInteractiveElement, Styled};

use crate::app::EchoApp;
use crate::conflict::{self, Choice, ConflictDoc, DocMode};
use crate::git::GitClient;
use crate::theme::*;
use crate::ui::*;

const ROW_H: f32 = 17.0;

#[derive(Clone, Debug)]
pub enum RAction {
    Jump(usize),
    AcceptAll(Choice),
    Restore,
    OpenExternal,
    Reveal,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ModalKind {
    KeepDeleted,
    Restore,
    Discard,
}

pub struct ResolverView {
    git: GitClient,
    repo: String,
    doc: ConflictDoc,
    path: String,
    main: Option<WeakEntity<EchoApp>>,
    current: usize,
    initial_regions: usize,
    dirty: bool,
    user_edited: bool,
    editor: TextEdit,
    scroll: f32,
    view_h: Rc<Cell<f32>>,
    hot: bool,
    focus_handle: FocusHandle,
    status_text: String,
    status_color: u32,
    enc: usize,
    eol: usize,
    stage_after: bool,
    menu: Option<Vec<(String, RAction)>>,
    menu_at: (f32, f32),
    menu_scroll: f32,
    modal: Option<(String, String, String, bool, ModalKind)>,
    in_rebase: bool,
    caret_drag: bool,
}

impl ResolverView {
    pub fn new(
        git: GitClient,
        repo: String,
        path: String,
        main: WeakEntity<EchoApp>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut doc = ConflictDoc::default();
        doc.load(&git, &repo, &path);
        let in_rebase = detect_rebase(&git, &repo);
        let initial = doc.editor_text();
        let mut view = Self {
            git,
            repo,
            path,
            main: Some(main),
            current: 0,
            initial_regions: doc.regions.len(),
            dirty: false,
            user_edited: false,
            editor: TextEdit::with(initial),
            scroll: 0.0,
            view_h: Rc::new(Cell::new(0.0)),
            hot: false,
            focus_handle: cx.focus_handle(),
            status_text: String::new(),
            status_color: c_muted(),
            enc: 0,
            eol: if doc.line_end() == "\n" { 1 } else { 0 },
            stage_after: true,
            menu: None,
            menu_at: (0.0, 0.0),
            menu_scroll: 0.0,
            modal: None,
            in_rebase,
            caret_drag: false,
            doc,
        };
        view.enc = view.doc.encoding_names().iter().position(|n| {
            n == match view.doc.encoding_kind() {
                crate::conflict::EncodingKind::Utf8 => "UTF-8",
                crate::conflict::EncodingKind::Utf8Bom => "UTF-8 (BOM)",
                crate::conflict::EncodingKind::Utf16 => "UTF-16",
                crate::conflict::EncodingKind::Ansi => "ANSI",
            }
        }).unwrap_or(0);
        view.update_status();
        window.focus(&view.focus_handle, cx);
        let weak = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            weak.update(cx, |this, cx| this.close_requested(window, cx))
                .unwrap_or(true)
        });
        view
    }

    fn text_mode(&self) -> bool {
        self.doc.mode == DocMode::Text
    }

    fn too_big(&self) -> bool {
        self.text_mode() && self.doc.lines.len() > conflict::MAX_COLOR_LINES
    }

    fn update_status(&mut self) {
        if self.text_mode() {
            if self.doc.regions.is_empty() {
                self.status_color = c_green();
                self.status_text = format!(
                    "All conflicts resolved. Save writes the file{}",
                    if self.stage_after { " and stages it." } else { "." }
                );
            } else {
                self.status_color = c_muted();
                let n = self.doc.regions.len();
                self.status_text = format!(
                    "{n} {} left - pick a side, keep both, or edit the marked lines. Ctrl+S saves.",
                    if n == 1 { "conflict" } else { "conflicts" }
                );
            }
        } else {
            self.status_color = c_muted();
            self.status_text = "Pick which whole file version to keep. The result is staged automatically.".into();
        }
    }

    fn side_hint(&self) -> String {
        if self.doc.mode == DocMode::Binary {
            return "This is a binary file - its two versions cannot be merged line by line. Pick which whole file to keep, then save or use the buttons.".into();
        }
        if self.doc.mode == DocMode::Deleted {
            return "One side deleted this file while the other side has content for it. Pick which version of the whole file to keep.".into();
        }
        if self.doc.synthetic {
            return "One side of the merge deleted this file. The views below show each side's whole file - keep one side, or use the Keep file deleted button.".into();
        }
        let side = if self.in_rebase {
            "Blue = what your rebased branch has so far.   Red = the commit being replayed.".to_string()
        } else {
            format!(
                "Blue = your branch ({}).   Red = the incoming changes being merged in.",
                self.doc.current_branch
            )
        };
        format!("{side}   You can also edit the text yourself and delete the <<<< ==== >>>> lines. Ctrl+S saves.")
    }

    fn sync_from_editor(&mut self) {
        if !self.user_edited || !self.text_mode() {
            return;
        }
        let text = self.editor.text.replace("\r\n", "\n").replace('\r', "\n");
        self.doc.set_text(&text);
        self.user_edited = false;
        self.dirty = true;
        self.update_status();
    }

    fn rebuild_editor(&mut self) {
        self.editor = TextEdit::with(self.doc.editor_text());
        self.scroll = self.scroll.clamp(0.0, (self.doc.lines.len() as f32 * ROW_H - 100.0).max(0.0));
    }

    fn resolve_current(&mut self, choice: Choice, cx: &mut Context<Self>) {
        if !self.text_mode() {
            return;
        }
        if self.doc.synthetic
            && choice == Choice::Incoming
            && !self.doc.incoming_side_exists
        {
            self.ask_keep_deleted(cx);
            return;
        }
        if self.doc.synthetic && choice == Choice::Current && !self.doc.current_side_exists {
            self.ask_keep_deleted(cx);
            return;
        }
        self.sync_from_editor();
        if self.doc.regions.is_empty() {
            cx.notify();
            return;
        }
        let mut i = self.current;
        if i >= self.doc.regions.len() {
            i = self.doc.regions.len() - 1;
        }
        self.doc.resolve_conflict(i, choice);
        self.user_edited = false;
        self.dirty = true;
        self.rebuild_editor();
        self.current = i.min(self.doc.regions.len().saturating_sub(1));
        self.update_status();
        self.goto(self.current);
        cx.notify();
    }

    fn accept_all(&mut self, choice: Choice, cx: &mut Context<Self>) {
        if !self.text_mode() {
            return;
        }
        self.sync_from_editor();
        self.doc.accept_all(choice);
        self.user_edited = false;
        self.dirty = true;
        self.current = 0;
        self.rebuild_editor();
        self.update_status();
        cx.notify();
    }

    fn goto(&mut self, i: usize) {
        if self.doc.regions.is_empty() {
            self.current = 0;
            return;
        }
        let n = self.doc.regions.len();
        let idx = if i >= n { 0 } else { i };
        self.current = idx;
        let line = self.doc.regions[idx].start_line;
        let target = line as f32 * ROW_H - 16.0;
        let vh = self.view_h.get().max(100.0);
        let maxs = (self.doc.lines.len() as f32 * ROW_H - vh).max(0.0);
        self.scroll = target.clamp(0.0, maxs);
    }

    fn ask_keep_deleted(&mut self, cx: &mut Context<Self>) {
        self.modal = Some((
            "Keep the file deleted?".into(),
            "The file will be removed and its deletion recorded as the resolution.".into(),
            "Keep deleted".into(),
            true,
            ModalKind::KeepDeleted,
        ));
        cx.notify();
    }

    fn keep_deleted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let r = self.git.remove_path(&self.path);
        if !r.ok() {
            self.status_color = c_red();
            self.status_text = format!("git rm failed: {}", r.text());
            cx.notify();
            return;
        }
        self.finish(window, cx);
    }

    fn take_whole_file(&mut self, ours: bool, window: &mut Window, cx: &mut Context<Self>) {
        let r = self.git.checkout_side(&self.path, ours);
        if !r.ok() {
            self.status_color = c_red();
            self.status_text = format!("Git could not take that version: {}", r.text());
            cx.notify();
            return;
        }
        let s = self.git.stage(&self.path);
        if !s.ok() {
            self.status_color = c_red();
            self.status_text = format!("File taken but staging failed: {}", s.text());
            cx.notify();
            return;
        }
        self.finish(window, cx);
    }

    /// Notify the main window and release the resolver, without touching the
    /// window itself. `resolved` controls the toast: closing or discarding the
    /// window must not claim that the conflict was resolved.
    fn leave(&mut self, resolved: bool, cx: &mut Context<Self>) {
        if let Some(main) = self.main.take() {
            let path = self.path.clone();
            let _ = main.update(cx, |app, cx| {
                if resolved {
                    app.toast(format!("Conflict resolved: {path}"), false, cx);
                }
                app.refresh_all(false, cx);
            });
        }
    }

    fn finish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave(true, cx);
        window.remove_window();
    }

    fn close_without_saving(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave(false, cx);
        window.remove_window();
    }

    /// Called for the OS close button. Unsaved work opens the discard prompt
    /// instead of disappearing silently.
    fn close_requested(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> bool {
        let changed = self.dirty || self.user_edited || self.doc.regions.len() != self.initial_regions;
        if changed && self.main.is_some() {
            self.modal = Some((
                "Discard the resolution?".into(),
                "The file keeps its conflict markers, exactly as it was when you opened this window."
                    .into(),
                "Discard".into(),
                true,
                ModalKind::Discard,
            ));
            cx.notify();
            return false;
        }
        self.leave(false, cx);
        true
    }

    fn try_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.text_mode() {
            // Binary and deleted conflicts are resolved by picking a whole
            // file version; saving text would have nothing to write.
            self.status_color = c_red();
            self.status_text = "Pick a file version with the buttons above.".into();
            cx.notify();
            return;
        }
        self.sync_from_editor();
        self.doc.parse();
        if !self.doc.regions.is_empty() {
            let n = self.doc.regions.len();
            self.status_color = c_red();
            self.status_text = format!(
                "There {} still {n} {} - resolve them (or edit the markers away) before saving.",
                if n == 1 { "is" } else { "are" },
                if n == 1 { "conflict" } else { "conflicts" }
            );
            self.goto(0);
            cx.notify();
            return;
        }
        let encs = self.doc.encoding_names();
        let enc = encs.get(self.enc).cloned().unwrap_or_else(|| "UTF-8".into());
        self.doc.set_encoding(&enc);
        self.doc.set_line_ending(if self.eol == 1 { "LF" } else { "CRLF" });
        if let Err(e) = self.doc.save() {
            self.status_color = c_red();
            self.status_text = format!("Writing {} failed: {e}", self.doc.path_rel);
            cx.notify();
            return;
        }
        if self.stage_after {
            let s = self.git.stage(&self.path);
            if !s.ok() {
                self.status_color = c_yellow();
                self.status_text = format!("Saved, but staging failed: {}", s.text());
                cx.notify();
                return;
            }
        }
        self.finish(window, cx);
    }

    fn try_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let changed = self.dirty || self.user_edited || self.doc.regions.len() != self.initial_regions;
        if changed {
            self.modal = Some((
                "Discard the resolution?".into(),
                "The file keeps its conflict markers, exactly as it was when you opened this window.".into(),
                "Discard".into(),
                true,
                ModalKind::Discard,
            ));
            cx.notify();
            return;
        }
        // Closing without resolving is not a resolution.
        self.close_without_saving(window, cx);
    }
}

fn detect_rebase(git: &GitClient, repo: &str) -> bool {
    for dir in ["rebase-merge", "rebase-apply"] {
        let r = git.run(&format!("rev-parse --git-path {dir}"));
        if !r.ok() {
            continue;
        }
        let p = std::path::Path::new(repo).join(r.out.trim());
        if p.is_dir() {
            return true;
        }
    }
    false
}

fn viewport_size(window: &mut Window) -> (f32, f32) {
    let size = window.viewport_size();
    (f32::from(size.width), f32::from(size.height))
}

impl Render for ResolverView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = format!("Resolve conflict - {}", self.doc.path_rel);
        let hint = self.side_hint();
        let counter = if self.doc.regions.is_empty() {
            ("no conflicts left".to_string(), c_green())
        } else {
            (
                format!("conflict {} of {}", self.current + 1, self.doc.regions.len()),
                c_muted(),
            )
        };
        let text_mode = self.text_mode();
        let has = !self.doc.regions.is_empty();
        // In text mode a side can only be accepted while a conflict region is
        // present. Binary/deleted conflicts have no regions, so their
        // whole-file buttons depend only on whether that side exists.
        let side_ready = !text_mode || has;
        let cur_enabled = side_ready && self.doc.current_side_exists;
        let inc_enabled = side_ready && self.doc.incoming_side_exists;
        let both_enabled = text_mode && has && self.doc.current_side_exists && self.doc.incoming_side_exists;
        let del_visible = self.doc.mode == DocMode::Deleted || !self.doc.current_side_exists || !self.doc.incoming_side_exists;
        let can_save = text_mode && !self.too_big();

        let cur_label = if text_mode {
            "Accept current"
        } else if self.doc.mode == DocMode::Binary {
            "Take current file"
        } else {
            "Restore current version"
        };
        let inc_label = if text_mode {
            "Accept incoming"
        } else if self.doc.mode == DocMode::Binary {
            "Take incoming file"
        } else {
            "Restore incoming version"
        };

        // header
        let head = div()
            .relative()
            .h(px(64.0))
            .w_full()
            .flex_none()
            .bg(rgb(c_surface()))
            .border_b_1()
            .border_color(rgb(c_border()))
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(9.0))
                    .w(px(760.0))
                    .h(px(24.0))
                    .font_family(MONO_FAMILY)
                    .text_size(MONO)
                    .text_color(rgb(c_text()))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(title),
            )
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(35.0))
                    .w(px(1010.0))
                    .h(px(22.0))
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_muted()))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(hint),
            );

        // toolbar
        let cur_w = button_width(window, cur_label, false);
        let inc_w = button_width(window, inc_label, false);
        let both_w = button_width(window, "Keep both", false);
        let del_w = button_width(window, "Keep file deleted", false);
        let mut x = 14.0;
        let y = (46.0 - 30.0) / 2.0;
        let mut tool = div().relative().h(px(46.0)).w_full().flex_none().bg(rgb(c_bg()));
        tool = tool.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(cur_w))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        if this.text_mode() {
                            this.resolve_current(Choice::Current, cx)
                        } else {
                            this.take_whole_file(true, window, cx)
                        }
                    }),
                )
                .child(button("btn-current", cur_label, BtnKind::Primary, false, cur_enabled, Some(30.0)).w(px(cur_w))),
        );
        x += cur_w + 8.0;
        tool = tool.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(inc_w))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        if this.text_mode() {
                            this.resolve_current(Choice::Incoming, cx)
                        } else {
                            this.take_whole_file(false, window, cx)
                        }
                    }),
                )
                .child(
                    button("btn-incoming", inc_label, BtnKind::Danger, false, inc_enabled, Some(30.0))
                        .w(px(inc_w))
                        .when(inc_enabled, |d| {
                            d.bg(rgb(c_incoming_fill())).border_1().border_color(rgb(c_red())).text_color(rgb(c_incoming_text()))
                        }),
                ),
        );
        x += inc_w + 8.0;
        tool = tool.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(both_w))
                .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.resolve_current(Choice::Both, cx)))
                .child(button("btn-keep-both", "Keep both", BtnKind::Ghost, false, both_enabled, Some(30.0)).w(px(both_w))),
        );
        x += both_w + 8.0;
        if del_visible {
            tool = tool.child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(del_w))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| this.ask_keep_deleted(cx)))
                    .child(button("btn-keep-deleted", "Keep file deleted", BtnKind::Danger, false, true, Some(30.0)).w(px(del_w))),
            );
        }

        let nav_visible = text_mode && has && !self.too_big();
        let w = f32::from(window.viewport_size().width);
        let nav_w = 30.0;
        let next_x = w - 14.0 - nav_w;
        let prev_x = next_x - 6.0 - nav_w;
        let counter_x = prev_x - 4.0 - 124.0;
        let jump_w = button_width(window, "Conflicts \u{25be}", false);
        let bulk_w = button_width(window, "More \u{25be}", false);
        let jump_x = counter_x - 10.0 - jump_w;
        let bulk_x = jump_x - 2.0 - bulk_w;
        if nav_visible {
            tool = tool.child(
                div()
                    .absolute()
                    .left(px(next_x))
                    .top(px(y))
                    .w(px(nav_w))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        let n = this.doc.regions.len();
                        if n > 0 {
                            let i = if this.current + 1 >= n { 0 } else { this.current + 1 };
                            this.current = i;
                            this.goto(i);
                        }
                        cx.notify();
                    }))
                    .child(button("btn-prev", "\u{25b6}", BtnKind::Subtle, false, true, Some(30.0)).w(px(nav_w))),
            );
                        tool = tool.child(
                div()
                    .absolute()
                    .left(px(bulk_x))
                    .top(px(y))
                    .w(px(bulk_w))
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this: &mut Self, _, window, cx| {
                        this.menu = Some(vec![
                            ("Accept current in ALL conflicts".into(), RAction::AcceptAll(Choice::Current)),
                            ("Accept incoming in ALL conflicts".into(), RAction::AcceptAll(Choice::Incoming)),
                            ("Keep BOTH sides in all conflicts".into(), RAction::AcceptAll(Choice::Both)),
                            ("Restore the original conflicted text".into(), RAction::Restore),
                            ("Open the file in an external editor".into(), RAction::OpenExternal),
                            ("Reveal the file in Explorer".into(), RAction::Reveal),
                        ]);
                        this.menu_scroll = 0.0;
                        let (vw, vh) = viewport_size(window);
                        let menu_w = 300.0;
                        let menu_h: f32 = 142.0_f32.min((vh - 16.0).max(40.0));
                        let x = (bulk_x + bulk_w - menu_w)
                            .clamp(8.0, (vw - menu_w - 8.0).max(8.0));
                        let y = 108.0f32.clamp(8.0, (vh - menu_h - 8.0).max(8.0));
                        this.menu_at = (x, y);
                        cx.notify();
                    }))
                    .child(button("btn-more", "More \u{25be}", BtnKind::Subtle, false, true, Some(30.0)).w(px(bulk_w))),
            );
            tool = tool.child(
                div()
                    .absolute()
                    .left(px(jump_x))
                    .top(px(y))
                    .w(px(jump_w))
                    .on_mouse_up(MouseButton::Left, cx.listener(move |this: &mut Self, _, window, cx| {
                        let mut items = Vec::new();
                        for (i, r) in this.doc.regions.iter().enumerate() {
                            items.push((format!("Conflict {} - line {}", i + 1, r.start_line + 1), RAction::Jump(i)));
                        }
                        let count = items.len().max(1);
                        this.menu = Some(items);
                        this.menu_scroll = 0.0;
                        let (vw, vh) = viewport_size(window);
                        let menu_w = 300.0;
                        let menu_h = (10.0 + count as f32 * 22.0).min((vh - 16.0).max(40.0));
                        let x = (jump_x + jump_w - menu_w)
                            .clamp(8.0, (vw - menu_w - 8.0).max(8.0));
                        let y = 108.0f32.clamp(8.0, (vh - menu_h - 8.0).max(8.0));
                        this.menu_at = (x, y);
                        cx.notify();
                    }))
                    .child(button("btn-conflicts", "Conflicts \u{25be}", BtnKind::Subtle, false, true, Some(30.0)).w(px(jump_w))),
            );
            tool = tool.child(
                div()
                    .absolute()
                    .left(px(prev_x))
                    .top(px(y))
                    .w(px(nav_w))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        let n = this.doc.regions.len();
                        if n > 0 {
                            let i = if this.current == 0 { n - 1 } else { this.current - 1 };
                            this.current = i;
                            this.goto(i);
                        }
                        cx.notify();
                    }))
                    .child(button("btn-next", "\u{25c0}", BtnKind::Subtle, false, true, Some(30.0)).w(px(nav_w))),
            );
            tool = tool.child(
                div()
                    .absolute()
                    .left(px(counter_x))
                    .top(px(y))
                    .w(px(124.0))
                    .h(px(30.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(UI_SEMI_SMALL)
                    .text_color(rgb(counter.1))
                    .child(counter.0.clone()),
            );
        }

        // editor
        let lines = self.doc.lines.clone();
        let kinds = conflict::classify_for_paint(&lines);
        let vh = {
            let v = self.view_h.get();
            if v <= 0.0 { 600.0 } else { v }
        };
        let maxs = (lines.len() as f32 * ROW_H - vh).max(0.0);
        self.scroll = self.scroll.clamp(0.0, maxs);
        let scroll = self.scroll;
        let mut editor = div()
            .relative()
            .w_full()
            .h(px(vh))
            .overflow_hidden()
            .bg(rgb(c_surface()))
            .on_mouse_down(MouseButton::Left, cx.listener(|this: &mut Self, ev: &MouseDownEvent, _, cx| {
                let line = (((this.scroll + f32::from(ev.position.y) - 110.0) / ROW_H).floor().max(0.0)) as usize;
                let mut idx = 0usize;
                for (i, text) in this.editor.text.split('\n').enumerate() {
                    if i == line {
                        break;
                    }
                    idx += text.len() + 1;
                }
                this.editor.cursor = idx.min(this.editor.text.len());
                this.editor.anchor = this.editor.cursor;
                cx.notify();
            }))
            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(ROW_H)).y);
                let vh = this.view_h.get().max(100.0);
                let maxs = (this.doc.lines.len() as f32 * ROW_H - vh).max(0.0);
                this.scroll = (this.scroll - dy).clamp(0.0, maxs);
                cx.notify();
            }));
        let caret_line = self.editor.text[..self.editor.cursor.min(self.editor.text.len())].matches('\n').count();
        let first = (scroll / ROW_H).floor().max(0.0) as usize;
        let last = (((scroll + vh) / ROW_H).ceil() as usize + 1).min(lines.len());
        for i in first..last {
            if i >= lines.len() {
                break;
            }
            let (color, bg) = kinds[i].colors();
            let top = i as f32 * ROW_H - scroll;
            let mut row = div()
                .absolute()
                .left(px(4.0))
                .top(px(top))
                .w(px((w - 24.0).max(40.0)))
                .h(px(ROW_H))
                .font_family(MONO_FAMILY)
                .text_size(RTF_BODY)
                .text_color(rgb(color))
                .whitespace_nowrap()
                .overflow_hidden();
            if let Some(bg) = bg {
                row = row.bg(rgb(bg));
            }
            if i == caret_line && self.focus_handle.is_focused(window) {
                row = row.child(
                    div()
                        .w(px(1.0))
                        .h(px(ROW_H))
                        .bg(rgb(c_text())),
                );
            }
            editor = editor.child(row.child(lines[i].clone()));
        }
        let cell = self.view_h.clone();
        editor = editor.child(measure(cell));
        // Scrollbar
        {
            let cell = self.view_h.clone();
            let content = lines.len() as f32 * ROW_H;
            let bar = canvas(
                move |b, _w, _c| b,
                move |b, _b, window, _c| {
                    let vh = if cell.get() > 0.0 { cell.get() } else { 600.0 };
                    if content <= vh {
                        return;
                    }
                    let track_h = (vh - 8.0).max(1.0);
                    let thumb_h = f32::max(30.0, track_h * vh / content);
                    let maxs = (content - vh).max(0.0);
                    let ty = 4.0 + if maxs <= 0.0 { 0.0 } else { (track_h - thumb_h) * (scroll / maxs) };
                    let x = f32::from(b.origin.x) + f32::from(b.size.width) - 8.0;
                    let y = f32::from(b.origin.y) + ty;
                    window.paint_quad(PaintQuad {
                        bounds: Bounds { origin: point(px(x), px(y)), size: size(px(4.0), px(thumb_h)) },
                        corner_radii: Corners::all(px(2.0)),
                        background: rgb(c_border()).into(),
                        border_widths: Edges::all(px(0.0)),
                        border_color: transparent_black(),
                        border_style: BorderStyle::default(),
                    });
                },
            )
            .absolute()
            .right(px(0.0))
            .top(px(0.0))
            .w(px(10.0))
            .h(px(vh));
            editor = editor.child(bar);
        }

        // footer
        let encs = self.doc.encoding_names();
        let enc_label = encs.get(self.enc).cloned().unwrap_or_else(|| "UTF-8".into());
        let eol_label = if self.eol == 1 { "LF" } else { "CRLF" };
        let save_w = button_width(window, "Save & resolve", false);
        let cancel_w = button_width(window, "Cancel", false);
        let chk_w = 24.0 + text_width(window, "Stage after saving", UI, UI_FAMILY, FontWeight::NORMAL) + 6.0;
        let save_x = w - 14.0 - save_w;
        let cancel_x = save_x - 8.0 - cancel_w;
        let chk_x = cancel_x - 18.0 - chk_w;
        let eol_x = chk_x - 10.0 - 84.0;
        let enc_x = eol_x - 4.0 - 110.0;
        let status_w = (enc_x - 28.0).max(120.0);
        let fy = (58.0 - 28.0) / 2.0;
        let foot = div()
            .relative()
            .h(px(58.0))
            .w_full()
            .flex_none()
            .bg(rgb(c_surface()))
            .border_t_1()
            .border_color(rgb(c_border()))
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(fy + 2.0))
                    .w(px(status_w))
                    .h(px(22.0))
                    .text_size(UI_SMALL)
                    .text_color(rgb(self.status_color))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(self.status_text.clone()),
            )
            .child(
                div()
                    .absolute()
                    .left(px(enc_x))
                    .top(px(fy))
                    .w(px(110.0))
                    .h(px(26.0))
                    .px(px(8.0))
                    .rounded(px(4.0))
                    .bg(rgb(c_surface2()))
                    .border_1()
                    .border_color(rgb(c_border()))
                    .flex()
                    .items_center()
                    .text_size(UI)
                    .text_color(rgb(c_text()))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        let n = this.doc.encoding_names().len();
                        this.enc = (this.enc + 1) % n.max(1);
                        cx.notify();
                    }))
                    .child(enc_label),
            )
            .child(
                div()
                    .absolute()
                    .left(px(eol_x))
                    .top(px(fy))
                    .w(px(84.0))
                    .h(px(26.0))
                    .px(px(8.0))
                    .rounded(px(4.0))
                    .bg(rgb(c_surface2()))
                    .border_1()
                    .border_color(rgb(c_border()))
                    .flex()
                    .items_center()
                    .text_size(UI)
                    .text_color(rgb(c_text()))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.eol = (this.eol + 1) % 2;
                        cx.notify();
                    }))
                    .child(eol_label),
            )
            .child(
                div()
                    .absolute()
                    .left(px(chk_x))
                    .top(px(fy))
                    .w(px(chk_w))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.stage_after = !this.stage_after;
                        this.update_status();
                        cx.notify();
                    }))
                    .child(checkbox("chk-stage-after", "Stage after saving", self.stage_after, can_save)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(cancel_x))
                    .top(px(fy))
                    .w(px(cancel_w))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, window, cx| this.try_close(window, cx)))
                    .child(button("btn-resolve-cancel", "Cancel", BtnKind::Ghost, false, true, Some(32.0)).w(px(cancel_w))),
            )
            .child(
                div()
                    .absolute()
                    .left(px(save_x))
                    .top(px(fy))
                    .w(px(save_w))
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, window, cx| this.try_save(window, cx)))
                    .child(button("btn-save", "Save & resolve", BtnKind::Primary, false, can_save, Some(32.0)).w(px(save_w))),
            );

        let mut root = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c_bg()))
            .text_color(rgb(c_text()))
            .font_family(UI_FAMILY)
            .text_size(UI)
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                let ctrl = ev.keystroke.modifiers.control;
                match ev.keystroke.key.as_str() {
                    "s" if ctrl => {
                        this.try_save(window, cx);
                        return;
                    }
                    "enter" if ctrl => {
                        this.try_save(window, cx);
                        return;
                    }
                    "escape" => {
                        if this.menu.take().is_some() {
                            cx.notify();
                            return;
                        }
                        this.try_close(window, cx);
                        return;
                    }
                    _ => {}
                }
                if this.text_mode() && !this.too_big() {
                    let before = this.editor.text.clone();
                    TextEdit::edit_key_pub(&mut this.editor, &ev.keystroke, cx);
                    if this.editor.text != before {
                        this.user_edited = true;
                        this.dirty = true;
                        this.sync_from_editor();
                        this.update_status();
                    }
                    cx.notify();
                }
            }))
            .child(head)
            .child(tool)
            .child(div().flex_1().min_h_0().relative().child(editor))
            .child(foot);

        // menus
        if let Some(items) = self.menu.clone() {
            let (mx, my) = self.menu_at;
            let (vw, vh) = viewport_size(window);
            let content_h = 10.0 + items.len() as f32 * 22.0;
            let view_h = content_h.min((vh - 16.0).max(40.0));
            let max_scroll = (content_h - view_h).max(0.0);
            let scroll = self.menu_scroll.clamp(0.0, max_scroll);
            self.menu_scroll = scroll;
            let mx = mx.clamp(8.0, (vw - 300.0 - 8.0).max(8.0));
            let my = my.clamp(8.0, (vh - view_h - 8.0).max(8.0));
            let mut inner = div()
                .absolute()
                .left(px(0.0))
                .top(px(-scroll))
                .w_full()
                .py(px(5.0))
                .px(px(3.0));
            for (mi, (label, action)) in items.into_iter().enumerate() {
                let action = action.clone();
                inner = inner.child(
                    div()
                        .id(("rmenu-item", mi))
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
                        .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                            this.menu = None;
                            match action.clone() {
                                RAction::Jump(i) => {
                                    this.current = i;
                                    this.goto(i);
                                }
                                RAction::AcceptAll(c) => this.accept_all(c, cx),
                                RAction::Restore => {
                                    this.modal = Some((
                                        "Restore original text?".into(),
                                        "Throw away everything you accepted or typed and put the conflict markers back?".into(),
                                        "Restore".into(),
                                        false,
                                        ModalKind::Restore,
                                    ));
                                }
                                RAction::OpenExternal => {
                                    let _ = std::process::Command::new("explorer.exe")
                                        .arg(&this.doc.path_full)
                                        .spawn();
                                }
                                RAction::Reveal => {
                                    let _ = std::process::Command::new("explorer.exe")
                                        .arg(format!("/select,\"{}\"", this.doc.path_full.to_string_lossy()))
                                        .spawn();
                                }
                            }
                            let _ = window;
                            cx.notify();
                        }))
                        .child(label),
                );
            }
            let box_el = div()
                .absolute()
                .left(px(mx))
                .top(px(my))
                .w(px(300.0))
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
                .child(inner);
            root = root.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .size_full()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.menu = None;
                        cx.notify();
                    }))
                    .child(dropdown_enter("resolve-menu-pop", box_el)),
            );
        }

        if let Some((mtitle, mtext, mok, danger, kind)) = self.modal.clone() {
            let card = div()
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
                        .child(mtitle),
                )
                .child(div().text_size(UI).text_color(rgb(c_muted())).child(mtext))
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(10.0))
                        .child(
                            div()
                                .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                    this.modal = None;
                                    cx.notify();
                                }))
                                .child(button("btn-resolve-modal-cancel", "Cancel", BtnKind::Ghost, false, true, Some(34.0)).w(px(90.0))),
                        )
                        .child(
                            div()
                                .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                                    this.modal = None;
                                    match kind {
                                        ModalKind::KeepDeleted => this.keep_deleted(window, cx),
                                        ModalKind::Restore => {
                                            this.doc.restore_original();
                                            this.user_edited = false;
                                            this.dirty = false;
                                            this.current = 0;
                                            this.rebuild_editor();
                                            this.update_status();
                                            cx.notify();
                                        }
                                        ModalKind::Discard => this.close_without_saving(window, cx),
                                    }
                                }))
                                .child(
                                    button("btn-resolve-modal-ok", 
                                        mok,
                                        if danger { BtnKind::Danger } else { BtnKind::Primary },
                                        false,
                                        true,
                                        Some(34.0),
                                    )
                                    .w(px(120.0)),
                                ),
                        ),
                );
            root = root.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(hsla_of(0x000000, 0.35))
                    .child(card),
            );
        }

        root
    }
}
