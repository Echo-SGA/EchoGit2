//! Application state and the main window, ported from `MainForm.cs`.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::conflict::{self, Choice, ConflictDoc, DocMode};
use crate::console::{self, Console, ConsoleEvent};
use crate::diff;
use crate::git::{self, ChangeItem, CommitInfo, GitClient, RepoStatus, StashInfo};
use crate::policy;
use crate::settings::{self, Settings};
use crate::theme::*;
use crate::ui::*;
use crate::update::{self, ReleaseInfo, UpdateStatus};

// Tab is consumed by gpui-base's Root focus traversal before key listeners run,
// so the console completion is registered as an action in a deeper key context.
gpui_kit::actions!([CompleteSuggestion]);

// ---------------------------------------------------------------- models

pub(crate) const CHANGE_ROW_H: f32 = 30.0;
pub(crate) const CHANGE_HEAD_H: f32 = 28.0;

#[derive(Clone, Debug)]
pub enum ChangeRow {
    Header(String),
    Item {
        path: String,
        name: String,
        dir: String,
        badge: char,
        color: u32,
        staged: bool,
        orig: String,
        untracked: bool,
        conflicted: bool,
    },
}

impl ChangeRow {
    pub fn path(&self) -> Option<&str> {
        match self {
            ChangeRow::Header(_) => None,
            ChangeRow::Item { path, .. } => Some(path),
        }
    }
    pub fn is_header(&self) -> bool {
        matches!(self, ChangeRow::Header(_))
    }
    pub fn staged(&self) -> bool {
        matches!(self, ChangeRow::Item { staged, .. } if *staged)
    }
    pub fn conflicted(&self) -> bool {
        matches!(self, ChangeRow::Item { conflicted, .. } if *conflicted)
    }
    pub fn untracked(&self) -> bool {
        matches!(self, ChangeRow::Item { untracked, .. } if *untracked)
    }
    pub fn orig(&self) -> String {
        match self {
            ChangeRow::Item { orig, .. } => orig.clone(),
            _ => String::new(),
        }
    }
    pub fn uid(&self) -> String {
        match self {
            ChangeRow::Header(t) => format!("h:{t}"),
            // A partially staged file has two rows with the same path; the
            // flag keeps the selection on the row the user picked.
            ChangeRow::Item { path, staged, .. } => format!("i:{staged}:{path}"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct DocLine {
    pub text: String,
    pub color: u32,
    pub bg: Option<u32>,
}

/// Parse diff text away from the UI thread before handing it to [`DocView`].
fn parse_diff_lines(text: &str) -> Vec<DocLine> {
    diff::parse_diff(text)
        .into_iter()
        .map(|line| DocLine {
            text: line.text,
            color: line.kind.color(),
            bg: None,
        })
        .collect()
}

enum PreparedChange {
    Conflict(String),
    Diff(Vec<DocLine>),
}

pub struct DocView {
    pub lines: Vec<DocLine>,
    pub scroll: f32,
    pub hscroll: f32,
    pub hot: bool,
    pub dragging: bool,
    pub drag_off: f32,
    pub hdragging: bool,
    pub hdrag_off: f32,
    pub view_h: Rc<Cell<f32>>,
    pub view_w: Rc<Cell<f32>>,
    pub content_w: f32,
    pub empty: Option<String>,
}

impl Default for DocView {
    fn default() -> Self {
        Self {
            lines: vec![],
            scroll: 0.0,
            hscroll: 0.0,
            hot: false,
            dragging: false,
            drag_off: 0.0,
            hdragging: false,
            hdrag_off: 0.0,
            view_h: Rc::new(Cell::new(0.0)),
            view_w: Rc::new(Cell::new(0.0)),
            content_w: 0.0,
            empty: None,
        }
    }
}

impl DocView {
    pub fn message(text: impl Into<String>, color: u32) -> Self {
        let mut v = Self::default();
        v.set_message(text, color);
        v
    }

    pub fn set_message(&mut self, text: impl Into<String>, color: u32) {
        self.lines = vec![DocLine { text: text.into(), color, bg: None }];
        self.empty = None;
        self.scroll = 0.0;
        self.hscroll = 0.0;
        self.recalc_width();
    }

    pub fn set_diff(&mut self, text: &str) {
        if text.trim().is_empty() {
            self.set_message("No changes to show.", c_muted());
            return;
        }
        self.set_lines(parse_diff_lines(text));
    }

    /// Install lines that were parsed off the UI thread.
    pub fn set_lines(&mut self, lines: Vec<DocLine>) {
        self.lines = lines;
        self.empty = None;
        self.scroll = 0.0;
        self.hscroll = 0.0;
        self.recalc_width();
    }

    pub fn set_conflict_preview(&mut self, text: &str) {
        if text.is_empty() {
            self.set_message("The file is deleted on one side.", c_muted());
            return;
        }
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<String> = normalized.split('\n').map(|s| s.to_string()).collect();
        self.lines = conflict::paint_lines(&lines, diff::MAX_LINES)
            .into_iter()
            .map(|l| {
                let (color, bg) = l.kind.colors();
                DocLine { text: l.text, color, bg }
            })
            .collect();
        self.scroll = 0.0;
        self.hscroll = 0.0;
        self.recalc_width();
    }

    /// Keep already-parsed diff/conflict colours readable after a theme switch.
    pub fn recolor(&mut self, old: &Palette, new: &Palette) {
        for line in &mut self.lines {
            line.color = crate::theme::remap_cached_color(line.color, old, new);
            if let Some(bg) = line.bg.as_mut() {
                *bg = crate::theme::remap_cached_color(*bg, old, new);
            }
        }
    }

    fn recalc_width(&mut self) {
        let widest = self
            .lines
            .iter()
            .map(|line| doc_line_width(&line.text))
            .fold(0.0, f32::max);
        self.content_w = widest + 28.0;
    }

    pub fn content_h(&self) -> f32 {
        self.lines.len() as f32 * ROW_H
    }

    pub fn max_scroll(&self) -> f32 {
        (self.content_h() - self.view_h.get()).max(0.0)
    }

    pub fn max_hscroll(&self) -> f32 {
        (self.content_w - self.view_w.get()).max(0.0)
    }
}

/// Approximate advance of one monospace character at [`RTF_BODY`].
pub const MONO_ADVANCE: f32 = 8.0;

/// Pixel width of a document line, expanding tabs to four columns.
pub fn doc_line_width(text: &str) -> f32 {
    let cols: usize = text
        .chars()
        .map(|c| if c == '\t' { 4 } else { 1 })
        .sum();
    cols as f32 * MONO_ADVANCE
}

/// Derive a safe folder name from a clone URL. Handles HTTPS and scp-like
/// SSH URLs (`git@host:user/repo.git`) and strips the `.git` suffix.
pub fn clone_folder_name(url: &str) -> String {
    let trimmed = url.trim().trim_end_matches(['/', '\\']);
    let trimmed = trimmed
        .split(|c| c == '?' || c == '#')
        .next()
        .unwrap_or(trimmed);
    let trimmed = trimmed.trim_end_matches(['/', '\\']);
    let trimmed = trimmed.strip_suffix(".git").unwrap_or(trimmed);
    let base = trimmed
        .rsplit(['/', '\\', ':'])
        .next()
        .unwrap_or(trimmed);
    let mut name: String = base
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            {
                '-'
            } else {
                c
            }
        })
        .collect();
    name = name.trim().trim_matches('.').trim().to_string();
    if name.is_empty() {
        return "repository".to_string();
    }
    // Windows refuses reserved device names as folder names.
    const MAX_LEN: usize = 80;
    if name.chars().count() > MAX_LEN {
        name = name.chars().take(MAX_LEN).collect::<String>();
        name = name.trim().trim_end_matches(['.', ' ']).to_string();
        if name.is_empty() {
            return "repository".to_string();
        }
    }
    let upper = name.to_ascii_uppercase();
    let stem = upper.split('.').next().unwrap_or("");
    let reserved = matches!(stem, "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'));
    if reserved {
        format!("{name}-repo")
    } else {
        name
    }
}

/// Render a `git` argument vector for the console echo. Only arguments that
/// need quoting are wrapped, so the log line looks like a normal command.
fn display_git_args(args: &[String]) -> String {
    args.iter()
        .map(|a| {
            if a.chars().any(|c| c.is_whitespace() || c == '"') {
                git::quote_cmd(a)
            } else {
                a.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Return the argument after a `cd`-style prefix (`cd ..`, `cd\`, `cd /tmp`).
pub(crate) fn cd_argument(cmd: &str) -> Option<&str> {    let bytes = cmd.as_bytes();
    if bytes.len() < 3
        || !bytes[0].eq_ignore_ascii_case(&b'c')
        || !bytes[1].eq_ignore_ascii_case(&b'd')
    {
        return None;
    }
    let rest = &cmd[2..];
    match rest.chars().next()? {
        ' ' | '\t' | '\\' | '/' | '.' => Some(rest),
        _ => None,
    }
}

pub const ROW_H: f32 = 17.0;

#[derive(Clone, Debug, Default)]
pub struct ListState {
    pub scroll: f32,
    pub hot: bool,
    pub dragging: bool,
    pub drag_off: f32,
    pub hover: Option<usize>,
    pub view_h: Rc<Cell<f32>>,
    pub content_h: f32,
}

impl ListState {
    pub fn content_h(&self) -> f32 {
        self.content_h
    }
}

// ---------------------------------------------------------------- menus / dialogs

#[derive(Clone, Debug, PartialEq)]
pub enum MenuAction {
    OpenRepo,
    CloneRepo,
    NewBranch,
    BranchInspector,
    Fetch,
    Checkout(String),
    StashApply(String),
    StashPop(String),
    StashDrop(String),
    CopyText(String),
    Stage,
    Unstage,
    Discard,
    Resolve,
    OpenFile,
    RevealPath(String),
    CopyPath(String),
    CopyHash(String),
    CopySubject(String),
    ShowInConsole(String),
    OpenRecent(String),
    RemoveRecent(String),
    None,
}

#[derive(Clone, Debug)]
pub struct MenuItem {
    pub label: String,
    pub checked: bool,
    pub separator: bool,
    pub action: MenuAction,
}

#[derive(Clone, Debug)]
pub struct Menu {
    pub x: f32,
    pub y: f32,
    pub items: Vec<MenuItem>,
    pub width: f32,
}

impl Menu {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y, items: Vec::new(), width: 220.0 }
    }
    pub fn item(mut self, label: impl Into<String>, action: MenuAction) -> Self {
        self.items.push(MenuItem { label: label.into(), checked: false, separator: false, action });
        self
    }
    pub fn checked(mut self, label: impl Into<String>, action: MenuAction) -> Self {
        self.items.push(MenuItem { label: label.into(), checked: true, separator: false, action });
        self
    }
    pub fn separator(mut self) -> Self {
        self.items.push(MenuItem { label: String::new(), checked: false, separator: true, action: MenuAction::None });
        self
    }
}

#[derive(Clone, Debug)]
pub enum Pending {
    InitRepo(String),
    Discard(ChangeItem),
    KeepDeleted(String),
    MergeBranch(String),
    RenameBranch(String),
    DeleteBranch(String),
    CloneRepo,
    StashSave,
    DropStash(String),
    RestoreOriginal,
    Quit,
    None,
}

#[derive(Clone, Debug)]
pub struct Modal {
    pub title: String,
    pub message: String,
    pub ok: String,
    pub cancel: Option<String>,
    pub danger: bool,
    pub details: Option<String>,
    pub prompt: Option<TextEdit>,
    pub pending: Option<Pending>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Focus {
    None,
    Commit,
    Console,
    Prompt,
}

// ---------------------------------------------------------------- app

pub struct EchoApp {
    pub git: GitClient,
    pub repo: Option<String>,
    pub status: Option<RepoStatus>,
    pub commits: Vec<CommitInfo>,
    /// Last loaded HEAD; history only reloads when this changes.
    pub head: Option<String>,
    pub branches: Vec<String>,
    pub git_version: String,
    pub tab: usize,
    pub busy: bool,
    /// Incremented whenever work starts. A background refresh only clears the
    /// busy state if no newer operation has started in the meantime.
    pub busy_epoch: u64,
    pub working_text: Option<String>,
    pub toast: Option<(String, bool, u64)>,
    pub toast_seq: u64,
    pub default_status_right: String,
    /// Cached status-bar summary; rebuilt only when the repository status changes.
    pub status_text: String,

    pub change_rows: Vec<ChangeRow>,
    pub change_offsets: Vec<f32>,
    pub changes: ListState,
    pub sel_change: Option<usize>,
    pub history: ListState,
    pub sel_commit: Option<usize>,
    pub stashes: Vec<StashInfo>,
    pub stash: ListState,
    pub sel_stash: Option<usize>,
    pub recent: ListState,
    pub recent_paths: Vec<String>,
    pub recent_sel: Option<usize>,

    pub commit_edit: TextEdit,
    pub amend: bool,

    pub diff: DocView,
    pub diff_key: Option<(String, bool, bool, bool)>,
    /// Increments for every file-diff request; older results are discarded.
    pub diff_seq: u64,
    pub commit_diff: DocView,
    /// Increments for every commit-detail request; older results are discarded.
    pub commit_diff_seq: u64,
    pub conflict_preview: Option<ConflictDoc>,

    pub console: Console,
    pub console_scroll: ListState,
    pub console_started: Option<Instant>,
    pub console_finished_toast: Option<String>,
    /// Repository to open after a console command succeeds (used by clone).
    pub console_open_after: Option<String>,

    pub split: f32,
    pub history_split: f32,
    pub drag_split: Option<u8>,

    pub help_lang: String,
    pub menu: Option<Menu>,
    pub menu_scroll: f32,
    pub menu_anchor: Option<(f32, f32, bool)>,
    pub modal: Option<Modal>,
    pub modal_prompt_is_branch: bool,
    pub update_popup: bool,
    pub focus_refresh_at: Option<Instant>,
    pub focus: Focus,
    pub focus_handle: FocusHandle,
    pub settings: Settings,
    pub theme_palette: Palette,
    pub diff_host_h: Rc<Cell<f32>>,
    pub history_host_h: Rc<Cell<f32>>,
    pub window_size: Size<Pixels>,
    pub windowed_size: Size<Pixels>,
    pub maximized: bool,
    pub bar_hot: Option<u8>,
    pub bar_drag: Option<(u8, f32)>,
    pub quit: bool,
    /// Root of the open repository when it is the team's ECHO-MOD repository.
    pub protected_root: Option<String>,
    pub last_title: String,
    /// Increments for every refresh; stale refreshes discard their results.
    pub refresh_seq: u64,
}

impl EchoApp {
    pub fn new(start_path: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = settings::load_settings();
        crate::theme::apply(settings.theme, settings.custom_theme);
        let git_version = git::git_version();
        let focus_handle = cx.focus_handle();
        let initial_bounds = window.window_bounds();
        let window_size = match initial_bounds {
            WindowBounds::Windowed(bounds) => bounds.size,
            _ => size(
                px(settings.width.unwrap_or(1300.0)),
                px(settings.height.unwrap_or(840.0)),
            ),
        };
        let maximized = matches!(initial_bounds, WindowBounds::Maximized(_));
        let mut app = Self {
            git: GitClient::new(""),
            repo: None,
            status: None,
            commits: Vec::new(),
            head: None,
            branches: Vec::new(),
            git_version,
            tab: 0,
            busy: false,
            busy_epoch: 0,
            working_text: None,
            toast: None,
            toast_seq: 0,
            default_status_right: String::new(),
            status_text: String::new(),
            change_rows: Vec::new(),
            change_offsets: Vec::new(),
            changes: ListState::default(),
            sel_change: None,
            history: ListState::default(),
            sel_commit: None,
            stashes: Vec::new(),
            stash: ListState::default(),
            sel_stash: None,
            recent: ListState::default(),
            recent_paths: Vec::new(),
            recent_sel: None,
            commit_edit: TextEdit::default(),
            amend: false,
            diff: DocView::message("Select a changed file to view its diff.", c_muted()),
            diff_key: None,
            diff_seq: 0,
            commit_diff: DocView::message("Select a commit to see its details.", c_muted()),
            commit_diff_seq: 0,
            conflict_preview: None,
            console: Console::default(),
            console_scroll: ListState::default(),
            console_started: None,
            console_finished_toast: None,
            console_open_after: None,
            split: settings.split.map(|v| v as f32).unwrap_or(-1.0),
            history_split: 0.52,
            drag_split: None,
            help_lang: settings.help_lang.clone(),
            menu: None,
            menu_scroll: 0.0,
            menu_anchor: None,
            modal: None,
            modal_prompt_is_branch: false,
            update_popup: false,
            focus_refresh_at: None,
            focus: Focus::None,
            focus_handle,
            settings: settings.clone(),
            theme_palette: crate::theme::palette(),
            diff_host_h: Rc::new(Cell::new(0.0)),
            history_host_h: Rc::new(Cell::new(0.0)),
            window_size,
            windowed_size: window_size,
            maximized,
            bar_hot: None,
            bar_drag: None,
            quit: false,
            protected_root: None,
            last_title: String::new(),
            refresh_seq: 0,
        };
        window.focus(&app.focus_handle, cx);
        let weak = cx.weak_entity();
        cx.on_window_closed(move |cx, _id| {
            let _ = weak.update(cx, |this, _cx| {
                this.persist_settings();
            });
        })
        .detach();
        cx.observe_window_bounds(window, |this, window, _cx| {
            let bounds = window.window_bounds();
            let size = bounds.get_bounds().size;
            // Closing a window can report a transient empty placement; keep the
            // last real size instead of persisting negative or zero dimensions.
            if size.width > px(200.0) && size.height > px(200.0) {
                let is_maximized =
                    window.is_maximized() || matches!(bounds, WindowBounds::Maximized(_));
                this.maximized = is_maximized;
                if !is_maximized && matches!(bounds, WindowBounds::Windowed(_)) {
                    this.windowed_size = size;
                }
            }
        })
        .detach();
        cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active()
                || !this.settings.refresh_on_focus
                || this.repo.is_none()
                || this.busy
                || this.update_popup
            {
                return;
            }
            // Alt-Tab and opening/closing the child windows can produce a short
            // burst of activation events; one refresh per second is plenty.
            let now = Instant::now();
            if this
                .focus_refresh_at
                .map_or(true, |last| now.duration_since(last) >= Duration::from_secs(1))
            {
                this.focus_refresh_at = Some(now);
                this.refresh_all(false, cx);
            }
        })
        .detach();
        app.default_status_right = if app.git_version.is_empty() {
            format!("{} {}", settings::NAME, settings::VERSION)
        } else {
            format!("{}  \u{00b7}  {} {}", app.git_version, settings::NAME, settings::VERSION)
        };

        let initial = start_path.clone().or_else(|| settings.last_repo.clone());
        let interactive = app.settings.last_repo.is_none();
        let _ = interactive;
        if let Some(path) = initial {
            app.open_repo(&path, cx, start_path.is_some());
        } else {
            app.refresh_recent();
        }
        if app.settings.auto_update && !cfg!(debug_assertions) {
            cx.defer_in(window, |app, _window, cx| app.check_for_updates(true, cx));
        }
        app
    }

    // ------------------------------------------------------------ helpers

    pub fn toast(&mut self, text: impl Into<String>, error: bool, cx: &mut Context<Self>) {
        self.toast_seq += 1;
        let seq = self.toast_seq;
        self.toast = Some((text.into(), error, seq));
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(6)).await;
            let _ = this.update(cx, |this, cx| {
                if this.toast.as_ref().map(|t| t.2) == Some(seq) {
                    this.toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn set_working(&mut self, working: bool, text: Option<String>, cx: &mut Context<Self>) {
        if working {
            self.busy_epoch = self.busy_epoch.wrapping_add(1);
        }
        self.busy = working;
        self.working_text = if working { text } else { None };
        cx.notify();
    }

    /// Show a popup menu with its scroll offset reset to the top.
    pub fn open_menu(&mut self, menu: Menu) {
        self.menu_scroll = 0.0;
        self.menu = Some(menu);
    }

    pub fn active_repo(&self) -> Option<&str> {
        self.repo.as_deref()
    }

    fn ensure_git(&self) -> GitClient {
        GitClient::new(self.repo.clone().unwrap_or_default())
    }

    pub fn refresh_recent(&mut self) {
        self.recent_paths = settings::read_recent();
        self.recent.scroll = 0.0;
        if self.recent_sel.map(|i| i >= self.recent_paths.len()).unwrap_or(false) {
            self.recent_sel = None;
        }
    }

    // ------------------------------------------------------------ repo handling

    pub fn open_repo(&mut self, path: &str, cx: &mut Context<Self>, interactive: bool) {
        if interactive && (self.busy || self.console.running) {
            self.toast(
                "Wait for the current operation to finish before opening another repository",
                true,
                cx,
            );
            return;
        }
        let root = match git::resolve_root(path) {
            Some(r) => r,
            None => {
                if interactive {
                    self.modal = Some(Modal {
                        title: "Not a repository".into(),
                        message: format!(
                            "\"{path}\" is not inside a Git repository.\n\nInitialize a new repository here?"
                        ),
                        ok: "Initialize".into(),
                        cancel: Some("Cancel".into()),
                        danger: false,
                        details: None,
                        prompt: None,
                        pending: Some(Pending::InitRepo(path.to_string())),
                    });
                    cx.notify();
                }
                return;
            }
        };
        self.enter_repo(root, cx);
    }

    fn enter_repo(&mut self, root: String, cx: &mut Context<Self>) {
        self.repo = Some(root.clone());
        self.git = GitClient::new(root.clone());
        let remote = self.git.remote_url();
        self.protected_root = if policy::is_protected_repo(&root, &remote) {
            Some(root.clone())
        } else {
            None
        };
        self.ensure_echo_mod_hooks(cx);
        settings::add_recent(&root);
        self.refresh_recent();
        self.console.work_dir = root.clone();
        self.console.banner();
        self.head = None;
        self.status = None;
        self.status_text.clear();
        self.change_rows.clear();
        self.change_offsets.clear();
        self.changes.scroll = 0.0;
        self.changes.content_h = 0.0;
        self.changes.dragging = false;
        self.diff_key = None;
        self.diff_seq = self.diff_seq.wrapping_add(1);
        self.commit_diff_seq = self.commit_diff_seq.wrapping_add(1);
        self.sel_change = None;
        self.commits.clear();
        self.sel_commit = None;
        self.history.scroll = 0.0;
        self.history.content_h = 0.0;
        self.stashes.clear();
        self.sel_stash = None;
        self.stash.scroll = 0.0;
        self.diff = DocView::message("Select a changed file to view its diff.", c_muted());
        self.commit_diff = DocView::message("Select a commit to see its details.", c_muted());
        self.conflict_preview = None;
        self.split = -1.0;
        self.set_working(true, Some("Loading repository\u{2026}".into()), cx);
        self.refresh_after_action(cx);
        cx.notify();
    }

    /// Branch used by the ECHO-MOD safeguards. The rendered status is preferred
    /// so drawing a button or menu never starts a Git process.
    fn policy_branch(&self) -> Option<String> {
        match &self.status {
            Some(st) if !st.failed && !st.detached && !st.branch.is_empty() => {
                Some(st.branch.clone())
            }
            _ => None,
        }
    }

    /// `true` when `main` is checked out in the protected repository. Used for
    /// the disabled state of the Push and Commit buttons; an unknown branch
    /// fails closed so a control never starts a command the hooks would reject.
    pub fn protected_main_blocked(&self) -> bool {
        self.protected_root.is_some()
            && self.policy_branch().map(|b| b == "main").unwrap_or(true)
    }

    /// Same check before actually starting a Git process. The branch is read
    /// fresh so a Console `checkout` cannot leave a stale status behind.
    fn protected_main_now(&self) -> bool {
        self.protected_root.is_some() && self.git.current_branch() == "main"
    }

    /// Restore the tracked `.githooks` scripts and point this clone at them,
    /// mirroring `SETUP_HOOKS.bat`. Only ever touches the protected repository.
    fn ensure_echo_mod_hooks(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.protected_root.clone() else { return };
        let setup = policy::ensure_hooks(&root);
        if setup.failed {
            self.toast("ECHO-MOD: hooks are missing and could not be restored", true, cx);
        } else if setup.restored || setup.configured {
            self.toast("ECHO-MOD: Git hooks enabled", false, cx);
        }
    }

    pub fn init_repo(&mut self, path: &str, cx: &mut Context<Self>) {
        let client = GitClient::new(path);
        let r = client.run("init");
        if !r.ok() {
            self.show_error("Could not initialize", "Git could not initialize a repository here.", Some(r.text()), cx);
            return;
        }
        self.open_repo(path, cx, false);
    }

    pub fn show_error(&mut self, title: &str, message: &str, details: Option<String>, cx: &mut Context<Self>) {
        self.modal = Some(Modal {
            title: title.into(),
            message: message.into(),
            ok: "Close".into(),
            cancel: None,
            danger: false,
            details,
            prompt: None,
            pending: None,
        });
        cx.notify();
    }

    pub fn confirm(&mut self, title: &str, message: &str, ok: &str, danger: bool, pending: Pending, cx: &mut Context<Self>) {
        self.modal = Some(Modal {
            title: title.into(),
            message: message.into(),
            ok: ok.into(),
            cancel: Some("Cancel".into()),
            danger,
            details: None,
            prompt: None,
            pending: Some(pending),
        });
        cx.notify();
    }

    pub fn prompt(&mut self, title: &str, message: &str, initial: &str, pending: Pending, cx: &mut Context<Self>) {
        self.modal = Some(Modal {
            title: title.into(),
            message: message.into(),
            ok: "OK".into(),
            cancel: Some("Cancel".into()),
            danger: false,
            details: None,
            prompt: Some(TextEdit::with(initial)),
            pending: Some(pending),
        });
        self.focus = Focus::Prompt;
        cx.notify();
    }

    // ------------------------------------------------------------ data refresh

    pub fn refresh_all(&mut self, show_busy: bool, cx: &mut Context<Self>) {
        self.refresh_all_impl(show_busy, false, cx);
    }

    /// Refresh after a Git action or repository load finished. This also ends
    /// the busy state, but only for the operation that started the refresh: a
    /// newer operation has a newer epoch, and a stale snapshot is discarded by
    /// `refresh_seq`.
    pub(crate) fn refresh_after_action(&mut self, cx: &mut Context<Self>) {
        self.refresh_all_impl(false, true, cx);
    }

    fn refresh_all_impl(&mut self, show_busy: bool, release_busy: bool, cx: &mut Context<Self>) {
        let Some(root) = self.repo.clone() else { return };
        self.refresh_seq = self.refresh_seq.wrapping_add(1);
        let seq = self.refresh_seq;
        if show_busy {
            self.set_working(true, Some("Refreshing\u{2026}".into()), cx);
        }
        // Remember which operation owns the busy state. An older refresh must
        // not clear the spinner of a newer commit/push that started meanwhile.
        let busy_epoch = self.busy_epoch;
        let token_git = self.ensure_git();
        let known_head = self.head.clone();
        // Background refreshes are often triggered by focus changes where the
        // list contents did not actually change. Keep the reader's scroll
        // position instead of jumping back to the top.
        let keep_changes_scroll = (!show_busy).then_some(self.changes.scroll);
        let selected_stash = self
            .sel_stash
            .and_then(|i| self.stashes.get(i))
            .map(|s| s.hash.clone());
        // A manual refresh should also refresh relative commit dates even when
        // HEAD has not moved; background refreshes reuse the cached history.
        let force_history = show_busy;
        cx.spawn(async move |this, cx| {
            let (st, head, log, br, stash) = cx
                .background_executor()
                .spawn(async move {
                    // Resolve HEAD first, then run the read-only queries that
                    // follow it in parallel. History is skipped entirely when
                    // HEAD is unchanged, which is the common case after
                    // staging, unstaging and working-tree edits.
                    let head = token_git.head_hash();
                    // First load in an empty repo has no HEAD yet, so always
                    // take one history snapshot there.
                    let need_log =
                        force_history || known_head.is_none() || head != known_head;
                    std::thread::scope(|scope| {
                        let status = scope.spawn(|| token_git.get_status());
                        let branches = scope.spawn(|| token_git.get_branches());
                        let stash = scope.spawn(|| token_git.get_stashes());
                        let log = if need_log {
                            Some(scope.spawn(|| token_git.get_log(250)))
                        } else {
                            None
                        };
                        (
                            status.join().unwrap_or_default(),
                            head,
                            log.map(|handle| handle.join().unwrap_or_default()),
                            branches.join().unwrap_or_default(),
                            stash.join().unwrap_or_default(),
                        )
                    })
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                // A repo switch makes this snapshot stale; the refresh for the
                // new repo owns the busy state.
                if this.repo.as_deref() != Some(root.as_str()) {
                    return;
                }
                // A newer refresh replaced this one. Still release the busy
                // state if this refresh was the one responsible for it, so an
                // unrelated refresh cannot leave the spinner running forever.
                if this.refresh_seq != seq {
                    if (show_busy || release_busy)
                        && this.busy
                        && this.busy_epoch == busy_epoch
                    {
                        this.set_working(false, None, cx);
                    }
                    return;
                }
                let history_changed = log.is_some();
                let status_ok = !st.failed;
                if status_ok {
                    this.status = Some(st);
                    this.status_text = this.status_line();
                    this.populate_changes(show_busy, cx);
                    if let Some(scroll) = keep_changes_scroll {
                        this.changes.scroll = scroll;
                    }
                }
                this.head = head;
                if let Some(log) = log {
                    this.commits = log;
                }
                this.branches = br;
                this.stashes = stash;
                this.sel_stash = selected_stash
                    .and_then(|hash| this.stashes.iter().position(|s| s.hash == hash));
                if this.sel_stash.is_none() && !this.stashes.is_empty() {
                    this.sel_stash = Some(0);
                }
                if history_changed {
                    this.populate_history(cx);
                }
                if show_busy {
                    if status_ok {
                        this.toast("Up to date", false, cx);
                    } else {
                        this.toast("Could not read repository status", true, cx);
                    }
                }
                // Only the refresh that set the busy state (or the action that
                // owns it) may end it; a focus refresh never clears someone
                // else's spinner.
                if (show_busy || release_busy)
                    && this.busy
                    && this.busy_epoch == busy_epoch
                {
                    this.set_working(false, None, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn populate_changes(&mut self, force_diff: bool, cx: &mut Context<Self>) {
        // Build both sections from a single scan of the status entries. An
        // entry can be both staged and unstaged (partially staged file), so it
        // may legitimately appear in both lists, matching the old behaviour.
        let mut staged_rows: Vec<ChangeRow> = Vec::new();
        let mut unstaged_rows: Vec<ChangeRow> = Vec::new();
        if let Some(st) = &self.status {
            for c in &st.items {
                if c.staged() {
                    staged_rows.push(Self::change_row(c, true));
                }
                if c.unstaged() || c.untracked() {
                    unstaged_rows.push(Self::change_row(c, false));
                }
            }
        }
        let mut rows = Vec::with_capacity(staged_rows.len() + unstaged_rows.len() + 2);
        // Show the working-tree changes first. When a file is staged it moves
        // down into the Staged group instead of jumping over the unstaged rows.
        if !unstaged_rows.is_empty() {
            rows.push(ChangeRow::Header(format!(
                "Unstaged  \u{00b7}  {}",
                unstaged_rows.len()
            )));
            rows.extend(unstaged_rows);
        }
        if !staged_rows.is_empty() {
            rows.push(ChangeRow::Header(format!(
                "Staged  \u{00b7}  {}",
                staged_rows.len()
            )));
            rows.extend(staged_rows);
        }
        // Cache row offsets once per status update instead of walking the
        // whole change list on every scroll/repaint frame.
        let mut offsets = Vec::with_capacity(rows.len() + 1);
        let mut y = 0.0f32;
        for row in &rows {
            offsets.push(y);
            y += if row.is_header() {
                CHANGE_HEAD_H
            } else {
                CHANGE_ROW_H
            };
        }
        offsets.push(y);
        let old = self.sel_change.and_then(|i| self.change_rows.get(i)).and_then(|r| {
            match r {
                ChangeRow::Item { path, staged, .. } => Some((format!("i:{staged}:{path}"), path.clone())),
                ChangeRow::Header(_) => None,
            }
        });
        self.change_rows = rows;
        self.change_offsets = offsets;
        self.sel_change = old.and_then(|(uid, path)| {
            self.change_rows
                .iter()
                .position(|r| r.uid() == uid && !r.is_header())
                .or_else(|| {
                    // The file moved between the staged and unstaged groups
                    // after the action, so follow its path instead.
                    self.change_rows
                        .iter()
                        .position(|r| !r.is_header() && r.path().as_deref() == Some(path.as_str()))
                })
        });
        self.changes.scroll = 0.0;
        self.show_selected_diff(false, force_diff, cx);
    }

    fn change_row(c: &ChangeItem, staged: bool) -> ChangeRow {
        let mut code = if staged {
            c.x
        } else if c.untracked() {
            '?'
        } else {
            c.y
        };
        if code == '.' || code == ' ' {
            code = 'M';
        }
        if c.conflicted() {
            code = 'U';
        }
        let (name, dir) = match c.path.rfind('/') {
            Some(i) => (c.path[i + 1..].to_string(), c.path[..i].to_string()),
            None => (c.path.clone(), String::new()),
        };
        let mut name = name;
        if !c.orig_path.is_empty() {
            let on = c.orig_path.rsplit('/').next().unwrap_or(&c.orig_path);
            name = format!("{on} \u{2192} {name}");
        }
        ChangeRow::Item {
            path: c.path.clone(),
            name,
            dir,
            badge: code,
            color: badge_color(code),
            staged,
            orig: c.orig_path.clone(),
            untracked: c.untracked(),
            conflicted: c.conflicted(),
        }
    }

    pub fn populate_history(&mut self, cx: &mut Context<Self>) {
        self.history.scroll = 0.0;
        if self.commits.is_empty() {
            self.sel_commit = None;
            self.commit_diff_seq = self.commit_diff_seq.wrapping_add(1);
            self.commit_diff.set_message("No commits yet.", c_muted());
            return;
        }
        let idx = match self.sel_commit {
            Some(i) if i < self.commits.len() => i,
            _ => {
                self.sel_commit = Some(0);
                0
            }
        };
        // History changed (new HEAD or a different repository), so the cached
        // diff may belong to a different commit than the highlighted row.
        self.show_commit_diff(idx, false, false, cx);
    }

    // ------------------------------------------------------------ selection / diffs

    pub fn show_selected_diff(&mut self, switch_tab: bool, force: bool, cx: &mut Context<Self>) {
        let Some(idx) = self.sel_change else {
            self.diff_key = None;
            self.diff_seq = self.diff_seq.wrapping_add(1);
            self.diff = DocView::message("Select a changed file on the left to see its diff here.", c_muted());
            return;
        };
        let Some(row) = self.change_rows.get(idx).cloned() else {
            self.diff_seq = self.diff_seq.wrapping_add(1);
            return;
        };
        let ChangeRow::Item { path, staged, untracked, conflicted, .. } = row else {
            self.diff_seq = self.diff_seq.wrapping_add(1);
            return;
        };
        if switch_tab && self.tab != 0 {
            self.tab = 0;
        }
        // A background refresh only needs to re-run the diff when the file or
        // its staged/untracked/conflict state changed. Explicit refreshes and
        // selection changes still force it.
        let key = (path.clone(), staged, untracked, conflicted);
        if !force && self.diff_key.as_ref() == Some(&key) {
            return;
        }
        self.diff_key = Some(key);
        self.diff_seq = self.diff_seq.wrapping_add(1);
        let diff_seq = self.diff_seq;
        let Some(root) = self.repo.clone() else { return };
        let repo_token = self.repo.clone();
        let git = self.ensure_git();
        let path2 = path.clone();
        cx.spawn(async move |this, cx| {
            let prepared = cx
                .background_executor()
                .spawn(async move {
                    if conflicted {
                        let full = std::path::Path::new(&root).join(path2.replace('/', "\\"));
                        PreparedChange::Conflict(
                            std::fs::read_to_string(full).unwrap_or_default(),
                        )
                    } else {
                        let text = if staged {
                            git.diff_cached(&path2)
                        } else if untracked {
                            git.diff_untracked(&path2)
                        } else {
                            git.diff_worktree(&path2)
                        };
                        let lines = if text.trim().is_empty() {
                            Vec::new()
                        } else {
                            parse_diff_lines(&text)
                        };
                        PreparedChange::Diff(lines)
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                // A slow diff must not land in a different repository, on a
                // different selection at the same index, or after a newer diff
                // request was issued for the same file.
                if this.repo != repo_token
                    || this.sel_change != Some(idx)
                    || this.diff_seq != diff_seq
                {
                    return;
                }
                match prepared {
                    PreparedChange::Conflict(text) => {
                        if conflict::looks_binary(&text) {
                            this.diff.set_message("Binary file conflict - use Resolve conflict to pick a version.", c_muted());
                        } else {
                            this.diff.set_conflict_preview(&text);
                        }
                    }
                    PreparedChange::Diff(lines) if lines.is_empty() => {
                        this.diff.set_message("No changes to show.", c_muted());
                    }
                    PreparedChange::Diff(lines) => this.diff.set_lines(lines),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn show_commit_diff(&mut self, idx: usize, _force: bool, _switch: bool, cx: &mut Context<Self>) {
        let Some(c) = self.commits.get(idx).cloned() else {
            self.commit_diff_seq = self.commit_diff_seq.wrapping_add(1);
            return;
        };
        self.commit_diff_seq = self.commit_diff_seq.wrapping_add(1);
        let diff_seq = self.commit_diff_seq;
        let repo_token = self.repo.clone();
        let git = self.ensure_git();
        let hash = c.hash.clone();
        cx.spawn(async move |this, cx| {
            let lines = cx
                .background_executor()
                .spawn(async move {
                    let text = git.show_commit(&hash);
                    if text.trim().is_empty() {
                        None
                    } else {
                        Some(parse_diff_lines(&text))
                    }
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.repo != repo_token
                    || this.sel_commit != Some(idx)
                    || this.commit_diff_seq != diff_seq
                {
                    return;
                }
                match lines {
                    Some(lines) => this.commit_diff.set_lines(lines),
                    None => this.commit_diff.set_message("No changes to show.", c_muted()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    // ------------------------------------------------------------ git actions

    pub(crate) fn run_git_action(&mut self, args: String, ok_message: Option<String>, cx: &mut Context<Self>) {
        let Some(root) = self.repo.clone() else { return };
        if self.busy {
            return;
        }
        if self.console.running {
            self.toast("A console command is already running", true, cx);
            return;
        }
        self.console.echo_git(&args);
        self.set_working(true, Some("Running git\u{2026}".into()), cx);
        let git = GitClient::new(root);
        let args2 = args.clone();
        let args3 = args.clone();
        cx.spawn(async move |this, cx| {
            let r = cx.background_executor().spawn(async move { git.run(&args2) }).await;
            let _ = this.update(cx, |this, cx| {
                if !r.ok() {
                    this.console.note(&r.text(), true);
                    let first = args3.split(' ').next().unwrap_or(&args).to_string();
                    this.show_error("Git error", &format!("git {first} failed."), Some(r.text()), cx);
                } else if let Some(m) = ok_message {
                    this.toast(m, false, cx);
                }
                this.refresh_after_action(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn stage_selected(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.sel_change else { return };
        let Some(row) = self.change_rows.get(idx) else { return };
        if row.staged() || row.is_header() {
            return;
        }
        let path = row.path().unwrap_or("").to_string();
        self.run_git_action(format!("add -A -- {}", git::quote(&path)), Some("Staged".into()), cx);
    }

    pub fn unstage_selected(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.sel_change else { return };
        let Some(row) = self.change_rows.get(idx).cloned() else { return };
        if !row.staged() {
            return;
        }
        if self.busy || self.console.running {
            return;
        }
        let path = row.path().unwrap_or("").to_string();
        let Some(root) = self.repo.clone() else { return };
        self.console.echo_git(&format!("reset -q HEAD -- {}", git::quote(&path)));
        self.set_working(true, Some("Unstaging\u{2026}".into()), cx);
        let git = GitClient::new(root);
        cx.spawn(async move |this, cx| {
            let r = cx.background_executor().spawn(async move { git.unstage(&path) }).await;
            let _ = this.update(cx, |this, cx| {
                if !r.ok() {
                    this.console.note(&r.text(), true);
                    this.show_error("Git error", "Could not unstage this file.", Some(r.text()), cx);
                }
                this.refresh_after_action(cx);
            });
        })
        .detach();
    }

    pub fn stage_all(&mut self, cx: &mut Context<Self>) {
        let nothing = self.status.as_ref().map(|s| s.items.is_empty()).unwrap_or(true);
        if nothing {
            self.toast("Nothing to stage", false, cx);
            return;
        }
        self.run_git_action("add -A".into(), Some("Staged all changes".into()), cx);
    }

    pub fn discard_selected(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.sel_change else { return };
        let Some(row) = self.change_rows.get(idx).cloned() else { return };
        if row.staged() {
            return;
        }
        let ChangeRow::Item { path, untracked, .. } = row else { return };
        let what = if untracked { "Delete the untracked file" } else { "Discard all changes in" };
        let title = if untracked { "Delete file" } else { "Discard changes" };
        let ok = if untracked { "Delete" } else { "Discard" };
        let item = ChangeItem {
            path: path.clone(),
            orig_path: String::new(),
            x: if untracked { '?' } else { '.' },
            y: if untracked { '?' } else { 'M' },
        };
        self.confirm(
            title,
            &format!("{what} \"{path}\"?\n\nThis cannot be undone."),
            ok,
            true,
            Pending::Discard(item),
            cx,
        );
    }

    pub fn do_discard(&mut self, item: ChangeItem, cx: &mut Context<Self>) {
        if self.busy || self.console.running {
            return;
        }
        let Some(root) = self.repo.clone() else { return };
        self.console.echo_git(&format!(
            "{}{}",
            if item.untracked() { "delete " } else { "checkout -- " },
            git::quote(&item.path)
        ));
        self.set_working(true, Some("Discarding\u{2026}".into()), cx);
        let git = GitClient::new(root);
        let untracked = item.untracked();
        cx.spawn(async move |this, cx| {
            let r = cx.background_executor().spawn(async move { git.discard(&item) }).await;
            let _ = this.update(cx, |this, cx| {
                if !r.ok() {
                    this.console.note(&r.text(), true);
                    this.show_error("Could not discard", "The file could not be restored.", Some(r.text()), cx);
                } else {
                    this.toast(if untracked { "File deleted" } else { "Changes discarded" }, false, cx);
                }
                this.refresh_after_action(cx);
            });
        })
        .detach();
    }

    pub fn commit(&mut self, cx: &mut Context<Self>) {
        if self.repo.is_none() || self.busy || self.console.running {
            return;
        }
        if self.protected_main_now() {
            self.toast(policy::COMMIT_BLOCK, true, cx);
            return;
        }
        let msg = self.commit_edit.text.trim().to_string();
        let amend = self.amend;
        if msg.is_empty() && !amend {
            self.toast("Write a commit message first", true, cx);
            self.focus = Focus::Commit;
            return;
        }
        if !amend && self.status.as_ref().map(|s| s.staged_count()).unwrap_or(0) == 0 {
            self.toast("Stage some changes first", true, cx);
            return;
        }
        let args = if amend {
            if msg.is_empty() { "commit --amend --no-edit".to_string() } else { "commit --amend -F -".to_string() }
        } else {
            "commit -F -".to_string()
        };
        let stdin = if msg.is_empty() { None } else { Some(format!("{msg}\n")) };
        let Some(root) = self.repo.clone() else { return };
        self.console.echo_git(&args);
        self.set_working(true, Some("Committing\u{2026}".into()), cx);
        let git = GitClient::new(root);
        cx.spawn(async move |this, cx| {
            let r = cx
                .background_executor()
                .spawn(async move { git.run_full(&args, 120_000, stdin.as_deref()) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if !r.ok() {
                    this.set_working(false, None, cx);
                    this.console.note(&r.text(), true);
                    let text = r.text();
                    if text.to_lowercase().contains("nothing to commit") {
                        this.toast("Nothing staged to commit", true, cx);
                        return;
                    }
                    this.show_error("Commit failed", "Git could not create the commit.", Some(text), cx);
                    return;
                }
                this.commit_edit.clear();
                this.amend = false;
                this.focus = Focus::None;
                this.toast("Commit created", false, cx);
                this.refresh_after_action(cx);
            });
        })
        .detach();
    }

    pub fn checkout(&mut self, branch: &str, cx: &mut Context<Self>) {
        if self.status.as_ref().map(|s| s.branch.as_str()) == Some(branch) {
            return;
        }
        self.run_git_action(format!("checkout {}", git::quote(branch)), Some(format!("Switched to {branch}")), cx);
    }

    pub fn new_branch(&mut self, cx: &mut Context<Self>) {
        self.modal = Some(Modal {
            title: "New branch".into(),
            message: "Create a new branch from the current HEAD.\nName it without spaces:".into(),
            ok: "OK".into(),
            cancel: Some("Cancel".into()),
            danger: false,
            details: None,
            prompt: Some(TextEdit::default()),
            pending: Some(Pending::None),
        });
        self.modal_prompt_is_branch = true;
        self.focus = Focus::Prompt;
        cx.notify();
    }

    pub fn show_branch_menu_at(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        let cur = self.status.as_ref().map(|s| s.branch.clone()).unwrap_or_default();
        let mut menu = Menu::new(x, y)
            .item("New branch\u{2026}", MenuAction::NewBranch)
            .item("Branch inspector\u{2026}", MenuAction::BranchInspector)
            .item("Fetch all", MenuAction::Fetch)
            .separator();
        for b in &self.branches {
            if *b == cur {
                menu = menu.checked(b.clone(), MenuAction::Checkout(b.clone()));
            } else {
                menu = menu.item(b.clone(), MenuAction::Checkout(b.clone()));
            }
        }
        if self.branches.is_empty() {
            menu = menu.item("(no branches)", MenuAction::None);
        }
        menu.width = 260.0;
        self.open_menu(menu);
        cx.notify();
    }

    pub fn show_open_menu_at(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        let menu = Menu::new(x, y)
            .item("Open repository\u{2026}", MenuAction::OpenRepo)
            .item("Clone repository\u{2026}", MenuAction::CloneRepo);
        self.open_menu(menu);
        cx.notify();
    }

    pub fn prompt_clone(&mut self, cx: &mut Context<Self>) {
        self.prompt(
            "Clone repository",
            "Paste the repository URL (HTTPS or SSH). You will choose a destination folder next.",
            "",
            Pending::CloneRepo,
            cx,
        );
    }

    pub fn choose_clone_destination(&mut self, url: &str, cx: &mut Context<Self>) {
        let url = url.trim();
        if url.is_empty() {
            self.show_error(
                "Clone repository",
                "Enter a repository URL before choosing a destination.",
                None,
                cx,
            );
            return;
        }
        let start = self
            .repo
            .clone()
            .or_else(|| std::env::var("USERPROFILE").ok())
            .unwrap_or_default();
        let Some(parent) = rfd::FileDialog::new()
            .set_title("Choose where to clone")
            .set_directory(start)
            .pick_folder()
        else {
            return;
        };
        let target = parent.join(clone_folder_name(url));
        if target.exists() {
            self.show_error(
                "Folder already exists",
                &format!(
                    "\"{}\" already exists. Choose a different parent folder.",
                    target.display()
                ),
                None,
                cx,
            );
            return;
        }
        self.clone_repo(url.to_string(), target, cx);
    }

    fn clone_repo(&mut self, url: String, target: std::path::PathBuf, cx: &mut Context<Self>) {
        if self.busy || self.console.running {
            self.toast("Another operation is already running", true, cx);
            return;
        }
        let Some(parent) = target.parent() else { return };
        let parent = parent.to_string_lossy().into_owned();
        let target = target.to_string_lossy().into_owned();
        self.tab = 2;
        self.focus = Focus::Console;
        self.console.work_dir = parent;
        self.console_open_after = None;
        let args = vec![
            "clone".to_string(),
            "--progress".to_string(),
            "--".to_string(),
            url,
            target.clone(),
        ];
        let display = format!("git {}", display_git_args(&args));
        self.echo_console_command(&display);
        self.set_working(true, Some("Cloning repository\u{2026}".into()), cx);
        let (rx, pid) = console::spawn_git(&args, &self.console.work_dir, self.console.stdin.clone());
        self.attach_console(rx, pid, Some(format!("Cloned into {target}")), cx);
        self.console_open_after = Some(target);
        cx.notify();
    }

    pub fn confirm_merge_branch(&mut self, branch: String, cx: &mut Context<Self>) {
        let current = self
            .status
            .as_ref()
            .map(|s| s.branch.clone())
            .unwrap_or_default();
        if current.is_empty() || current == branch {
            self.toast("Switch to a branch before merging", true, cx);
            return;
        }
        self.confirm(
            "Merge branch",
            &format!("Merge \"{branch}\" into the current branch \"{current}\"?"),
            "Merge",
            false,
            Pending::MergeBranch(branch),
            cx,
        );
    }

    pub fn prompt_rename_branch(&mut self, branch: String, cx: &mut Context<Self>) {
        if branch.is_empty() {
            return;
        }
        let message = format!("New name for \"{branch}\":");
        let initial = branch.clone();
        self.prompt(
            "Rename branch",
            &message,
            &initial,
            Pending::RenameBranch(branch),
            cx,
        );
    }

    pub fn confirm_delete_branch(&mut self, branch: String, cx: &mut Context<Self>) {
        let current = self
            .status
            .as_ref()
            .map(|s| s.branch.clone())
            .unwrap_or_default();
        if current == branch {
            self.toast("Cannot delete the current branch", true, cx);
            return;
        }
        self.confirm(
            "Delete branch",
            &format!(
                "Delete the local branch \"{branch}\"?\n\nGit only allows this when the branch is fully merged."
            ),
            "Delete",
            true,
            Pending::DeleteBranch(branch),
            cx,
        );
    }

    pub fn prompt_stash_save(&mut self, cx: &mut Context<Self>) {
        if self
            .status
            .as_ref()
            .map(|s| s.items.is_empty())
            .unwrap_or(true)
        {
            self.toast("No changes to stash", true, cx);
            return;
        }
        self.prompt(
            "Stash changes",
            "Add a note for this stash (optional):",
            "",
            Pending::StashSave,
            cx,
        );
    }

    pub fn do_stash_save(&mut self, note: &str, cx: &mut Context<Self>) {
        let note = note.trim();
        let cmd = if note.is_empty() {
            "stash push --include-untracked".to_string()
        } else {
            format!("stash push --include-untracked -m {}", git::quote(note))
        };
        self.run_git_action(cmd, Some("Changes stashed".into()), cx);
    }

    pub fn show_stash_menu_at(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        let Some(stash) = self.sel_stash.and_then(|i| self.stashes.get(i)).cloned() else {
            return;
        };
        // Actions are keyed by the stash commit hash: `stash@{N}` is a moving
        // label and can point at a different entry after any stash changes.
        let key = if stash.hash.is_empty() {
            stash.selector.clone()
        } else {
            stash.hash.clone()
        };
        let menu = Menu::new(x, y)
            .item("Apply stash", MenuAction::StashApply(key.clone()))
            .item("Pop stash", MenuAction::StashPop(key.clone()))
            .item("Drop stash\u{2026}", MenuAction::StashDrop(key))
            .separator()
            .item("Copy stash name", MenuAction::CopyText(stash.selector));
        self.open_menu(menu);
        cx.notify();
    }

    /// Find the current `stash@{N}` selector for a stash commit hash, falling
    /// back to the hash itself when the entry is no longer in the list.
    pub(crate) fn stash_selector(&self, key: &str) -> String {
        self.stashes
            .iter()
            .find(|s| s.hash == key)
            .map(|s| s.selector.clone())
            .unwrap_or_else(|| key.to_string())
    }

    pub fn confirm_drop_stash(&mut self, key: String, cx: &mut Context<Self>) {
        let selector = self.stash_selector(&key);
        self.confirm(
            "Drop stash",
            &format!("Drop \"{selector}\"? This cannot be undone."),
            "Drop",
            true,
            Pending::DropStash(key),
            cx,
        );
    }

    pub fn run_console_command(&mut self, cmd: String, ok_text: Option<String>, cx: &mut Context<Self>) {
        if self.repo.is_none() || self.busy {
            return;
        }
        if self.console.running {
            self.toast("A console command is already running", true, cx);
            return;
        }
        self.tab = 2;
        self.focus = Focus::Console;
        self.start_console(cmd, ok_text, cx);
    }

    /// Run a `git` command directly (without `cmd.exe`) and stream it into the
    /// console. Used for commands that embed user data such as remotes and
    /// branch names, so shell quoting and `%VAR%` expansion cannot alter them.
    pub fn run_console_git(&mut self, args: Vec<String>, ok_text: Option<String>, cx: &mut Context<Self>) {
        if self.repo.is_none() || self.busy {
            return;
        }
        if self.console.running {
            self.toast("A console command is already running", true, cx);
            return;
        }
        if self.protected_root.is_some() {
            let branch = self.git.current_branch();
            let blocked = match args.first().map(|s| s.as_str()) {
                Some("commit") if branch == "main" => Some(policy::COMMIT_BLOCK),
                Some("push") if policy::push_reaches_main(&args[1..], &branch) => {
                    Some(policy::PUSH_BLOCK)
                }
                _ => None,
            };
            if let Some(reason) = blocked {
                self.toast(reason, true, cx);
                return;
            }
        }
        self.tab = 2;
        self.focus = Focus::Console;
        let display = format!("git {}", display_git_args(&args));
        self.echo_console_command(&display);
        self.set_working(true, Some("Running\u{2026}".into()), cx);
        // `git` must run in the open repository even if the Console was
        // pointed at another folder with `cd`, like the rest of the UI.
        let work_dir = self
            .repo
            .clone()
            .unwrap_or_else(|| self.console.work_dir.clone());
        let (rx, pid) = console::spawn_git(&args, &work_dir, self.console.stdin.clone());
        self.attach_console(rx, pid, ok_text, cx);
    }

    pub fn start_console(&mut self, cmd: String, ok_text: Option<String>, cx: &mut Context<Self>) {
        self.start_console_impl(cmd, ok_text, None, cx);
    }

    fn start_console_impl(
        &mut self,
        cmd: String,
        ok_text: Option<String>,
        busy_text: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let cmd = cmd.trim().to_string();
        if cmd.is_empty() {
            return;
        }
        self.console.suggestions.clear();
        if self.console.running {
            self.console.write_line("A command is already running \u{2014} press Stop first.", c_yellow());
            return;
        }
        if cmd.eq_ignore_ascii_case("clear") || cmd.eq_ignore_ascii_case("cls") {
            self.console.clear();
            cx.notify();
            return;
        }
        if cmd.eq_ignore_ascii_case("cd") {
            let wd = self.console.work_dir.clone();
            self.console.write_line(&wd, c_muted());
            cx.notify();
            return;
        }
        if let Some(rest) = cd_argument(&cmd) {
            let dir = rest.trim().trim_matches('"');
            let base = if std::path::Path::new(dir).is_absolute() {
                std::path::PathBuf::from(dir)
            } else {
                std::path::Path::new(&self.console.work_dir).join(dir)
            };
            match std::fs::canonicalize(&base) {
                Ok(p) if p.is_dir() => {
                    let s = p.to_string_lossy().into_owned();
                    let s = s.trim_start_matches("\\\\?\\").to_string();
                    self.console.work_dir = s.clone();
                    self.console.write_line(&s, c_muted());
                }
                _ => self.console.write_line(&format!("Not a directory: {dir}"), c_red()),
            }
            cx.notify();
            return;
        }

        // A manual command must not overlap a Git action started from the UI.
        if self.busy {
            self.console.write_line(
                "Another Git operation is running \u{2014} wait for it to finish.",
                c_yellow(),
            );
            cx.notify();
            return;
        }

        // Mirror the repository's own pre-commit/pre-push hooks for typed
        // commands. `git -C ...` is left to the hooks of the target repository.
        if let Some(root) = self.protected_root.clone() {
            if policy::path_is_inside(&self.console.work_dir, &root) {
                let branch = self.git.current_branch();
                if let Some(reason) = policy::blocked_command(&cmd, &branch) {
                    self.console.add_history(&console::redact_command(&cmd));
                    self.console.write_line(reason, c_red());
                    self.console.scroll = f32::MAX;
                    self.console.follow_tail = true;
                    cx.notify();
                    return;
                }
            }
        }

        self.echo_console_command(&cmd);
        self.set_working(
            true,
            Some(busy_text.unwrap_or("Running\u{2026}").to_string()),
            cx,
        );
        let (rx, pid) = console::spawn_command(&cmd, &self.console.work_dir, self.console.stdin.clone());
        self.attach_console(rx, pid, ok_text, cx);
    }

    fn echo_console_command(&mut self, cmd: &str) {
        let shown = console::redact_command(cmd);
        self.console.add_history(&shown);
        self.console.write("> ", c_accent());
        self.console.write(&shown, c_text());
        self.console.new_line();
        self.console.scroll = f32::MAX;
        self.console.follow_tail = true;
    }

    fn attach_console(
        &mut self,
        rx: mpsc::Receiver<ConsoleEvent>,
        pid: u32,
        ok_text: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.console.running = true;
        self.console.pid = Some(pid);
        self.console_started = Some(Instant::now());
        self.console_finished_toast = ok_text;
        self.console.error_tail = None;
        self.console.scroll = f32::MAX;
        self.console.follow_tail = true;

        cx.spawn(async move |this, cx| {
            let mut done = false;
            while !done {
                let mut events = Vec::new();
                let mut terminal = false;
                let mut disconnected = false;
                loop {
                    match rx.try_recv() {
                        Ok(ev) => {
                            let finished = matches!(
                                ev,
                                ConsoleEvent::Finished(_) | ConsoleEvent::Failed(_)
                            );
                            events.push(ev);
                            if finished {
                                terminal = true;
                                break;
                            }
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            disconnected = true;
                            break;
                        }
                    }
                }
                if !events.is_empty() {
                    let _ = this.update(cx, |this, cx| {
                        for ev in events {
                            match ev {
                                ConsoleEvent::Chunk(bytes, is_err) => {
                                    this.console.apply_bytes(&bytes, is_err)
                                }
                                ConsoleEvent::StdoutDone => {}
                                ConsoleEvent::Finished(code) => {
                                    this.finish_console(code, cx);
                                }
                                ConsoleEvent::Failed(e) => {
                                    this.console.write_line(&e, c_red());
                                    this.finish_console(-1, cx);
                                }
                            }
                        }
                        cx.notify();
                    });
                }
                if !terminal && disconnected {
                    // The sender vanished without a Finished/Failed event.
                    // Release the console instead of leaving it stuck as running.
                    let _ = this.update(cx, |this, cx| {
                        if this.console.running {
                            this.finish_console(-1, cx);
                            cx.notify();
                        }
                    });
                    done = true;
                } else if terminal {
                    // Finished/Failed is terminal; any late chunks from a
                    // detached child are dropped with the receiver.
                    done = true;
                }
                if done {
                    break;
                }
                cx.background_executor().timer(Duration::from_millis(30)).await;
            }
        })
        .detach();
        cx.notify();
    }

    fn finish_console(&mut self, code: i32, cx: &mut Context<Self>) {
        if !self.console.running {
            return;
        }
        self.console.running = false;
        self.console.pid = None;
        match self.console.stdin.lock() {
            Ok(mut slot) => *slot = None,
            Err(poisoned) => *poisoned.into_inner() = None,
        }
        self.console.finish_stream();
        if !self.console.lines.last().map(|l| l.runs.is_empty()).unwrap_or(true) {
            self.console.new_line();
        }
        let secs = self.console_started.map(|s| s.elapsed().as_secs_f64()).unwrap_or(0.0);
        if code != 0 {
            self.console.write_line(&format!("\u{2716} exit {code}   ({secs:.1}s)"), c_red());
        } else {
            self.console.write_line(&format!("\u{2713} done   ({secs:.1}s)"), c_done_green());
        }
        self.console.scroll = f32::MAX;
        self.console.follow_tail = true;
        if code == 0 {
            if let Some(ok) = self.console_finished_toast.clone() {
                self.toast(ok, false, cx);
            }
        }
        self.console_finished_toast = None;
        if let Some(target) = self.console_open_after.take() {
            if code == 0 && git::resolve_root(&target).is_some() {
                self.tab = 0;
                self.focus = Focus::None;
                self.open_repo(&target, cx, false);
            } else {
                self.set_working(false, None, cx);
            }
        } else if self.repo.is_some() {
            // Keep the loading indicator alive through the follow-up refresh;
            // refresh_after_action clears it when the new snapshot lands.
            self.refresh_after_action(cx);
        } else {
            self.set_working(false, None, cx);
        }
        cx.notify();
    }

    pub fn stop_console(&mut self, cx: &mut Context<Self>) {
        if let Some(pid) = self.console.pid {
            console::kill_tree(pid);
            self.console.note("Stopped by user.", true);
            cx.notify();
        }
    }

    pub fn copy_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
        }
        self.toast("Copied to clipboard", false, cx);
    }

    pub fn open_selected_file(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.sel_change else { return };
        let Some(row) = self.change_rows.get(idx) else { return };
        let Some(path) = row.path() else { return };
        let full = std::path::Path::new(self.repo.as_deref().unwrap_or("")).join(path);
        if !full.is_file() {
            self.toast("File does not exist on disk", true, cx);
            return;
        }
        // Ask the shell to open the file with its default application. Going
        // through `cmd /c start` would let `&`, `%` and `^` in the file name
        // be interpreted as shell syntax.
        let _ = std::process::Command::new("explorer.exe").arg(&full).spawn();
    }

    pub fn reveal(&mut self, path: &str, cx: &mut Context<Self>) {
        let full = if std::path::Path::new(path).is_absolute() {
            std::path::PathBuf::from(path)
        } else {
            std::path::Path::new(self.repo.as_deref().unwrap_or("")).join(path)
        };
        let mut cmd = std::process::Command::new("explorer.exe");
        if full.is_file() {
            cmd.arg(format!("/select,\"{}\"", full.to_string_lossy()));
        } else {
            if let Some(parent) = full.parent() {
                cmd.arg(parent);
            }
        }
        let _ = cmd.spawn();
        let _ = cx;
    }

    pub fn resolve_selected(&mut self, cx: &mut Context<Self>) {
        let Some(idx) = self.sel_change else { return };
        let Some(row) = self.change_rows.get(idx).cloned() else { return };
        if !row.conflicted() {
            return;
        }
        let path = row.path().unwrap_or("").to_string();
        self.open_resolver(path, cx);
    }

    // ------------------------------------------------------------ modal actions

    pub fn submit_modal(&mut self, cx: &mut Context<Self>) {
        let Some(mut modal) = self.modal.take() else { return };
        if self.modal_prompt_is_branch {
            self.modal_prompt_is_branch = false;
            let Some(edit) = modal.prompt.as_ref() else { return };
            let name = edit.text.trim().to_string();
            if name.is_empty() {
                self.focus = Focus::None;
                cx.notify();
                return;
            }
            if name.contains(' ') {
                self.focus = Focus::None;
                self.show_error("Invalid name", "Branch names cannot contain spaces.", None, cx);
                return;
            }
            self.focus = Focus::None;
            self.run_git_action(
                format!("checkout -b {}", git::quote(&name)),
                Some(format!("Created branch {name}")),
                cx,
            );
            return;
        }
        let prompt_text = modal
            .prompt
            .as_ref()
            .map(|edit| edit.text.trim().to_string())
            .unwrap_or_default();
        if modal.prompt.is_some() {
            self.focus = Focus::None;
        }
        match modal.pending {
            Some(Pending::InitRepo(path)) => {
                self.init_repo(&path, cx);
            }
            Some(Pending::CloneRepo) => {
                self.choose_clone_destination(&prompt_text, cx);
            }
            Some(Pending::MergeBranch(branch)) => {
                self.run_git_action(
                    format!("merge {}", git::quote(&branch)),
                    Some(format!("Merged {branch}")),
                    cx,
                );
            }
            Some(Pending::RenameBranch(old)) => {
                let name = prompt_text;
                if name.is_empty() || name == old {
                    return;
                }
                if name.contains(' ') {
                    self.show_error("Invalid name", "Branch names cannot contain spaces.", None, cx);
                    return;
                }
                self.run_git_action(
                    format!("branch -m {} {}", git::quote(&old), git::quote(&name)),
                    Some(format!("Renamed {old} to {name}")),
                    cx,
                );
            }
            Some(Pending::DeleteBranch(branch)) => {
                self.run_git_action(
                    format!("branch -d {}", git::quote(&branch)),
                    Some(format!("Deleted {branch}")),
                    cx,
                );
            }
            Some(Pending::StashSave) => {
                self.do_stash_save(&prompt_text, cx);
            }
            Some(Pending::DropStash(key)) => {
                let selector = self.stash_selector(&key);
                self.run_git_action(
                    format!("stash drop {}", git::quote(&selector)),
                    Some("Stash dropped".into()),
                    cx,
                );
            }
            Some(Pending::Discard(item)) => {
                self.do_discard(item, cx);
            }
            Some(Pending::KeepDeleted(path)) => {
                if self.busy || self.console.running {
                    return;
                }
                let git = self.ensure_git();
                let p = path.clone();
                self.set_working(true, Some("Removing\u{2026}".into()), cx);
                cx.spawn(async move |this, cx| {
                    let r = cx.background_executor().spawn(async move { git.remove_path(&p) }).await;
                    let _ = this.update(cx, |this, cx| {
                        if !r.ok() {
                            this.show_error("Could not delete", "git rm failed.", Some(r.text()), cx);
                            this.set_working(false, None, cx);
                        } else {
                            this.toast(format!("Conflict resolved: {path}"), false, cx);
                            this.refresh_after_action(cx);
                        }
                    });
                })
                .detach();
            }
            Some(Pending::RestoreOriginal) => {
                let _ = cx;
            }
            Some(Pending::Quit) => {
                self.quit = true;
                cx.quit();
            }
            Some(Pending::None) | None => {}
        }
        cx.notify();
    }

    pub fn cancel_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        self.modal_prompt_is_branch = false;
        if self.focus == Focus::Prompt {
            self.focus = Focus::None;
        }
        cx.notify();
    }

    pub fn dismiss_update_popup(&mut self, cx: &mut Context<Self>) {
        self.update_popup = false;
        cx.notify();
    }

    // ------------------------------------------------------------ keys

    pub fn handle_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let ks = &event.keystroke;
        let ctrl = ks.modifiers.control;
        let key = ks.key.as_str();

        if self.update_popup {
            if key == "escape" && matches!(update::status(), UpdateStatus::Error(_)) {
                self.dismiss_update_popup(cx);
            }
            return true;
        }

        if key == "escape" {
            if self.menu.take().is_some() {
                cx.notify();
                return true;
            }
            if self.modal.is_some() {
                self.cancel_modal(cx);
                return true;
            }
        }

        if let Some(modal) = self.modal.as_mut() {
            if let Some(prompt) = modal.prompt.as_mut() {
                if key == "enter" {
                    self.submit_modal(cx);
                    return true;
                }
                Self::edit_key(prompt, ks, cx);
                cx.notify();
                return true;
            }
            if key == "enter" {
                self.submit_modal(cx);
                return true;
            }
            if key == "escape" {
                self.cancel_modal(cx);
                return true;
            }
            return true;
        }

        if ctrl {
            match key {
                "," | "comma" | ";" => {
                    self.open_settings(cx);
                    return true;
                }
                "o" => {
                    self.open_repo_dialog(cx);
                    return true;
                }
                "1" => {
                    self.tab = 0;
                    self.focus = Focus::None;
                    cx.notify();
                    return true;
                }
                "2" => {
                    self.tab = 1;
                    self.focus = Focus::None;
                    if self.sel_commit.is_none() && !self.commits.is_empty() {
                        self.sel_commit = Some(0);
                        self.show_commit_diff(0, false, false, cx);
                    }
                    cx.notify();
                    return true;
                }
                "3" => {
                    self.tab = 2;
                    self.focus = Focus::Console;
                    self.update_suggestions();
                    cx.notify();
                    return true;
                }
                "4" => {
                    self.tab = 3;
                    self.focus = Focus::None;
                    cx.notify();
                    return true;
                }
                "l" => {
                    self.tab = 2;
                    self.focus = Focus::Console;
                    cx.notify();
                    return true;
                }
                "enter" => {
                    self.commit(cx);
                    return true;
                }
                "f" if self.focus == Focus::None => return false,
                _ => {}
            }
        }
        match key {
            "f1" => {
                self.open_help(cx);
                return true;
            }
            "f5" => {
                if self.repo.is_some() && !self.busy && !self.console.running {
                    self.refresh_all(true, cx);
                }
                return true;
            }
            _ => {}
        }

        match self.focus {
            Focus::Commit => {
                if key == "enter" && ctrl {
                    self.commit(cx);
                    return true;
                }
                if key == "enter" && !event.keystroke.modifiers.shift {
                    // Ctrl+Enter commits; a plain Enter inserts a newline.
                    self.commit_edit.insert("\n");
                } else {
                    Self::edit_key(&mut self.commit_edit, ks, cx);
                }
                cx.notify();
                true
            }
            Focus::Console => {
                if key == "enter" && !event.keystroke.modifiers.shift {
                    let text = self.console.input.text.clone();
                    self.console.input.clear();
                    if self.console.running {
                        self.console.send_stdin(&text);
                    } else {
                        let ok = None;
                        self.start_console(text, ok, cx);
                    }
                    self.console.scroll = f32::MAX;
                    cx.notify();
                    return true;
                }
                if key == "tab" {
                    if !self.console.suggestions.is_empty() {
                        let pick = self.console.suggestions[self.console.suggestion.unwrap_or(0)].clone();
                        self.console.input.set_text(pick);
                        self.console.suggestions.clear();
                    } else {
                        self.update_suggestions();
                    }
                    cx.notify();
                    return true;
                }
                if key == "up" {
                    if !self.console.suggestions.is_empty() {
                        let last = self.console.suggestions.len() - 1;
                        let cur = self.console.suggestion.unwrap_or(0);
                        self.console.suggestion = Some(if cur == 0 { last } else { cur - 1 });
                    } else {
                        self.console.history_prev();
                    }
                    cx.notify();
                    return true;
                }
                if key == "down" {
                    if !self.console.suggestions.is_empty() {
                        let cur = self.console.suggestion.unwrap_or(0);
                        self.console.suggestion = Some((cur + 1) % self.console.suggestions.len());
                    } else {
                        self.console.history_next();
                    }
                    cx.notify();
                    return true;
                }
                if ctrl && key == "c" {
                    self.stop_console(cx);
                    return true;
                }
                Self::edit_key(&mut self.console.input, ks, cx);
                self.update_suggestions();
                cx.notify();
                true
            }
            Focus::None => {
                if self.menu.is_some() || self.modal.is_some() {
                    return false;
                }
                match key {
                    "down" => {
                        if self.tab == 1 {
                            self.move_history(1, cx);
                        } else if self.tab == 0 {
                            self.move_changes(1, cx);
                        }
                        true
                    }
                    "up" => {
                        if self.tab == 1 {
                            self.move_history(-1, cx);
                        } else if self.tab == 0 {
                            self.move_changes(-1, cx);
                        }
                        true
                    }
                    "enter" => {
                        if self.tab == 0 {
                            self.open_selected_file(cx);
                        } else if self.tab == 1 {
                            if let Some(c) = self.sel_commit.and_then(|i| self.commits.get(i)).cloned() {
                                self.copy_text(&c.hash, cx);
                            }
                        }
                        true
                    }
                    _ => false,
                }
            }
            Focus::Prompt => false,
        }
    }

    pub fn move_changes(&mut self, dir: i32, cx: &mut Context<Self>) {
        let n = self.change_rows.len();
        if n == 0 {
            return;
        }
        let mut i = self.sel_change.map(|x| x as i32 + dir).unwrap_or(0);
        while i >= 0 && (i as usize) < n {
            if !self.change_rows[i as usize].is_header() {
                self.sel_change = Some(i as usize);
                let y = self
                    .change_offsets
                    .get(i as usize)
                    .copied()
                    .unwrap_or(0.0);
                let h = if self.change_rows[i as usize].is_header() { CHANGE_HEAD_H } else { CHANGE_ROW_H };
                let vh = self.changes.view_h.get().max(100.0);
                if y < self.changes.scroll {
                    self.changes.scroll = y;
                }
                if y + h > self.changes.scroll + vh {
                    self.changes.scroll = y + h - vh;
                }
                self.show_selected_diff(false, false, cx);
                cx.notify();
                return;
            }
            i += dir;
        }
    }

    pub fn move_history(&mut self, dir: i32, cx: &mut Context<Self>) {
        let n = self.commits.len();
        if n == 0 {
            return;
        }
        let i = (self.sel_commit.map(|x| x as i32).unwrap_or(-1) + dir).clamp(0, n as i32 - 1) as usize;
        self.sel_commit = Some(i);
        let vh = self.history.view_h.get().max(100.0);
        let top = i as f32 * 32.0;
        if top < self.history.scroll {
            self.history.scroll = top;
        }
        if top + 32.0 > self.history.scroll + vh {
            self.history.scroll = top + 32.0 - vh;
        }
        self.show_commit_diff(i, false, false, cx);
        cx.notify();
    }

    pub fn update_suggestions(&mut self) {
        if self.console.running || self.focus != Focus::Console {
            self.console.suggestions.clear();
            return;
        }
        self.console.suggestions = crate::suggest::matches(&self.console.input.text, 8);
        self.console.suggestion = if self.console.suggestions.is_empty() { None } else { Some(0) };
    }

    /// Accept the highlighted console suggestion (bound to Tab in the main window).
    pub fn complete_suggestion(&mut self, cx: &mut Context<Self>) {
        if self.focus != Focus::Console || self.console.running {
            return;
        }
        let Some(selected) = self.console.suggestion else {
            self.update_suggestions();
            cx.notify();
            return;
        };
        let Some(pick) = self.console.suggestions.get(selected).cloned() else {
            return;
        };
        self.console.input.set_text(pick);
        self.console.suggestions.clear();
        self.console.suggestion = None;
        self.console.scroll = f32::MAX;
        cx.notify();
    }

    pub fn edit_key(edit: &mut TextEdit, ks: &Keystroke, cx: &mut App) {
        TextEdit::edit_key_pub(edit, ks, cx);
    }

    pub fn open_repo_dialog(&mut self, cx: &mut Context<Self>) {
        let start = self
            .repo
            .clone()
            .or_else(|| std::env::var("USERPROFILE").ok())
            .unwrap_or_default();
        let picked = rfd::FileDialog::new().set_title("Open a Git repository").set_directory(start).pick_folder();
        if let Some(path) = picked {
            self.open_repo(&path.to_string_lossy(), cx, true);
        }
    }

    pub fn close_requested(&mut self, cx: &mut Context<Self>) {
        self.persist_settings();
        let _ = cx;
    }

    pub fn persist_settings(&self) {
        settings::save_settings(
            self.repo.as_deref(),
            f32::from(self.windowed_size.width),
            f32::from(self.windowed_size.height),
            self.maximized,
            self.split.max(0.0) as i32,
            &self.help_lang,
            self.settings.theme,
            &self.settings.custom_theme,
            self.settings.auto_update,
            self.settings.refresh_on_focus,
        );
    }
}

impl EchoApp {
    pub fn changes_menu(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        let Some(idx) = self.sel_change else { return };
        let Some(row) = self.change_rows.get(idx).cloned() else { return };
        let ChangeRow::Item { path, staged, untracked, conflicted, .. } = row else { return };
        let mut menu = Menu::new(x, y);
        if conflicted {
            menu = menu.item("Resolve conflict\u{2026}", MenuAction::Resolve);
        } else if staged {
            menu = menu.item("Unstage", MenuAction::Unstage);
        } else {
            menu = menu
                .item("Stage", MenuAction::Stage)
                .separator()
                .item(if untracked { "Delete file\u{2026}" } else { "Discard changes\u{2026}" }, MenuAction::Discard);
        }
        menu = menu
            .separator()
            .item("Open file", MenuAction::OpenFile)
            .item("Reveal in Explorer", MenuAction::RevealPath(path.clone()))
            .item("Copy path", MenuAction::CopyPath(path));
        menu.width = 230.0;
        self.open_menu(menu);
        cx.notify();
    }

    pub fn history_menu(&mut self, x: f32, y: f32, cx: &mut Context<Self>) {
        let Some(idx) = self.sel_commit else { return };
        let Some(c) = self.commits.get(idx).cloned() else { return };
        let menu = Menu::new(x, y)
            .item("Copy hash", MenuAction::CopyHash(c.hash.clone()))
            .item("Copy subject", MenuAction::CopySubject(c.subject.clone()))
            .separator()
            .item(
                "Show details in console",
                MenuAction::ShowInConsole(format!("git show --stat {}", c.hash)),
            );
        self.open_menu(menu);
        cx.notify();
    }

    pub fn open_help(&mut self, cx: &mut Context<Self>) {
        let lang = self.help_lang.clone();
        let title = format!(
            "{} - {}",
            if lang == "ru" { "Справка по Git" } else { "Git guide" },
            settings::NAME
        );
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1280.0), px(820.0)),
                cx,
            ))),
            window_min_size: Some(size(px(1000.0), px(620.0))),
            titlebar: Some(TitlebarOptions {
                title: Some(title.into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        };
        let main = cx.weak_entity();
        let _ = cx.open_window(options, move |window, cx| {
            let view = cx.new(|cx| crate::help::HelpView::new(lang.clone(), Some(main.clone()), window, cx));
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
        });
    }

    pub fn open_settings(&mut self, cx: &mut Context<Self>) {
        let theme = self.settings.theme;
        let custom = self.settings.custom_theme;
        let auto_update = self.settings.auto_update;
        let refresh_on_focus = self.settings.refresh_on_focus;
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1120.0), px(720.0)),
                cx,
            ))),
            window_min_size: Some(size(px(960.0), px(640.0))),
            titlebar: Some(TitlebarOptions {
                title: Some(format!("Settings - {}", settings::NAME).into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        };
        let main = cx.weak_entity();
        let _ = cx.open_window(options, move |window, cx| {
            let view = cx.new(|cx| {
                crate::preferences::SettingsView::new(
                    theme,
                    custom,
                    auto_update,
                    refresh_on_focus,
                    Some(main.clone()),
                    window,
                    cx,
                )
            });
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
        });
    }

    pub fn check_for_updates(&mut self, automatic: bool, cx: &mut Context<Self>) {
        if matches!(
            update::status(),
            UpdateStatus::Checking
                | UpdateStatus::Downloading { .. }
                | UpdateStatus::Installing { .. }
        ) {
            return;
        }
        update::set_status(UpdateStatus::Checking);
        cx.refresh_windows();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { update::check_latest() })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(Some(release)) => {
                        if automatic && this.settings.auto_update {
                            this.install_update(release, true, cx);
                        } else {
                            update::set_status(UpdateStatus::Available { release });
                            cx.refresh_windows();
                        }
                    }
                    Ok(None) => {
                        update::set_status(UpdateStatus::UpToDate {
                            current: update::current_version(),
                        });
                        cx.refresh_windows();
                    }
                    Err(err) => {
                        if automatic {
                            update::set_status(UpdateStatus::Idle);
                        } else {
                            update::set_status(UpdateStatus::Error(err));
                        }
                        cx.refresh_windows();
                    }
                }
            });
        })
        .detach();
    }

    pub fn install_update(&mut self, release: ReleaseInfo, automatic: bool, cx: &mut Context<Self>) {
        if matches!(
            update::status(),
            UpdateStatus::Downloading { .. } | UpdateStatus::Installing { .. }
        ) {
            return;
        }
        if automatic {
            self.update_popup = true;
        }
        let version = release.version.clone();
        update::set_status(UpdateStatus::Downloading {
            version: version.clone(),
        });
        cx.notify();
        cx.refresh_windows();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { update::download(&release) })
                .await;
            let _ = this.update(cx, |_this, cx| {
                match result {
                    Ok(path) => {
                        update::set_status(UpdateStatus::Installing {
                            version: version.clone(),
                        });
                        cx.refresh_windows();
                        match update::install_and_restart(&path) {
                            Ok(()) => cx.quit(),
                            Err(err) => {
                                update::set_status(UpdateStatus::Error(err));
                                cx.refresh_windows();
                            }
                        }
                    }
                    Err(err) => {
                        update::set_status(UpdateStatus::Error(err));
                        cx.refresh_windows();
                    }
                }
            });
        })
        .detach();
    }

    pub fn open_branch_inspector(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else { return };
        let current = self
            .status
            .as_ref()
            .map(|s| s.branch.clone())
            .unwrap_or_default();
        let git = GitClient::new(repo.clone());
        let weak = cx.weak_entity();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(760.0), px(640.0)),
                cx,
            ))),
            window_min_size: Some(size(px(720.0), px(440.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("Branch inspector".into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        };
        let _ = cx.open_window(options, move |window, cx| {
            let view = cx.new(|cx| {
                crate::branches::BranchInspector::new(
                    git.clone(),
                    repo.clone(),
                    current.clone(),
                    Some(weak.clone()),
                    window,
                    cx,
                )
            });
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
        });
    }

    pub fn open_resolver(&mut self, path: String, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else { return };
        let weak = cx.weak_entity();
        let git = GitClient::new(repo.clone());
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1060.0), px(772.0)),
                cx,
            ))),
            window_min_size: Some(size(px(760.0), px(520.0))),
            titlebar: Some(TitlebarOptions {
                title: Some(format!("Resolve conflict - {path}").into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            ..Default::default()
        };
        let p = path.clone();
        let _ = cx.open_window(options, move |window, cx| {
            let view = cx.new(|cx| crate::resolve::ResolverView::new(git.clone(), repo.clone(), p.clone(), weak.clone(), window, cx));
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx))
        });
    }
}

pub fn badge_color(c: char) -> u32 {
    match c {
        'A' => c_green(),
        'M' => c_yellow(),
        'D' => c_red(),
        'R' | 'C' => c_purple(),
        'U' => c_red(),
        '?' => c_accent(),
        _ => c_muted(),
    }
}
