//! Branch inspector window: all local and remote branches with search, an
//! author filter, sorting and a highlight for branches whose tip was authored
//! by the current user.

use std::cell::Cell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;
use gpui_kit::{InteractiveElement, ParentElement, Styled};

use crate::app::EchoApp;
use crate::git::{BranchInfo, GitClient};
use crate::theme::*;
use crate::ui::*;

const ROW_H: f32 = 44.0;
const BAR_W: f32 = 10.0;
const AUTHOR_ROW_H: f32 = 26.0;
const AUTHOR_HEADER_H: f32 = 22.0;
const AUTHOR_MENU_W: f32 = 260.0;
const AUTHOR_MENU_INNER_W: f32 = 254.0;
const AUTHOR_MENU_MAX_H: f32 = 300.0;
const AUTHOR_MENU_PAD_Y: f32 = 10.0;
const ACTION_ROW_H: f32 = 28.0;
const ACTION_HEADER_H: f32 = 22.0;
const ACTION_MENU_W: f32 = 250.0;
const ACTION_MENU_INNER_W: f32 = 244.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BranchAction {
    Switch,
    Merge,
    Rename,
    Delete,
    CopyName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BranchSort {
    Updated,
    Author,
    Name,
}

impl BranchSort {
    pub fn label(self) -> &'static str {
        match self {
            BranchSort::Updated => "Last update",
            BranchSort::Author => "Author",
            BranchSort::Name => "Name",
        }
    }

    fn desc_by_default(self) -> bool {
        self == BranchSort::Updated
    }
}

/// True when the branch tip was authored by the configured git user.
pub fn is_user_branch(branch: &BranchInfo, my_name: &str, my_email: &str) -> bool {
    let email = my_email.trim().to_lowercase();
    let branch_email = branch.email.trim().to_lowercase();
    if !email.is_empty() && !branch_email.is_empty() {
        return email == branch_email;
    }
    !my_name.trim().is_empty() && branch.author.trim().eq_ignore_ascii_case(my_name.trim())
}

/// The GitHub login encoded in a noreply address, when there is one.
///
/// GitHub writes `ID+login@users.noreply.github.com` on web commits and
/// `login@users.noreply.github.com` on older ones.
pub fn github_login(email: &str) -> Option<String> {
    let email = email.trim();
    let at = email.rfind('@')?;
    let (local, domain) = email.split_at(at);
    if !domain.eq_ignore_ascii_case("@users.noreply.github.com") {
        return None;
    }
    let login = local.rsplit('+').next().unwrap_or(local).trim();
    if login.is_empty() {
        None
    } else {
        Some(login.to_string())
    }
}

/// Stable identity used to group and filter authors. GitHub logins are the
/// preferred key so display-name changes do not split one person in two.
pub fn identity_key(name: &str, email: &str) -> String {
    if let Some(login) = github_login(email) {
        return login.to_lowercase();
    }
    let email = email.trim().to_lowercase();
    if !email.is_empty() {
        return email;
    }
    name.trim().to_lowercase()
}

pub fn author_key(branch: &BranchInfo) -> String {
    identity_key(&branch.author, &branch.email)
}

/// Human-readable author name: the GitHub login when known, otherwise the
/// commit display name.
pub fn author_label(branch: &BranchInfo) -> String {
    if let Some(login) = github_login(&branch.email) {
        return login;
    }
    let name = branch.author.trim();
    if !name.is_empty() {
        return name.to_string();
    }
    branch.email.trim().to_string()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorEntry {
    pub key: String,
    pub label: String,
    pub count: usize,
}

/// Unique branch authors, grouped by stable identity and sorted by GitHub
/// login (or display name when no login is available).
pub fn authors_of(branches: &[BranchInfo]) -> Vec<AuthorEntry> {
    let mut map: HashMap<String, AuthorEntry> = HashMap::new();
    for branch in branches {
        let key = author_key(branch);
        if key.is_empty() {
            continue;
        }
        map.entry(key.clone())
            .and_modify(|entry| entry.count += 1)
            .or_insert_with(|| AuthorEntry {
                key,
                label: author_label(branch),
                count: 1,
            });
    }
    let mut list: Vec<AuthorEntry> = map.into_values().collect();
    list.sort_by(|a, b| {
        a.label
            .to_lowercase()
            .cmp(&b.label.to_lowercase())
            .then_with(|| a.key.cmp(&b.key))
    });
    list
}

/// Apply the search box, author filter and chosen ordering.
/// Returns indices into `branches`.
pub fn filtered_indices(
    branches: &[BranchInfo],
    query: &str,
    author: Option<&str>,
    sort: BranchSort,
    desc: bool,
) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let author = author.map(|a| a.trim().to_lowercase());
    let mut rows: Vec<usize> = branches
        .iter()
        .enumerate()
        .filter(|(_, branch)| {
            if let Some(author) = &author {
                if &author_key(branch) != author {
                    return false;
                }
            }
            query.is_empty()
                || branch.name.to_lowercase().contains(&query)
                || branch.author.to_lowercase().contains(&query)
                || branch.subject.to_lowercase().contains(&query)
        })
        .map(|(i, _)| i)
        .collect();

    match sort {
        BranchSort::Updated => rows.sort_by(|a, b| {
            branches[*a]
                .timestamp
                .cmp(&branches[*b].timestamp)
                .then_with(|| branches[*a].name.cmp(&branches[*b].name))
        }),
        BranchSort::Author => rows.sort_by_cached_key(|a| {
            // Decorate once per row instead of lowercasing both labels on
            // every comparison.
            (
                author_label(&branches[*a]).to_lowercase(),
                branches[*a].name.clone(),
            )
        }),
        BranchSort::Name => rows.sort_by(|a, b| branches[*a].name.cmp(&branches[*b].name)),
    }
    if desc {
        rows.reverse();
    }
    rows
}

fn chip(text: &str, color: u32) -> Div {
    div()
        .flex_none()
        .px(px(5.0))
        .py(px(1.0))
        .rounded(px(3.0))
        .bg(hsla_of(color, 34.0 / 255.0))
        .font_family(UI_SEMI_FAMILY)
        .text_size(px(9.0))
        .text_color(rgb(color))
        .child(text.to_string())
}

fn short_author(name: &str) -> String {
    if name.chars().count() > 18 {
        format!("{}\u{2026}", name.chars().take(17).collect::<String>())
    } else {
        name.to_string()
    }
}

/// Shared geometry for the draggable vertical scrollbar.
#[derive(Clone, Copy, Debug)]
struct BarGeometry {
    thumb: f32,
    span: f32,
    max_scroll: f32,
    thumb_offset: f32,
}

impl BarGeometry {
    fn new(view: f32, content: f32, scroll: f32) -> Self {
        let view = view.max(1.0);
        let content = content.max(1.0);
        let track = (view - 8.0).max(1.0);
        let thumb = f32::max(30.0, track * view / content);
        let max_scroll = (content - view).max(0.0);
        let progress = if max_scroll <= 0.0 {
            0.0
        } else {
            (scroll / max_scroll).clamp(0.0, 1.0)
        };
        Self {
            thumb,
            span: (track - thumb).max(1.0),
            max_scroll,
            thumb_offset: (track - thumb) * progress,
        }
    }

    fn has_scroll(&self) -> bool {
        self.max_scroll > 0.5
    }

    fn scroll_at(&self, offset: f32) -> f32 {
        self.max_scroll * offset / self.span
    }
}

pub struct BranchInspector {
    git: GitClient,
    main: Option<WeakEntity<EchoApp>>,
    branches: Vec<BranchInfo>,
    rows: Vec<usize>,
    authors: Vec<AuthorEntry>,
    /// Cached count of branches authored by the configured identity.
    mine: usize,
    /// A background refresh is in flight; keep the old list visible meanwhile.
    loading: bool,
    my_name: String,
    my_email: String,
    my_key: String,
    query: TextEdit,
    filter_author: Option<String>,
    author_menu: bool,
    author_scroll: f32,
    actions_menu: bool,
    actions_at: Option<(f32, f32)>,
    sort: BranchSort,
    desc: bool,
    selected: usize,
    scroll: f32,
    content_h: f32,
    view_h: Rc<Cell<f32>>,
    bar_drag: Option<f32>,
    focus_handle: FocusHandle,
}

impl BranchInspector {
    pub fn new(
        git: GitClient,
        repo: String,
        current: String,
        main: Option<WeakEntity<EchoApp>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let repo_name = Path::new(&repo)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| repo.clone());
        window.set_window_title(&format!("Branch inspector - {repo_name}"));

        let branches = git.get_branch_details(&current);
        let (my_name, my_email) = git.user_identity();
        let my_key = identity_key(&my_name, &my_email);
        let mut view = Self {
            git,
            main,
            branches,
            rows: Vec::new(),
            authors: Vec::new(),
            mine: 0,
            loading: false,
            my_name,
            my_email,
            my_key,
            query: TextEdit::default(),
            filter_author: None,
            author_menu: false,
            author_scroll: 0.0,
            actions_menu: false,
            actions_at: None,
            sort: BranchSort::Updated,
            desc: true,
            selected: 0,
            scroll: 0.0,
            content_h: 0.0,
            view_h: Rc::new(Cell::new(0.0)),
            bar_drag: None,
            focus_handle: cx.focus_handle(),
        };
        view.branches.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        view.recompute_authors();
        view.recompute_rows();
        window.focus(&view.focus_handle, cx);
        view
    }

    // ---------------------------------------------------------------- data

    fn recompute_authors(&mut self) {
        self.authors = authors_of(&self.branches);
        self.mine = self
            .branches
            .iter()
            .filter(|b| is_user_branch(b, &self.my_name, &self.my_email))
            .count();
    }

    fn recompute_rows(&mut self) {
        self.rows = filtered_indices(
            &self.branches,
            &self.query.text,
            self.filter_author.as_deref(),
            self.sort,
            self.desc,
        );
        if self.selected >= self.rows.len() {
            self.selected = self.rows.len().saturating_sub(1);
        }
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        cx.notify();
        let git = self.git.clone();
        cx.spawn(async move |this, cx| {
            let branches = cx
                .background_executor()
                .spawn(async move {
                    let current = git.current_branch();
                    git.get_branch_details(&current)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.branches = branches;
                this.selected = 0;
                this.scroll = 0.0;
                this.loading = false;
                this.recompute_authors();
                this.recompute_rows();
                cx.notify();
            });
        })
        .detach();
    }

    fn mine_count(&self) -> usize {
        self.mine
    }

    fn active_author_label(&self) -> Option<String> {
        let key = self.filter_author.as_ref()?;
        Some(
            self.authors
                .iter()
                .find(|entry| &entry.key == key)
                .map(|entry| entry.label.clone())
                .unwrap_or_else(|| key.clone()),
        )
    }

    fn view_height(&self) -> f32 {
        let h = self.view_h.get();
        if h <= 0.0 {
            500.0
        } else {
            h
        }
    }

    fn max_scroll(&self) -> f32 {
        (self.content_h - self.view_h.get().max(1.0)).max(0.0)
    }

    fn reveal_selected(&mut self, count: usize) {
        if count == 0 {
            self.scroll = 0.0;
            return;
        }
        let view_h = self.view_h.get();
        if view_h <= 0.0 {
            return;
        }
        let top = self.selected as f32 * ROW_H;
        let bottom = top + ROW_H;
        if top < self.scroll {
            self.scroll = top;
        } else if bottom > self.scroll + view_h {
            self.scroll = bottom - view_h;
        }
        let maxs = ((count as f32 * ROW_H) - view_h).max(0.0);
        self.scroll = self.scroll.clamp(0.0, maxs);
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.rows.len();
        if len == 0 {
            return;
        }
        self.selected = (self.selected as isize + delta).rem_euclid(len as isize) as usize;
        self.reveal_selected(len);
        cx.notify();
    }

    fn checkout_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(&index) = self.rows.get(self.selected) else {
            return;
        };
        let branch = &self.branches[index];
        let (target, is_current, is_remote) = (
            branch.name.clone(),
            branch.is_current,
            branch.is_remote,
        );
        if is_current {
            window.remove_window();
            return;
        }
        // Checking out `origin/foo` would detach HEAD, so switch to `foo` and
        // let git create the tracking branch when it does not exist locally.
        let target = if is_remote {
            target.split_once('/').map(|(_, rest)| rest.to_string()).unwrap_or(target)
        } else {
            target
        };
        if let Some(main) = &self.main {
            let _ = main.update(cx, |app, cx| app.checkout(&target, cx));
        }
        window.remove_window();
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        if self.author_menu || self.actions_menu {
            if key == "escape" {
                self.author_menu = false;
                self.actions_menu = false;
                self.actions_at = None;
                cx.notify();
            }
            return;
        }
        match key {
            "escape" => window.remove_window(),
            "up" => self.move_selection(-1, cx),
            "down" => self.move_selection(1, cx),
            "enter" => self.checkout_selected(window, cx),
            _ => {
                let before = self.query.text.clone();
                TextEdit::edit_key_pub(&mut self.query, &event.keystroke, cx);
                if self.query.text != before {
                    self.recompute_rows();
                    // Only a changed query should send the list back to the
                    // top; Left/Right/Home just move the caret.
                    self.selected = 0;
                    self.scroll = 0.0;
                }
                cx.notify();
            }
        }
    }

    // ---------------------------------------------------------------- header

    fn header_view(&self, total: usize, mine_count: usize, cx: &mut Context<Self>) -> Div {
        div()
            .h(px(58.0))
            .flex_none()
            .px(px(18.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .bg(rgb(c_surface()))
            .border_b_1()
            .border_color(rgb(c_border()))
            .child(
                div()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(UI_TITLE)
                    .text_color(rgb(c_text()))
                    .child("Branch inspector"),
            )
            .child(
                div()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child(format!(
                        "{} branches  \u{00b7}  {} yours",
                        total, mine_count
                    )),
            )
            .child(div().flex_1())
            .child(
                div()
                    .on_mouse_up(MouseButton::Left, cx.listener(|_this, _, window, _cx| {
                        window.remove_window();
                    }))
                    .child(button(
                        "branch-close",
                        "Close",
                        BtnKind::Ghost,
                        false,
                        true,
                        Some(30.0),
                    )),
            )
    }

    fn search_box(&self) -> Div {
        div()
            .relative()
            .w_full()
            .h(px(30.0))
            .flex_none()
            .px(px(9.0))
            .flex()
            .items_center()
            .rounded(px(5.0))
            .bg(rgb(c_surface2()))
            .border_1()
            .border_color(rgb(c_border()))
            .when(self.query.text.is_empty(), |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(9.0))
                        .text_size(UI)
                        .text_color(rgb(c_faint()))
                        .child("Search branches\u{2026}"),
                )
            })
            .child(edit_line(&self.query, "", true, UI_FAMILY, UI, c_text()))
    }

    fn toolbar_view(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex_none()
            .px(px(18.0))
            .py(px(10.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .bg(rgb(c_bg()))
            .child(
                div()
                    .flex_none()
                    .w(px(260.0))
                    .min_w(px(180.0))
                    .child(self.search_box()),
            )
            .child(self.sort_button(BranchSort::Updated, "branch-sort-updated", cx))
            .child(self.sort_button(BranchSort::Author, "branch-sort-author", cx))
            .child(self.sort_button(BranchSort::Name, "branch-sort-name", cx))
            .child(div().flex_1())
            .child(
                div()
                    .w(px(18.0))
                    .flex()
                    .items_center()
                    .justify_end()
                    .when(self.loading, |d| d.child(loading_dots(3.0, c_accent()))),
            )
            .child(self.author_button(cx))
            .child(self.actions_button(cx))
            .child(
                div()
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        if !this.loading {
                            this.reload(cx);
                        }
                    }))
                    .child(button(
                        "branch-refresh",
                        "\u{21bb}",
                        BtnKind::Subtle,
                        true,
                        !self.loading,
                        Some(28.0),
                    )),
            )
    }

    fn sort_button(
        &self,
        sort: BranchSort,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.sort == sort;
        let label = if active {
            format!(
                "{} {}",
                sort.label(),
                if self.desc { "\u{2193}" } else { "\u{2191}" }
            )
        } else {
            sort.label().to_string()
        };
        button(
            id,
            label,
            if active { BtnKind::Primary } else { BtnKind::Subtle },
            true,
            true,
            Some(28.0),
        )
        .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
            if this.sort == sort {
                this.desc = !this.desc;
            } else {
                this.sort = sort;
                this.desc = sort.desc_by_default();
            }
            this.recompute_rows();
            this.selected = 0;
            this.scroll = 0.0;
            cx.notify();
        }))
    }

    fn author_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let label = self
            .active_author_label()
            .unwrap_or_else(|| "All authors".to_string());
        button(
            "branch-author",
            format!("{}  \u{25be}", short_author(&label)),
            if self.filter_author.is_some() {
                BtnKind::Primary
            } else {
                BtnKind::Subtle
            },
            true,
            true,
            Some(28.0),
        )
        .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
            this.author_menu = !this.author_menu;
            this.actions_menu = false;
            if this.author_menu {
                this.author_scroll = 0.0;
            }
            cx.notify();
        }))
    }

    fn actions_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let enabled = self.rows.get(self.selected).is_some();
        button(
            "branch-actions",
            "Actions  \u{25be}",
            BtnKind::Subtle,
            true,
            enabled,
            Some(28.0),
        )
        .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
            if this.rows.get(this.selected).is_none() {
                return;
            }
            this.actions_menu = !this.actions_menu;
            this.actions_at = None;
            this.author_menu = false;
            cx.notify();
        }))
    }

    // ---------------------------------------------------------------- list

    fn list_view(
        &mut self,
        view_h: f32,
        content_h: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.content_h = content_h;
        self.scroll = self.scroll.clamp(0.0, (content_h - view_h).max(0.0));

        let mut list = div()
            .id("branch-list")
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .bg(rgb(c_surface()))
            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(ROW_H)).y);
                let maxs = this.max_scroll();
                this.scroll = (this.scroll - dy).clamp(0.0, maxs);
                cx.notify();
            }))
            .child(measure(self.view_h.clone()));

        if self.rows.is_empty() {
            list = list.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .w_full()
                    .h(px(120.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(UI)
                    .text_color(rgb(c_faint()))
                    .child(if self.branches.is_empty() {
                        "No branches found"
                    } else {
                        "No branches match the filters"
                    }),
            );
        }

        for (pos, &branch_index) in self.rows.iter().enumerate() {
            let top = pos as f32 * ROW_H - self.scroll;
            if top + ROW_H < 0.0 || top > view_h {
                continue;
            }
            list = list.child(self.branch_row(pos, branch_index, top, cx));
        }

        list.child(self.scrollbar(self.scroll, view_h, content_h, cx))
    }

    fn branch_row(
        &self,
        pos: usize,
        branch_index: usize,
        top: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let branch = &self.branches[branch_index];
        let selected = pos == self.selected;
        let mine = is_user_branch(branch, &self.my_name, &self.my_email);
        let is_current = branch.is_current;
        let is_remote = branch.is_remote;
        let name = branch.name.clone();
        let author = author_label(branch);
        let when = branch.when.clone();
        let subject = branch.subject.clone();

        let mut row = div()
            .id(("branch-row", pos))
            .absolute()
            .left(px(0.0))
            .top(px(top))
            .h(px(ROW_H))
            .w_full()
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(2.0))
            .pl(px(16.0))
            .pr(px(20.0))
            .when(selected, |d| d.bg(rgb(c_selection())))
            .when(!selected && mine, |d| d.bg(rgb(mix(c_surface(), c_accent(), 0.06))))
            .when(!selected, |d| d.hover(|s| s.bg(rgb(c_surface2()))))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                    this.selected = pos;
                    if ev.click_count >= 2 {
                        this.checkout_selected(window, cx);
                    } else {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    this.selected = pos;
                    this.author_menu = false;
                    this.actions_menu = true;
                    this.actions_at = Some((
                        f32::from(ev.position.x),
                        f32::from(ev.position.y),
                    ));
                    cx.notify();
                }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .w_full()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .font_family(UI_SEMI_FAMILY)
                            .text_size(UI)
                            .text_color(rgb(if is_current { c_accent() } else { c_text() }))
                            .child(name),
                    )
                    .when(is_current, |d| d.child(chip("current", c_accent())))
                    .when(is_remote, |d| d.child(chip("remote", c_muted())))
                    .when(mine, |d| d.child(chip("you", c_accent()))),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .w_full()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child(
                        div()
                            .flex_none()
                            .max_w(px(200.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .child(format!("{author}  \u{00b7}  {when}")),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_color(rgb(c_muted()))
                            .child(subject),
                    ),
            );

        if is_current {
            row = row.child(accent_bar(c_accent()));
        } else if mine {
            row = row.child(accent_bar(c_accent_deep()));
        }
        row
    }

    fn footer_view(&self, shown: usize, total: usize, active_author: Option<&str>) -> Div {
        div()
            .h(px(34.0))
            .flex_none()
            .px(px(18.0))
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(c_bg()))
            .border_t_1()
            .border_color(rgb(c_border()))
            .child(
                div()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child(match active_author {
                        Some(author) => format!(
                            "{} of {} shown  \u{00b7}  author: {}",
                            shown,
                            total,
                            short_author(author)
                        ),
                        None => format!("{} of {} shown", shown, total),
                    }),
            )
            .child(
                div()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child("Double-click or Enter to switch  \u{00b7}  Esc closes"),
            )
    }

    // ---------------------------------------------------------------- authors

    fn author_picker(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let content_h = AUTHOR_MENU_PAD_Y
            + AUTHOR_HEADER_H
            + (self.authors.len() as f32 + 1.0) * AUTHOR_ROW_H;
        let view_h = content_h.min(AUTHOR_MENU_MAX_H);
        let max_scroll = (content_h - view_h).max(0.0);
        let scroll = self.author_scroll.clamp(0.0, max_scroll);
        self.author_scroll = scroll;

        let mut inner = div()
            .absolute()
            .left(px(3.0))
            .top(px(5.0 - scroll))
            .w(px(AUTHOR_MENU_INNER_W))
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(AUTHOR_HEADER_H))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(px(9.0))
                    .text_color(rgb(c_faint()))
                    .child("FILTER BY AUTHOR"),
            )
            .child(self.author_all_row(cx));

        for (index, entry) in self.authors.iter().enumerate() {
            inner = inner.child(self.author_row(index, entry, cx));
        }

        let menu = div()
            .id("branch-author-menu")
            .absolute()
            .right(px(18.0))
            .top(px(104.0))
            .w(px(AUTHOR_MENU_W))
            .h(px(view_h))
            .overflow_hidden()
            .rounded(px(6.0))
            .bg(rgb(c_surface2()))
            .border_1()
            .border_color(rgb(c_border()))
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
            .on_scroll_wheel(cx.listener(move |this, ev: &ScrollWheelEvent, _, cx| {
                let dy = f32::from(ev.delta.pixel_delta(px(AUTHOR_ROW_H)).y);
                this.author_scroll = (this.author_scroll - dy).clamp(0.0, max_scroll);
                // Keep the branch list underneath from scrolling too.
                cx.stop_propagation();
                cx.notify();
            }))
            .child(inner);
        dropdown_enter("branch-author-menu-pop", menu)
    }

    fn actions_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let branch = self
            .rows
            .get(self.selected)
            .and_then(|&index| self.branches.get(index))
            .cloned();

        let mut items: Vec<(BranchAction, &'static str)> = Vec::new();
        let mut name = String::new();
        let mut switch_name = String::new();
        if let Some(branch) = &branch {
            name = branch.name.clone();
            switch_name = if branch.is_remote {
                name.split_once('/')
                    .map(|(_, rest)| rest.to_string())
                    .unwrap_or_else(|| name.clone())
            } else {
                name.clone()
            };
            if !branch.is_current {
                items.push((BranchAction::Switch, "Switch to branch"));
                items.push((BranchAction::Merge, "Merge into current branch"));
            }
            if !branch.is_remote {
                items.push((BranchAction::Rename, "Rename branch\u{2026}"));
                if !branch.is_current {
                    items.push((BranchAction::Delete, "Delete branch\u{2026}"));
                }
            }
            items.push((BranchAction::CopyName, "Copy branch name"));
        }

        let row_count = items.len().max(1);
        let content_h = 10.0 + ACTION_HEADER_H + row_count as f32 * ACTION_ROW_H;
        let mut inner = div()
            .absolute()
            .left(px(3.0))
            .top(px(5.0))
            .w(px(ACTION_MENU_INNER_W))
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(ACTION_HEADER_H))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(px(9.0))
                    .text_color(rgb(c_faint()))
                    .child("BRANCH ACTIONS"),
            );

        if items.is_empty() {
            inner = inner.child(
                div()
                    .h(px(ACTION_ROW_H))
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child("No branch selected"),
            );
        }

        for (index, (action, label)) in items.into_iter().enumerate() {
            let name = name.clone();
            let switch_name = switch_name.clone();
            inner = inner.child(
                div()
                    .id(("branch-action", index))
                    .h(px(ACTION_ROW_H))
                    .w_full()
                    .px(px(8.0))
                    .rounded(px(4.0))
                    .flex()
                    .items_center()
                    .when(action == BranchAction::Delete, |d| d.text_color(rgb(c_red())))
                    .hover(|s| s.bg(rgb(c_surface3())))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            this.actions_menu = false;
                            this.actions_at = None;
                            window.remove_window();
                            let Some(main) = &this.main else { return };
                            match action {
                                BranchAction::Switch => {
                                    let target = switch_name.clone();
                                    let _ = main.update(cx, |app, cx| app.checkout(&target, cx));
                                }
                                BranchAction::Merge => {
                                    let target = name.clone();
                                    let _ = main.update(cx, |app, cx| {
                                        app.confirm_merge_branch(target, cx)
                                    });
                                }
                                BranchAction::Rename => {
                                    let target = name.clone();
                                    let _ = main.update(cx, |app, cx| {
                                        app.prompt_rename_branch(target, cx)
                                    });
                                }
                                BranchAction::Delete => {
                                    let target = name.clone();
                                    let _ = main.update(cx, |app, cx| {
                                        app.confirm_delete_branch(target, cx)
                                    });
                                }
                                BranchAction::CopyName => {
                                    let target = name.clone();
                                    let _ = main.update(cx, |app, cx| app.copy_text(&target, cx));
                                }
                            }
                        }),
                    )
                    .child(label),
            );
        }

        let menu = div()
            .id("branch-actions-menu")
            .absolute()
            .w(px(ACTION_MENU_W))
            .h(px(content_h))
            .overflow_hidden()
            .rounded(px(6.0))
            .bg(rgb(c_surface2()))
            .border_1()
            .border_color(rgb(c_border()))
            .on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| {
                cx.stop_propagation();
            }))
            .child(inner);
        // The toolbar button anchors the menu under itself; right-clicking a
        // branch opens the same menu at the pointer.
        let menu = if let Some((x, y)) = self.actions_at {
            let size = window.viewport_size();
            let vw = f32::from(size.width);
            let vh = f32::from(size.height);
            let max_x = (vw - ACTION_MENU_W - 8.0).max(8.0);
            let max_y = (vh - content_h - 8.0).max(8.0);
            menu.left(px(x.clamp(8.0, max_x)))
                .top(px(y.clamp(8.0, max_y)))
        } else {
            menu.right(px(18.0)).top(px(104.0))
        };
        dropdown_enter("branch-actions-menu-pop", menu)
    }

    fn author_all_row(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let all_active = self.filter_author.is_none();
        div()
            .id("branch-author-all")
            .h(px(AUTHOR_ROW_H))
            .w_full()
            .px(px(8.0))
            .rounded(px(4.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .when(all_active, |d| d.bg(rgb(c_surface3())))
            .hover(|s| s.bg(rgb(c_surface3())))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                this.filter_author = None;
                this.author_menu = false;
                this.recompute_rows();
                this.selected = 0;
                this.scroll = 0.0;
                cx.notify();
            }))
            .child(
                div()
                    .flex_1()
                    .when(all_active, |d| d.text_color(rgb(c_accent())))
                    .child("All authors"),
            )
            .child(
                div()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child(self.branches.len().to_string()),
            )
    }

    fn author_row(&self, index: usize, entry: &AuthorEntry, cx: &mut Context<Self>) -> Stateful<Div> {
        let active = self.filter_author.as_deref() == Some(entry.key.as_str());
        let mine = !self.my_key.is_empty() && entry.key == self.my_key;
        let chosen = entry.key.clone();
        let label = entry.label.clone();
        div()
            .id(("branch-author-item", index))
            .h(px(AUTHOR_ROW_H))
            .w_full()
            .px(px(8.0))
            .rounded(px(4.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .when(active, |d| d.bg(rgb(c_surface3())))
            .hover(|s| s.bg(rgb(c_surface3())))
            .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                this.filter_author = Some(chosen.clone());
                this.author_menu = false;
                this.recompute_rows();
                this.selected = 0;
                this.scroll = 0.0;
                cx.notify();
            }))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .when(active, |d| d.text_color(rgb(c_accent())))
                    .child(label),
            )
            .when(mine, |d| d.child(chip("you", c_accent())))
            .child(
                div()
                    .flex_none()
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .child(entry.count.to_string()),
            )
    }

    // ---------------------------------------------------------------- scrollbar

    fn scrollbar(
        &self,
        scroll: f32,
        view_h: f32,
        content_h: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let hot = self.bar_drag.is_some();
        let bar = canvas(
            move |bounds, _, _| bounds,
            move |bounds, _, window, _| {
                let h = f32::from(bounds.size.height);
                let geometry = BarGeometry::new(view_h, content_h, scroll);
                if h <= 0.0 || !geometry.has_scroll() {
                    return;
                }
                let x = f32::from(bounds.origin.x) + f32::from(bounds.size.width) - 8.0;
                let y = f32::from(bounds.origin.y) + 4.0 + geometry.thumb_offset;
                let color = if hot { mix(c_border(), c_text(), 0.35) } else { c_border() };
                window.paint_quad(PaintQuad {
                    bounds: Bounds {
                        origin: point(px(x), px(y)),
                        size: size(px(4.0), px(geometry.thumb)),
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
        .right(px(0.0))
        .top(px(0.0))
        .h_full()
        .w(px(BAR_W));

        div()
            .absolute()
            .right(px(0.0))
            .top(px(0.0))
            .w(px(BAR_W))
            .h_full()
            .child(bar)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    let view_h = this.view_h.get();
                    let geometry = BarGeometry::new(view_h, this.content_h, this.scroll);
                    if !geometry.has_scroll() {
                        return;
                    }
                    let thumb_top = 4.0 + geometry.thumb_offset;
                    let pos = f32::from(ev.position.y);
                    if pos >= thumb_top && pos < thumb_top + geometry.thumb {
                        this.bar_drag = Some(pos - thumb_top);
                    } else {
                        let page = view_h.max(1.0);
                        let next = if pos < thumb_top {
                            this.scroll - page
                        } else {
                            this.scroll + page
                        };
                        this.scroll = next.clamp(0.0, geometry.max_scroll);
                    }
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(
                move |this, ev: &MouseMoveEvent, _, cx| {
                    let Some(off) = this.bar_drag else {
                        return;
                    };
                    let geometry =
                        BarGeometry::new(this.view_h.get(), this.content_h, this.scroll);
                    let offset = (f32::from(ev.position.y) - 4.0 - off)
                        .clamp(0.0, geometry.span);
                    this.scroll = geometry.scroll_at(offset);
                    cx.notify();
                },
            ))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.bar_drag.take().is_some() {
                        cx.notify();
                    }
                }),
            )
    }
}

fn accent_bar(color: u32) -> Div {
    div()
        .absolute()
        .left(px(0.0))
        .top(px(0.0))
        .w(px(3.0))
        .h_full()
        .bg(rgb(color))
}

impl Render for BranchInspector {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows_len = self.rows.len();
        if self.selected >= rows_len {
            self.selected = rows_len.saturating_sub(1);
        }

        let total = self.branches.len();
        let mine_count = self.mine_count();
        let active_author = self.active_author_label();
        let view_h = self.view_height();
        let content_h = rows_len as f32 * ROW_H;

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
                this.on_key(ev, window, cx);
            }))
            .child(self.header_view(total, mine_count, cx))
            .child(self.toolbar_view(cx))
            .child(self.list_view(view_h, content_h, cx))
            .child(self.footer_view(rows_len, total, active_author.as_deref()));

        if self.author_menu {
            let picker = self.author_picker(cx);
            root = root.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .size_full()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.author_menu = false;
                        cx.notify();
                    }))
                    .child(picker),
            );
        }

        if self.actions_menu {
            let picker = self.actions_picker(window, cx);
            root = root.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(px(0.0))
                    .size_full()
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.actions_menu = false;
                        this.actions_at = None;
                        cx.notify();
                    }))
                    .child(picker),
            );
        }

        root
    }
}

#[cfg(test)]
mod scrollbar_geometry_tests {
    use super::BarGeometry;

    #[test]
    fn bar_geometry_clamps_and_maps_offsets() {
        let geometry = BarGeometry::new(100.0, 400.0, 150.0);
        assert!(geometry.has_scroll());
        assert_eq!(geometry.max_scroll, 300.0);
        assert_eq!(geometry.thumb, 30.0);
        assert!((geometry.thumb_offset - 31.0).abs() < 0.01);
        assert!((geometry.scroll_at(geometry.span) - 300.0).abs() < 0.01);

        let fitted = BarGeometry::new(100.0, 100.0, 0.0);
        assert!(!fitted.has_scroll());
        assert_eq!(fitted.thumb_offset, 0.0);
    }
}
