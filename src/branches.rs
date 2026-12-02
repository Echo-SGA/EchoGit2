//! Branch inspector window: all local and remote branches with search, sorting
//! and a highlight for branches whose tip was authored by the current user.

use std::path::Path;

use gpui_kit::prelude::*;
use gpui_kit::*;
use gpui_kit::{InteractiveElement, ParentElement, StatefulInteractiveElement, Styled};

use crate::app::EchoApp;
use crate::git::{BranchInfo, GitClient};
use crate::theme::*;
use crate::ui::*;

const ROW_H: f32 = 44.0;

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

/// Apply the search box and the chosen ordering. Returns indices into `branches`.
pub fn filtered_indices(
    branches: &[BranchInfo],
    query: &str,
    sort: BranchSort,
    desc: bool,
) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let mut rows: Vec<usize> = branches
        .iter()
        .enumerate()
        .filter(|(_, branch)| {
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
        BranchSort::Author => rows.sort_by(|a, b| {
            branches[*a]
                .author
                .to_lowercase()
                .cmp(&branches[*b].author.to_lowercase())
                .then_with(|| branches[*a].name.cmp(&branches[*b].name))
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

pub struct BranchInspector {
    git: GitClient,
    main: Option<WeakEntity<EchoApp>>,
    branches: Vec<BranchInfo>,
    my_name: String,
    my_email: String,
    query: TextEdit,
    sort: BranchSort,
    desc: bool,
    selected: usize,
    scroll: ScrollHandle,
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
        let mut view = Self {
            git,
            main,
            branches,
            my_name,
            my_email,
            query: TextEdit::default(),
            sort: BranchSort::Updated,
            desc: true,
            selected: 0,
            scroll: ScrollHandle::new(),
            focus_handle: cx.focus_handle(),
        };
        view.branches.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        window.focus(&view.focus_handle, cx);
        view
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let current = self.git.current_branch();
        self.branches = self.git.get_branch_details(&current);
        self.selected = 0;
        self.scroll.scroll_to_item(0);
        cx.notify();
    }

    fn rows(&self) -> Vec<usize> {
        filtered_indices(&self.branches, &self.query.text, self.sort, self.desc)
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let len = self.rows().len();
        if len == 0 {
            return;
        }
        self.selected = (self.selected as isize + delta).rem_euclid(len as isize) as usize;
        self.scroll.scroll_to_item(self.selected);
        cx.notify();
    }

    fn checkout_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rows = self.rows();
        let Some(&index) = rows.get(self.selected) else {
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
        match key {
            "escape" => window.remove_window(),
            "up" => self.move_selection(-1, cx),
            "down" => self.move_selection(1, cx),
            "enter" => self.checkout_selected(window, cx),
            _ => {
                TextEdit::edit_key_pub(&mut self.query, &event.keystroke, cx);
                self.selected = 0;
                self.scroll.scroll_to_item(0);
                cx.notify();
            }
        }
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
            this.selected = 0;
            this.scroll.scroll_to_item(0);
            cx.notify();
        }))
    }
}

impl Render for BranchInspector {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.rows();
        if self.selected >= rows.len() {
            self.selected = rows.len().saturating_sub(1);
        }

        let total = self.branches.len();
        let mine_count = self
            .branches
            .iter()
            .filter(|b| is_user_branch(b, &self.my_name, &self.my_email))
            .count();

        let header = div()
            .h(px(58.0))
            .flex_none()
            .px(px(18.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .bg(rgb(SURFACE))
            .border_b_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .font_family(UI_SEMI_FAMILY)
                    .text_size(UI_TITLE)
                    .text_color(rgb(TEXT))
                    .child("Branch inspector"),
            )
            .child(
                div()
                    .text_size(UI_SMALL)
                    .text_color(rgb(FAINT))
                    .child(format!(
                        "{} branches  \u{00b7}  {} yours",
                        total, mine_count
                    )),
            )
            .child(div().flex_1())
            .child(
                div().on_mouse_up(MouseButton::Left, cx.listener(|_this, _, window, _cx| {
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
            );

        let search_box = div()
            .relative()
            .w(px(300.0))
            .h(px(30.0))
            .flex_none()
            .px(px(9.0))
            .flex()
            .items_center()
            .rounded(px(5.0))
            .bg(rgb(SURFACE2))
            .border_1()
            .border_color(rgb(BORDER))
            .when(self.query.text.is_empty(), |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(9.0))
                        .text_size(UI)
                        .text_color(rgb(FAINT))
                        .child("Search name, author or subject\u{2026}"),
                )
            })
            .child(edit_line(&self.query, "", true, UI_FAMILY, UI, TEXT));

        let toolbar = div()
            .flex_none()
            .px(px(18.0))
            .py(px(10.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .bg(rgb(BG))
            .child(search_box)
            .child(
                self.sort_button(BranchSort::Updated, "branch-sort-updated", cx),
            )
            .child(self.sort_button(BranchSort::Author, "branch-sort-author", cx))
            .child(self.sort_button(BranchSort::Name, "branch-sort-name", cx))
            .child(div().flex_1())
            .child(
                div()
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                        this.reload(cx);
                    }))
                    .child(button(
                        "branch-refresh",
                        "Refresh",
                        BtnKind::Subtle,
                        true,
                        true,
                        Some(28.0),
                    )),
            );

        let mut list = div()
            .id("branch-list")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .bg(rgb(SURFACE));

        if rows.is_empty() {
            list = list.child(
                div()
                    .h(px(120.0))
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(UI)
                    .text_color(rgb(FAINT))
                    .child("No branches match the search"),
            );
        }

        for (pos, &branch_index) in rows.iter().enumerate() {
            let branch = &self.branches[branch_index];
            let selected = pos == self.selected;
            let mine = is_user_branch(branch, &self.my_name, &self.my_email);
            let is_current = branch.is_current;
            let is_remote = branch.is_remote;
            let name = branch.name.clone();
            let author = branch.author.clone();
            let when = branch.when.clone();
            let subject = branch.subject.clone();

            let mut row = div()
                .id(("branch-row", pos))
                .relative()
                .h(px(ROW_H))
                .w_full()
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(2.0))
                .px(px(16.0))
                .when(selected, |d| d.bg(rgb(SELECTION)))
                .when(!selected && mine, |d| d.bg(rgb(mix(SURFACE, ACCENT, 0.06))))
                .when(!selected, |d| d.hover(|s| s.bg(rgb(SURFACE2))))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                    this.selected = pos;
                    if ev.click_count >= 2 {
                        this.checkout_selected(window, cx);
                    } else {
                        cx.notify();
                    }
                }))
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
                                .text_color(rgb(if is_current { ACCENT } else { TEXT }))
                                .child(name),
                        )
                        .when(is_current, |d| d.child(chip("current", ACCENT)))
                        .when(is_remote, |d| d.child(chip("remote", MUTED)))
                        .when(mine, |d| d.child(chip("you", ACCENT))),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .w_full()
                        .text_size(UI_SMALL)
                        .text_color(rgb(FAINT))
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
                                .text_color(rgb(MUTED))
                                .child(subject),
                        ),
                );

            if is_current {
                row = row.child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .w(px(3.0))
                        .h_full()
                        .bg(rgb(ACCENT)),
                );
            } else if mine {
                row = row.child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(0.0))
                        .w(px(3.0))
                        .h_full()
                        .bg(rgb(ACCENT_DEEP)),
                );
            }

            list = list.child(row);
        }

        let footer = div()
            .h(px(34.0))
            .flex_none()
            .px(px(18.0))
            .flex()
            .items_center()
            .justify_between()
            .bg(rgb(BG))
            .border_t_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .text_size(UI_SMALL)
                    .text_color(rgb(FAINT))
                    .child(format!("{} of {} shown", rows.len(), total)),
            )
            .child(
                div()
                    .text_size(UI_SMALL)
                    .text_color(rgb(FAINT))
                    .child("Double-click or Enter to switch  \u{00b7}  Esc closes"),
            );

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BG))
            .text_color(rgb(TEXT))
            .font_family(UI_FAMILY)
            .text_size(UI)
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                this.on_key(ev, window, cx);
            }))
            .child(header)
            .child(toolbar)
            .child(list)
            .child(footer)
    }
}
