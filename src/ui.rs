//! Hand-drawn widgets that reproduce `src/Controls.cs` on top of GPUI primitives.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::theme::*;

// ---------------------------------------------------------------- tooltips

/// Minimum rest time before a tooltip appears. Long enough that clicking around
/// does not flash tooltips, short enough to feel responsive.
const TOOLTIP_DELAY: Duration = Duration::from_millis(700);

struct TooltipView {
    text: SharedString,
}

impl Render for TooltipView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(4.0))
            .bg(rgb(c_surface3()))
            .border_1()
            .border_color(rgb(c_border()))
            .text_size(UI_SMALL)
            .text_color(rgb(c_text()))
            .whitespace_nowrap()
            .child(self.text.clone())
    }
}

fn tooltip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text: SharedString = text.into();
    move |_window, cx| {
        let text = text.clone();
        cx.new(|_| TooltipView { text }).into()
    }
}

/// Human-readable tooltip for a button or checkbox, keyed by its stable element id.
fn control_tip(id: &ElementId, label: &SharedString) -> SharedString {
    let name = match id {
        ElementId::Name(name) => name.as_ref(),
        ElementId::NamedInteger(name, _) => name.as_ref(),
        _ => return label.clone(),
    };
    let text = match name {
        "btn-open-repo" => "Open or clone a repository",
        "btn-help" => "Open the guide (F1)",
        "btn-settings" => "Theme and custom palette (Ctrl+,)",
        "btn-push" => "Push to the remote",
        "btn-pull" => "Pull from the remote",
        "btn-fetch" => "Fetch from the remote",
        "btn-branch" => "Switch or create a branch",
        "branch-close" => "Close the branch inspector",
        "branch-refresh" => "Reload the branch list",
        "branch-sort-updated" => "Sort branches by last update",
        "branch-sort-author" => "Sort branches by author (GitHub login)",
        "branch-sort-name" => "Sort branches by name",
        "branch-author" => "Show branches by a single author",
        "btn-stage-all" => "Stage all changes",
        "btn-refresh" => "Refresh (F5)",
        "btn-commit" => "Commit staged changes (Ctrl+Enter)",
        "btn-resolve" => "Open the conflict resolver",
        "btn-discard" => "Restore the selected file, or delete it if untracked",
        "btn-unstage" => "Unstage the selected file",
        "btn-stage" => "Stage the selected file",
        "btn-stop" => "Stop the running command (Ctrl+C)",
        "btn-clear" => "Clear the console",
        "btn-open-repository" => "Choose a repository folder",
        "btn-modal-cancel" | "btn-resolve-cancel" | "btn-resolve-modal-cancel" => "Cancel",
        "help-lang-en" => "Show the guide in English",
        "help-lang-ru" => "Показать руководство на русском",
        "help-prev" => "Previous chapter",
        "help-next" => "Next chapter",
        "help-close" => "Close the guide",
        "btn-current" => "Accept the current side",
        "btn-incoming" => "Accept the incoming side",
        "btn-keep-both" => "Keep both sides",
        "btn-keep-deleted" => "Keep the file deleted",
        "btn-prev" => "Previous conflict",
        "btn-next" => "Next conflict",
        "btn-more" => "More conflict actions",
        "btn-conflicts" => "Jump to a conflict",
        "btn-save" => "Save and mark resolved (Ctrl+S)",
        "btn-quick" => return format!("Run the git {label} command").into(),
        "chk-amend" => {
            "Add these changes to the previous commit instead of making a new one"
        }
        "chk-stage-after" => "Stage the file automatically after saving",
        _ => return label.clone(),
    };
    text.into()
}

// ---------------------------------------------------------------- buttons

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BtnKind {
    Primary,
    Ghost,
    Subtle,
    Danger,
}

fn kind_colors(kind: BtnKind, hover: bool, down: bool) -> (Option<u32>, Option<u32>, u32) {
    match kind {
        BtnKind::Primary => {
            let fill = if down {
                c_accent_deep()
            } else if hover {
                c_primary_hover()
            } else {
                c_accent()
            };
            (Some(fill), None, c_primary_text())
        }
        BtnKind::Ghost => (
            Some(if hover || down { c_surface3() } else { c_surface2() }),
            Some(if hover { mix(c_border(), c_accent(), 0.35) } else { c_border() }),
            c_text(),
        ),
        BtnKind::Subtle => (
            if hover { Some(c_surface2()) } else { None },
            None,
            if hover { c_text() } else { c_muted() },
        ),
        BtnKind::Danger => (
            if hover { Some(c_danger_hover_fill()) } else { None },
            if hover { Some(c_danger_hover_border()) } else { None },
            c_red(),
        ),
    }
}

/// A `FlatButton` with the original geometry. Width comes from padding + text.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: BtnKind,
    small: bool,
    enabled: bool,
    height: Option<f32>,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let id: ElementId = id.into();
    let tip = control_tip(&id, &label);
    let (fill, border, txt) = kind_colors(kind, false, false);
    let (hover_fill, hover_border, hover_txt) = kind_colors(kind, true, false);
    let (down_fill, down_border, down_txt) = kind_colors(kind, true, true);
    let pad_x = if small { 11.0 } else { 15.0 };
    let h = height.unwrap_or(if small { 26.0 } else { 32.0 });
    let size = if small { UI_SEMI_SMALL } else { UI_SEMI };

    let text_color = if enabled { txt } else { c_faint() };
    div()
        .h(px(h))
        .px(px(pad_x))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(6.0))
        .font_family(UI_SEMI_FAMILY)
        .text_size(size)
        .text_color(rgb(text_color))
        .whitespace_nowrap()
        .when_some(fill, |d, c| {
            if enabled {
                d.bg(rgb(c))
            } else {
                d.bg(hsla_of(c, 70.0 / 255.0))
            }
        })
        .when_some(border, |d, c| {
            d.border_1().border_color(if enabled { rgb(c).into() } else { hsla_of(c, 70.0 / 255.0) })
        })
        .when(enabled, |d| {
            d.cursor_pointer()
                .hover(move |s| {
                    let mut s = s;
                    if let Some(f) = hover_fill {
                        s = s.bg(rgb(f));
                    }
                    if let Some(b) = hover_border {
                        s = s.border_color(rgb(b));
                    }
                    s.text_color(rgb(hover_txt))
                })
        })
        .child(label)
        .id(id)
        .when(!enabled, |d| {
            // A disabled control must not let the click reach the wrapper's
            // handler: `enabled` used to only change the colours.
            d.cursor_default()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        })
        .tooltip(move |window, cx| tooltip(tip.clone())(window, cx))
        .tooltip_show_delay(TOOLTIP_DELAY)
}

pub fn hsla_of(color: u32, alpha: f32) -> Hsla {
    let mut c: Hsla = rgb(color).into();
    c.a = alpha;
    c
}

/// Width of a flat button, mirroring `GetPreferredSize` (TextRenderer.MeasureText).
pub fn button_width(window: &mut Window, label: &str, small: bool) -> f32 {
    let size = if small { UI_SEMI_SMALL } else { UI_SEMI };
    let pad = if small { 11.0 } else { 15.0 };
    text_width(window, label, size, UI_SEMI_FAMILY, FontWeight::SEMIBOLD) + pad * 2.0
}

pub fn text_width(
    window: &mut Window,
    text: &str,
    size: Pixels,
    family: &str,
    weight: FontWeight,
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let run = TextRun {
        len: text.len(),
        font: gpui_kit::Font {
            family: family.into(),
            weight,
            ..Default::default()
        },
        color: black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let layout = window.text_system().layout_line(text.to_string(), size, &[run], None);
    f32::from(layout.width)
}

// ---------------------------------------------------------------- checkbox

/// Check mark icon for [`checkbox`], tinted with the control's text colour.
const CHECK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M3.2 8.4l3.1 3.1 6.5-7" fill="none" stroke="#000" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;

pub fn checkbox(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    checked: bool,
    enabled: bool,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let id: ElementId = id.into();
    let tip = control_tip(&id, &label);
    let (fill, stroke) = if checked {
        (c_accent(), c_accent())
    } else {
        (c_surface2(), c_border())
    };
    let box_el = div()
        .relative()
        .w(px(15.0))
        .h(px(15.0))
        .flex_none()
        .rounded(px(3.0))
        .bg(rgb(fill))
        .border_1()
        .border_color(rgb(stroke))
        .flex()
        .items_center()
        .justify_center()
        .when(checked, |d| {
            d.child(
                svg()
                    .data(CHECK_SVG)
                    .size(px(10.0))
                    .text_color(rgb(0x0a1220)),
            )
        });
    div()
        .h(px(22.0))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(7.0))
        .text_size(UI)
        .text_color(rgb(if enabled { c_muted() } else { c_faint() }))
        .when(enabled, |d| {
            d.cursor_pointer()
                .hover(|s| s.text_color(rgb(c_text())))
        })
        .child(box_el)
        .child(label)
        .id(id)
        .when(!enabled, |d| {
            d.cursor_default()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        })
        .tooltip(move |window, cx| tooltip(tip.clone())(window, cx))
        .tooltip_show_delay(TOOLTIP_DELAY)
}

// ---------------------------------------------------------------- scrollbar

/// Paints the shared thin scrollbar used by lists and text views.
pub fn paint_scrollbar(
    window: &mut Window,
    area: Bounds<Pixels>,
    content_h: f32,
    view_h: f32,
    scroll: f32,
    hot: bool,
) {
    if content_h <= view_h + 0.5 || view_h <= 0.0 {
        return;
    }
    let track_top = 4.0;
    let track_h = (view_h - 8.0).max(1.0);
    let thumb_h = f32::max(30.0, track_h * view_h / content_h.max(1.0));
    let max_scroll = (content_h - view_h).max(0.0);
    let thumb_y = track_top
        + if max_scroll <= 0.0 {
            0.0
        } else {
            (track_h - thumb_h) * (scroll / max_scroll)
        };
    let x = f32::from(area.origin.x) + f32::from(area.size.width) - 8.0;
    let y = f32::from(area.origin.y) + thumb_y;
    let color = if hot { mix(c_border(), c_text(), 0.35) } else { c_border() };
    window.paint_quad(PaintQuad {
        bounds: Bounds {
            origin: point(px(x), px(y)),
            size: size(px(4.0), px(thumb_h)),
        },
        corner_radii: Corners::all(px(2.0)),
        background: rgb(color).into(),
        border_widths: Edges::all(px(0.0)),
        border_color: transparent_black(),
        border_style: BorderStyle::default(),
    });
}

// ---------------------------------------------------------------- text edit

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Commit,
    Console,
    Prompt,
    Branch,
    HelpSearch,
}

#[derive(Clone, Debug, Default)]
pub struct TextEdit {
    pub text: String,
    /// Caret position in bytes.
    pub cursor: usize,
    /// Selection anchor in bytes; equal to cursor means no selection.
    pub anchor: usize,
    pub scroll_line: usize,
}

impl TextEdit {
    pub fn with(text: impl Into<String>) -> Self {
        let text: String = text.into();
        let cursor = text.len();
        Self { text, cursor, anchor: cursor, scroll_line: 0 }
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.cursor = self.text.len();
        self.anchor = self.cursor;
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.anchor = 0;
        self.scroll_line = 0;
    }

    pub fn selection(&self) -> Option<(usize, usize)> {
        if self.cursor == self.anchor {
            None
        } else if self.cursor < self.anchor {
            Some((self.cursor, self.anchor))
        } else {
            Some((self.anchor, self.cursor))
        }
    }

    pub fn selected_text(&self) -> String {
        match self.selection() {
            Some((a, b)) => self.text[a..b].to_string(),
            None => String::new(),
        }
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.cursor = self.text.len();
    }

    fn delete_selection(&mut self) -> bool {
        if let Some((a, b)) = self.selection() {
            self.text.replace_range(a..b, "");
            self.cursor = a;
            self.anchor = a;
            true
        } else {
            false
        }
    }

    pub fn insert(&mut self, s: &str) {
        self.delete_selection();
        self.text.insert_str(self.cursor, s);
        self.cursor += s.len();
        self.anchor = self.cursor;
    }

    pub fn backspace(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.cursor == 0 {
            return;
        }
        let prev = self.prev_boundary(self.cursor);
        self.text.replace_range(prev..self.cursor, "");
        self.cursor = prev;
        self.anchor = prev;
    }

    pub fn delete(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.cursor >= self.text.len() {
            return;
        }
        let next = self.next_boundary(self.cursor);
        self.text.replace_range(self.cursor..next, "");
        self.anchor = self.cursor;
    }

    fn prev_boundary(&self, at: usize) -> usize {
        let mut i = at.saturating_sub(1);
        while i > 0 && !self.text.is_char_boundary(i) {
            i -= 1;
        }
        i
    }

    fn next_boundary(&self, at: usize) -> usize {
        let mut i = at + 1;
        while i < self.text.len() && !self.text.is_char_boundary(i) {
            i += 1;
        }
        i.min(self.text.len())
    }

    pub fn move_left(&mut self, select: bool) {
        let p = self.prev_boundary(self.cursor);
        self.cursor = p;
        if !select {
            self.anchor = p;
        }
    }

    pub fn move_right(&mut self, select: bool) {
        let p = self.next_boundary(self.cursor);
        self.cursor = p;
        if !select {
            self.anchor = p;
        }
    }

    pub fn move_home(&mut self, select: bool) {
        let start = self.text[..self.cursor].rfind('\n').map(|i| i + 1).unwrap_or(0);
        self.cursor = start;
        if !select {
            self.anchor = start;
        }
    }

    pub fn move_end(&mut self, select: bool) {
        let end = self.text[self.cursor..]
            .find('\n')
            .map(|i| self.cursor + i)
            .unwrap_or(self.text.len());
        self.cursor = end;
        if !select {
            self.anchor = end;
        }
    }

    /// Vertical movement for the multiline commit box.
    pub fn move_vertical(&mut self, dir: i32, select: bool) {
        let text = &self.text;
        let line_start = text[..self.cursor].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let col = text[line_start..self.cursor].chars().count();
        if dir < 0 {
            if line_start == 0 {
                self.move_home(select);
                return;
            }
            let prev_start = text[..line_start - 1].rfind('\n').map(|i| i + 1).unwrap_or(0);
            let prev_end = line_start - 1;
            let target = char_index(text, prev_start, prev_end, col);
            self.cursor = target;
        } else {
            let line_end = text[self.cursor..]
                .find('\n')
                .map(|i| self.cursor + i)
                .unwrap_or(text.len());
            if line_end >= text.len() {
                self.move_end(select);
                return;
            }
            let next_start = line_end + 1;
            let next_end = text[next_start..]
                .find('\n')
                .map(|i| next_start + i)
                .unwrap_or(text.len());
            let target = char_index(text, next_start, next_end, col);
            self.cursor = target;
        }
        if !select {
            self.anchor = self.cursor;
        }
    }

    /// Splits the text into `(text, selected)` runs plus the run index where the caret sits.
    pub fn runs(&self) -> (Vec<(String, bool)>, Option<usize>) {
        let mut runs: Vec<(String, bool)> = Vec::new();
        let mut caret_at = None;
        let sel = self.selection();
        let mut pos = 0;
        let mut buf = String::new();
        let mut buf_sel = false;
        let mut push = |runs: &mut Vec<(String, bool)>, buf: &mut String, sel_flag: bool| {
            if !buf.is_empty() {
                runs.push((std::mem::take(buf), sel_flag));
            }
        };
        for ch in self.text.chars() {
            let start = pos;
            let end = pos + ch.len_utf8();
            if start == self.cursor {
                push(&mut runs, &mut buf, buf_sel);
                caret_at = Some(runs.len());
            }
            let in_sel = matches!(sel, Some((a, b)) if start >= a && end <= b);
            if in_sel != buf_sel {
                push(&mut runs, &mut buf, buf_sel);
                buf_sel = in_sel;
            }
            buf.push(ch);
            pos = end;
        }
        if self.cursor == self.text.len() {
            push(&mut runs, &mut buf, buf_sel);
            caret_at = Some(runs.len());
        } else {
            push(&mut runs, &mut buf, buf_sel);
        }
        (runs, caret_at)
    }
}

pub(crate) fn char_index(text: &str, start: usize, end: usize, n: usize) -> usize {
    let slice = &text[start..end];
    slice
        .char_indices()
        .nth(n)
        .map(|(off, _)| start + off)
        .unwrap_or(end)
}

/// Draws an editable line of text with the caret and selection.
pub fn edit_line(
    edit: &TextEdit,
    placeholder: &str,
    focused: bool,
    family: &str,
    size: Pixels,
    color: u32,
) -> Div {
    let (runs, caret_at) = edit.runs();
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .h_full()
        .w_full()
        .overflow_hidden()
        .font_family(family)
        .text_size(size)
        .whitespace_nowrap();
    if edit.text.is_empty() && !focused && !placeholder.is_empty() {
        row = row.child(
            div()
                .text_color(rgb(c_faint()))
                .child(placeholder.to_string()),
        );
        return row;
    }
    for (i, (text, selected)) in runs.into_iter().enumerate() {
        if caret_at == Some(i) && focused {
            row = row.child(
                div()
                    .flex_none()
                    .w(px(1.0))
                    .h(px(f32::from(size) + 3.0))
                    .bg(rgb(c_text())),
            );
        }
        row = row.child(
            div()
                .flex_none()
                .when(selected, |d| d.bg(rgb(c_selection())))
                .text_color(rgb(color))
                .child(text),
        );
    }
    if caret_at == Some(usize::MAX) && focused {
        row = row.child(div());
    }
    row
}

/// Caret insertion at the end of the run list (used for an empty buffer).
pub fn caret_at_end(size: Pixels) -> Div {
    div()
        .flex_none()
        .w(px(1.0))
        .h(px(f32::from(size) + 3.0))
        .bg(rgb(c_text()))
}

// ---------------------------------------------------------------- misc

pub fn hairline_h(color: u32) -> Div {
    div().h(px(1.0)).w_full().bg(rgb(color))
}

pub fn hairline_v(color: u32) -> Div {
    div().w(px(1.0)).h_full().bg(rgb(color))
}

pub fn label(text: impl Into<SharedString>, size: Pixels, color: u32) -> Div {
    div().text_size(size).text_color(rgb(color)).child(text.into())
}

pub fn mono(text: impl Into<SharedString>, size: Pixels, color: u32) -> Div {
    div()
        .font_family(MONO_FAMILY)
        .text_size(size)
        .text_color(rgb(color))
        .child(text.into())
}

/// Three dots whose brightness breathes together as a compact loader.
///
/// One animation drives the whole group so a busy refresh does not schedule a
/// separate render wake for every dot. GPUI automatically falls back to a
/// static frame when the OS asks for reduced motion.
pub fn loading_dots(size: f32, color: u32) -> impl IntoElement {
    let mut row = div()
        .flex()
        .flex_row()
        .items_center()
        .flex_none()
        .gap(px(size * 0.65));
    for _ in 0..3 {
        row = row.child(
            div()
                .w(px(size))
                .h(px(size))
                .rounded(px(size / 2.0))
                .bg(rgb(color)),
        );
    }
    row.with_animation(
        "loading-dots",
        Animation::new(Duration::from_millis(1_000)).repeat(),
        |el, t| {
            let wave = (t * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            el.opacity(0.3 + 0.7 * wave)
        },
    )
}

/// Fade and lift a popup into place when it is first mounted.
pub fn dropdown_enter<E>(id: impl Into<ElementId>, element: E) -> impl IntoElement
where
    E: IntoElement + Styled + 'static,
{
    element.with_animation(
        id,
        Animation::new(Duration::from_millis(140)).with_easing(ease_out_quint()),
        |el, t| el.opacity(t).mt(px(-4.0 * (1.0 - t))),
    )
}

/// A thin indeterminate sweep along the bottom edge of the top bar.
pub fn top_progress(width: f32, color: u32) -> Div {
    let segment = (width * 0.18).clamp(90.0, 220.0);
    let travel = width + segment;
    div()
        .absolute()
        .left(px(0.0))
        .bottom(px(0.0))
        .w(px(width))
        .h(px(2.0))
        .bg(hsla_of(color, 0.14))
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top(px(0.0))
                .h(px(2.0))
                .w(px(segment))
                .rounded(px(1.0))
                .bg(rgb(color))
                .with_animation(
                    "top-progress",
                    Animation::new(Duration::from_millis(1_250))
                        .repeat()
                        .with_easing(ease_in_out),
                    move |el, t| el.left(px(-segment + travel * t)),
                ),
        )
}

/// A rounded indeterminate progress bar used by update overlays.
pub fn indeterminate_bar(width: f32, height: f32, color: u32) -> Div {
    let segment = (width * 0.28).clamp(70.0, 180.0);
    let travel = width + segment;
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .rounded(px(height / 2.0))
        .bg(hsla_of(color, 0.14))
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top(px(0.0))
                .h(px(height))
                .w(px(segment))
                .rounded(px(height / 2.0))
                .bg(rgb(color))
                .with_animation(
                    "update-progress",
                    Animation::new(Duration::from_millis(1_100))
                        .repeat()
                        .with_easing(ease_in_out),
                    move |el, t| el.left(px(-segment + travel * t)),
                ),
        )
}

/// Records its painted height into `cell` so scroll clamps can use the real viewport.
pub fn measure(cell: std::rc::Rc<std::cell::Cell<f32>>) -> impl IntoElement {
    use std::cell::Cell;
    use std::rc::Rc;
    let cell: Rc<Cell<f32>> = cell;
    canvas(
        move |bounds, window, _cx| {
            let h = f32::from(bounds.size.height);
            if (cell.get() - h).abs() > 0.5 {
                cell.set(h);
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .left(px(0.0))
    .top(px(0.0))
    .size_full()
}

/// Records its painted width into `cell` so horizontal scroll clamps can use
/// the real viewport.
pub fn measure_width(cell: std::rc::Rc<std::cell::Cell<f32>>) -> impl IntoElement {
    use std::cell::Cell;
    use std::rc::Rc;
    let cell: Rc<Cell<f32>> = cell;
    canvas(
        move |bounds, window, _cx| {
            let w = f32::from(bounds.size.width);
            if (cell.get() - w).abs() > 0.5 {
                cell.set(w);
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .left(px(0.0))
    .top(px(0.0))
    .size_full()
}

impl TextEdit {
    /// Keyboard editing shared by every text field in the app.
    pub fn edit_key_pub(edit: &mut TextEdit, ks: &Keystroke, cx: &mut App) {
        let ctrl = ks.modifiers.control;
        let shift = ks.modifiers.shift;
        match ks.key.as_str() {
            "backspace" => edit.backspace(),
            "delete" => edit.delete(),
            "left" => edit.move_left(shift),
            "right" => edit.move_right(shift),
            "home" => edit.move_home(shift),
            "end" => edit.move_end(shift),
            "up" => edit.move_vertical(-1, shift),
            "down" => edit.move_vertical(1, shift),
            "tab" => edit.insert("    "),
            "a" if ctrl => edit.select_all(),
            "c" if ctrl => {
                let s = edit.selected_text();
                if !s.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(s));
                }
            }
            "x" if ctrl => {
                let s = edit.selected_text();
                if !s.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(s));
                    edit.insert("");
                }
            }
            "v" if ctrl => {
                if let Some(item) = cx.read_from_clipboard() {
                    if let Some(text) = item.text() {
                        edit.insert(&text.replace("\r\n", "\n"));
                    }
                }
            }
            _ => {
                if !ctrl && !ks.modifiers.alt {
                    if let Some(ch) = ks.key_char.as_ref() {
                        if !ch.chars().any(|c| c.is_control()) {
                            edit.insert(ch);
                        }
                    }
                }
            }
        }
    }
}

/// The application icon, loaded from the original `assets/EchoGit.ico`.
///
/// The source artwork is a low-resolution 256 px image; letting the renderer
/// minify it straight to ~30 px aliases badly and looks blocky. Pick a copy
/// that was pre-downscaled at (or near) its physical display size instead,
/// which keeps the small logo crisp on any DPI.
pub fn app_logo(size: f32, radius: f32, scale: f32) -> impl IntoElement {
    let target = size * scale.max(1.0);
    let bytes: &[u8] = if target <= 33.0 {
        include_bytes!("../assets/echo-28.png")
    } else if target <= 47.0 {
        include_bytes!("../assets/echo-38.png")
    } else if target <= 66.0 {
        include_bytes!("../assets/echo-56.png")
    } else if target <= 94.0 {
        include_bytes!("../assets/echo-76.png")
    } else {
        include_bytes!("../assets/echo-112.png")
    };
    let image = gpui_kit::Image::from_bytes(gpui_kit::ImageFormat::Png, bytes.to_vec());
    let rounded_layer = div()
        .w(px(size))
        .h(px(size))
        .rounded(px(radius))
        .overflow_hidden()
        .border_1()
        .border_color(rgb(c_border_soft()))
        .child(gpui_kit::img(std::sync::Arc::new(image)).w_full().h_full());
    rounded_layer
}
