//! The git subprocess layer, ported from `src/Git.cs`.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

#[ cfg(windows) ]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, Default)]
pub struct GitResult {
    pub code: i32,
    pub out: String,
    pub err: String,
    pub timed_out: bool,
}

impl GitResult {
    pub fn ok(&self) -> bool {
        self.code == 0 && !self.timed_out
    }

    pub fn text(&self) -> String {
        let o = self.out.trim_end();
        let e = self.err.trim_end();
        if o.is_empty() {
            return e.to_string();
        }
        if e.is_empty() {
            return o.to_string();
        }
        format!("{o}\n{e}")
    }
}

#[derive(Clone, Debug, Default)]
pub struct ChangeItem {
    pub path: String,
    pub orig_path: String,
    pub x: char,
    pub y: char,
}

impl ChangeItem {
    pub fn staged(&self) -> bool {
        self.x != '.' && self.x != '?' && self.x != ' '
    }
    pub fn unstaged(&self) -> bool {
        self.y != '.' && self.y != ' '
    }
    pub fn untracked(&self) -> bool {
        self.x == '?' && self.y == '?'
    }
    pub fn conflicted(&self) -> bool {
        self.x == 'U' || self.y == 'U' || (self.x == 'A' && self.y == 'A') || (self.x == 'D' && self.y == 'D')
    }
    pub fn display_code(&self) -> char {
        if self.untracked() {
            return '?';
        }
        if self.conflicted() {
            return 'U';
        }
        if self.staged() {
            return self.x;
        }
        self.y
    }
}

#[derive(Clone, Debug, Default)]
pub struct RepoStatus {
    pub branch: String,
    pub upstream: String,
    pub ahead: i32,
    pub behind: i32,
    pub detached: bool,
    /// `git status` failed; the rest of the fields are empty rather than a
    /// real "clean working tree" result.
    pub failed: bool,
    pub items: Vec<ChangeItem>,
}

impl RepoStatus {
    pub fn staged_count(&self) -> usize {
        self.items.iter().filter(|c| c.staged()).count()
    }
    pub fn unstaged_count(&self) -> usize {
        self.items.iter().filter(|c| c.unstaged() || c.untracked()).count()
    }
    pub fn conflicted_count(&self) -> usize {
        self.items.iter().filter(|c| c.conflicted()).count()
    }
}

#[derive(Clone, Debug, Default)]
pub struct CommitInfo {
    pub hash: String,
    pub short: String,
    pub author: String,
    pub when: String,
    pub subject: String,
}

/// One entry of the branch inspector: a local or remote branch plus the
/// metadata of its tip commit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BranchInfo {
    pub name: String,
    pub full: String,
    pub short_hash: String,
    pub author: String,
    pub email: String,
    pub timestamp: i64,
    pub when: String,
    pub subject: String,
    pub is_remote: bool,
    pub is_current: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StashInfo {
    /// Stable identity of the stash commit (`%H`), used for actions so a
    /// renumbered `stash@{N}` cannot target the wrong entry.
    pub hash: String,
    pub selector: String,
    pub subject: String,
    pub when: String,
}

#[derive(Clone, Debug, Default)]
pub struct GitClient {
    pub repo_path: String,
}

pub fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Quote an argument for a command line executed by `cmd.exe`.
///
/// Unlike [`quote`], backslashes are literal on a Windows command line, so
/// they must not be doubled. Only quotes and trailing backslashes need the
/// escaping understood by the Windows argument parser.
pub fn quote_cmd(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    let mut slashes = 0usize;
    for ch in s.chars() {
        if ch == '\\' {
            slashes += 1;
            out.push('\\');
        } else if ch == '"' {
            // 2 * slashes + 1 backslashes before a literal quote.
            for _ in 0..=slashes {
                out.push('\\');
            }
            out.push('"');
            slashes = 0;
        } else {
            slashes = 0;
            out.push(ch);
        }
    }
    // Trailing backslashes would otherwise escape the closing quote.
    for _ in 0..slashes {
        out.push('\\');
    }
    out.push('"');
    out
}

/// Split a command line the way the C# app did: spaces separate, double quotes
/// group, and backslash escapes inside quotes.
pub fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut has = false;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                has = true;
            }
            '\\' if in_quotes => {
                if let Some(&next) = chars.peek() {
                    if next == '"' || next == '\\' {
                        cur.push(next);
                        chars.next();
                        continue;
                    }
                }
                cur.push('\\');
                has = true;
            }
            ' ' | '\t' if !in_quotes => {
                if has || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            _ => {
                cur.push(c);
                has = true;
            }
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn base_command(program: &str) -> Command {
    // Honour Git for Windows even when it is installed but missing from PATH.
    let program = if program == "git" { find_git() } else { program.to_string() };
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

pub fn find_git() -> String {
    static CACHE: OnceLock<String> = OnceLock::new();
    CACHE.get_or_init(find_git_uncached).clone()
}

fn find_git_uncached() -> String {
    let mut candidates = Vec::new();
    if let Ok(pf) = std::env::var("ProgramFiles") {
        candidates.push(Path::new(&pf).join("Git").join("cmd").join("git.exe"));
    }
    if let Ok(pf86) = std::env::var("ProgramFiles(x86)") {
        candidates.push(Path::new(&pf86).join("Git").join("cmd").join("git.exe"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        candidates.push(Path::new(&local).join("Programs").join("Git").join("cmd").join("git.exe"));
    }
    for c in candidates {
        if c.is_file() {
            return c.to_string_lossy().into_owned();
        }
    }
    "git".to_string()
}

impl GitClient {
    pub fn new(repo: impl Into<String>) -> Self {
        Self { repo_path: repo.into() }
    }

    pub fn run(&self, args: &str) -> GitResult {
        self.run_full(args, 120_000, None)
    }

    pub fn run_args(&self, args: &[&str]) -> GitResult {
        self.run_full_vec(args, 120_000, None)
    }

    pub fn run_full(&self, args: &str, timeout_ms: u64, stdin: Option<&str>) -> GitResult {
        let argv = split_args(args);
        let refs: Vec<&str> = argv.iter().map(|s| s.as_str()).collect();
        self.run_full_vec(&refs, timeout_ms, stdin)
    }

    pub fn run_full_vec(&self, args: &[&str], timeout_ms: u64, stdin: Option<&str>) -> GitResult {
        let mut cmd = base_command("git");
        cmd.arg("-c")
            .arg("core.quotepath=false")
            .arg("-c")
            .arg("color.ui=false")
            .args(args);
        cmd.current_dir(if self.repo_path.is_empty() {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
        } else {
            PathBuf::from(&self.repo_path)
        });
        cmd.env("GIT_PAGER", "cat")
            .env("PAGER", "cat")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GCM_INTERACTIVE", "never")
            .env("LANG", "en_US.UTF-8")
            .env("GIT_EDITOR", "true")
            .env("GIT_SEQUENCE_EDITOR", "true");
        run_command(cmd, timeout_ms, stdin)
    }
}

/// Decode captured process output, avoiding a copy when it is valid UTF-8.
fn bytes_to_string(buf: Vec<u8>) -> String {
    match String::from_utf8(buf) {
        Ok(text) => text,
        Err(err) => String::from_utf8_lossy(err.as_bytes()).into_owned(),
    }
}

pub fn run_command(mut cmd: Command, timeout_ms: u64, stdin: Option<&str>) -> GitResult {
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return GitResult { code: -1, err: e.to_string(), ..Default::default() };
        }
    };

    if let Some(text) = stdin {
        if let Some(mut pipe) = child.stdin.take() {
            // Write from a thread of its own: a large message must not block
            // the caller before the stdout/stderr readers are running.
            let text = text.to_string();
            thread::spawn(move || {
                let _ = pipe.write_all(text.as_bytes());
                let _ = pipe.flush();
            });
        }
    } else {
        drop(child.stdin.take());
    }

    let (out_tx, out_rx) = mpsc::channel();
    let (err_tx, err_rx) = mpsc::channel();
    if let Some(mut so) = child.stdout.take() {
        thread::spawn(move || {
            use std::io::Read;
            let mut buf = Vec::new();
            let _ = so.read_to_end(&mut buf);
            let _ = out_tx.send(bytes_to_string(buf));
        });
    } else {
        let _ = out_tx.send(String::new());
    }
    if let Some(mut se) = child.stderr.take() {
        thread::spawn(move || {
            use std::io::Read;
            let mut buf = Vec::new();
            let _ = se.read_to_end(&mut buf);
            let _ = err_tx.send(bytes_to_string(buf));
        });
    } else {
        let _ = err_tx.send(String::new());
    }

    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    let mut timed_out = false;
    let mut code = -1;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                code = status.code().unwrap_or(-1);
                break;
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                thread::sleep(Duration::from_millis(4));
            }
            Err(_) => break,
        }
    }

    let out = out_rx.recv_timeout(Duration::from_millis(5_000)).unwrap_or_default();
    let err = err_rx.recv_timeout(Duration::from_millis(5_000)).unwrap_or_default();
    GitResult {
        code: if timed_out { -1 } else { code },
        out,
        err,
        timed_out,
    }
}

pub fn resolve_root(path: &str) -> Option<String> {
    let mut cmd = base_command("git");
    cmd.arg("-c")
        .arg("core.quotepath=false")
        .arg("rev-parse")
        .arg("--show-toplevel");
    cmd.current_dir(path);
    let r = run_command(cmd, 15_000, None);
    if r.code != 0 {
        return None;
    }
    let root = r.out.trim();
    if root.is_empty() {
        None
    } else {
        Some(root.to_string())
    }
}

pub fn git_version() -> String {
    let mut cmd = base_command("git");
    cmd.arg("--version");
    let r = run_command(cmd, 5_000, None);
    r.out.trim().to_string()
}

impl GitClient {
    pub fn get_status(&self) -> RepoStatus {
        let mut st = RepoStatus::default();
        let r = self.run("status --porcelain=v2 -z --untracked-files=all --branch");
        if !r.ok() {
            st.branch = "?".into();
            st.failed = true;
            return st;
        }
        let mut parts = r.out.split('\0');
        while let Some(t) = parts.next() {
            if t.is_empty() {
                continue;
            }
            let mut kind_chars = t.chars();
            let kind = kind_chars.next().unwrap_or(' ');
            if kind == '#' {
                let Some(body) = t.get(2..) else { continue };
                if let Some(rest) = body.strip_prefix("branch.head ") {
                    st.branch = rest.to_string();
                    if st.branch == "(detached)" {
                        st.detached = true;
                    }
                } else if let Some(rest) = body.strip_prefix("branch.upstream ") {
                    st.upstream = rest.to_string();
                } else if let Some(rest) = body.strip_prefix("branch.ab ") {
                    let mut ab = rest.split(' ');
                    if let (Some(a), Some(b)) = (ab.next(), ab.next()) {
                        if let Ok(v) = a.trim_start_matches('+').parse::<i32>() {
                            st.ahead = v;
                        }
                        if let Ok(v) = b.trim_start_matches('-').parse::<i32>() {
                            st.behind = v;
                        }
                    }
                }
                continue;
            }
            if kind == '?' {
                let Some(path) = t.get(2..) else { continue };
                st.items.push(ChangeItem {
                    path: path.to_string(),
                    x: '?',
                    y: '?',
                    ..Default::default()
                });
                continue;
            }
            if kind == '!' {
                continue;
            }
            if kind == '1' {
                let f = split_n(t, ' ', 9);
                if f.len() >= 9 {
                    let mut xy = f[1].chars();
                    st.items.push(ChangeItem {
                        x: xy.next().unwrap_or('.'),
                        y: xy.next().unwrap_or('.'),
                        path: f[8].to_string(),
                        ..Default::default()
                    });
                }
                continue;
            }
            if kind == '2' {
                let f = split_n(t, ' ', 10);
                if f.len() >= 10 {
                    let mut xy = f[1].chars();
                    let orig = parts.next().unwrap_or_default().to_string();
                    st.items.push(ChangeItem {
                        x: xy.next().unwrap_or('.'),
                        y: xy.next().unwrap_or('.'),
                        path: f[9].to_string(),
                        orig_path: orig,
                    });
                }
                continue;
            }
            if kind == 'u' {
                let f = split_n(t, ' ', 11);
                if f.len() >= 11 {
                    st.items.push(ChangeItem {
                        x: 'U',
                        y: 'U',
                        path: f[10].to_string(),
                        ..Default::default()
                    });
                }
            }
        }
        st
    }

    pub fn get_log(&self, count: usize) -> Vec<CommitInfo> {
        let mut list = Vec::new();
        let r = self.run(&format!(
            "log -n {count} --date=relative --pretty=format:%H%x1f%h%x1f%an%x1f%ar%x1f%s"
        ));
        if !r.ok() || r.out.trim().is_empty() {
            return list;
        }
        for line in r.out.split('\n') {
            let line = line.trim_end_matches('\r');
            if line.is_empty() {
                continue;
            }
            let mut f = line.splitn(5, '\x1f');
            let (Some(hash), Some(short), Some(author), Some(when), Some(subject)) =
                (f.next(), f.next(), f.next(), f.next(), f.next())
            else {
                continue;
            };
            list.push(CommitInfo {
                hash: hash.to_string(),
                short: short.to_string(),
                author: author.to_string(),
                when: when.to_string(),
                subject: subject.to_string(),
            });
        }
        list
    }

    /// Current HEAD commit, or `None` in an unborn branch.
    pub fn head_hash(&self) -> Option<String> {
        let r = self.run("rev-parse --verify HEAD");
        if !r.ok() {
            return None;
        }
        let hash = r.out.trim();
        if hash.is_empty() {
            None
        } else {
            Some(hash.to_string())
        }
    }

    pub fn get_branches(&self) -> Vec<String> {
        let mut list = Vec::new();
        let r = self.run("for-each-ref --sort=-committerdate --format=%(refname:short) refs/heads");
        if !r.ok() {
            return list;
        }
        for line in r.out.split('\n') {
            let s = line.trim();
            if !s.is_empty() {
                list.push(s.to_string());
            }
        }
        list
    }

    pub fn get_stashes(&self) -> Vec<StashInfo> {
        let r = self.run("stash list --format=%H%x00%gd%x00%gs%x00%cr");
        if !r.ok() {
            return Vec::new();
        }
        parse_stashes(&r.out)
    }

    /// Local and remote branches with tip-commit details, for the branch inspector.
    pub fn get_branch_details(&self, current: &str) -> Vec<BranchInfo> {
        let format = "--format=%(refname:short)%00%(refname)%00%(objectname:short)%00%(authorname)%00%(authoremail)%00%(committerdate:unix)%00%(committerdate:relative)%00%(subject)%00%(symref)";
        let r = self.run_args(&["for-each-ref", format, "refs/heads", "refs/remotes"]);
        if !r.ok() {
            return Vec::new();
        }
        parse_branches(&r.out, current)
    }

    /// The configured author identity, used to mark the user's own branches.
    pub fn user_identity(&self) -> (String, String) {
        let name = self.run("config user.name").out.trim().to_string();
        let email = self.run("config user.email").out.trim().to_string();
        (name, email)
    }

    pub fn diff_worktree(&self, path: &str) -> String {
        self.run(&format!("diff --no-color --no-ext-diff -- {}", quote(path))).out
    }

    pub fn diff_cached(&self, path: &str) -> String {
        self.run(&format!("diff --cached --no-color --no-ext-diff -- {}", quote(path))).out
    }

    pub fn diff_untracked(&self, path: &str) -> String {
        let r = self.run(&format!("diff --no-index --no-color -- /dev/null {}", quote(path)));
        if !r.out.trim().is_empty() {
            return r.out;
        }
        // The original read the file and synthesised a diff when git declined.
        let full = Path::new(&self.repo_path).join(path);
        match std::fs::metadata(&full) {
            Ok(m) if m.len() > 1024 * 1024 => "(binary or large file)".to_string(),
            _ => match std::fs::read_to_string(&full) {
                Ok(text) => {
                    let lines: Vec<&str> = text.lines().collect();
                    let mut sb = String::new();
                    sb.push_str(&format!("diff --git a/{path} b/{path}\n"));
                    sb.push_str(&format!("new file mode 100644\n--- /dev/null\n+++ b/{path}\n"));
                    sb.push_str(&format!("@@ -0,0 +1,{} @@\n", lines.len()));
                    for l in lines {
                        sb.push('+');
                        sb.push_str(l);
                        sb.push('\n');
                    }
                    sb
                }
                Err(_) => "(binary or large file)".to_string(),
            },
        }
    }

    pub fn show_commit(&self, hash: &str) -> String {
        self.run(&format!("show --no-color --no-ext-diff --format=fuller --stat --patch {hash} --"))
            .out
    }

    pub fn has_head(&self) -> bool {
        self.run("rev-parse --verify HEAD").ok()
    }

    pub fn stage(&self, path: &str) -> GitResult {
        self.run(&format!("add -A -- {}", quote(path)))
    }

    pub fn unstage(&self, path: &str) -> GitResult {
        if self.has_head() {
            self.run(&format!("reset -q HEAD -- {}", quote(path)))
        } else {
            self.run(&format!("rm --cached -r -q -- {}", quote(path)))
        }
    }

    pub fn stage_info(&self, path: &str) -> Vec<i32> {
        let mut set = HashSet::new();
        let r = self.run(&format!("ls-files -u -- {}", quote(path)));
        if !r.ok() {
            return Vec::new();
        }
        for line in r.out.split('\n') {
            let f: Vec<&str> = line.trim().splitn(4, |c| c == ' ' || c == '\t').collect();
            if f.len() < 4 {
                continue;
            }
            if let Ok(stage) = f[2].parse::<i32>() {
                if (1..=3).contains(&stage) {
                    set.insert(stage);
                }
            }
        }
        let mut v: Vec<i32> = set.into_iter().collect();
        v.sort();
        v
    }

    pub fn stage_blob(&self, path: &str, stage: i32) -> (String, bool) {
        let r = self.run(&format!("cat-file blob :{}:{}", stage, quote(path)));
        let ok = r.ok();
        (r.out, ok)
    }

    pub fn checkout_side(&self, path: &str, ours: bool) -> GitResult {
        if ours {
            self.run(&format!("checkout --ours -- {}", quote(path)))
        } else {
            self.run(&format!("checkout --theirs -- {}", quote(path)))
        }
    }

    pub fn remove_path(&self, path: &str) -> GitResult {
        self.run(&format!("rm -f -- {}", quote(path)))
    }

    pub fn current_branch(&self) -> String {
        let r = self.run("rev-parse --abbrev-ref HEAD");
        if !r.ok() {
            return String::new();
        }
        r.out.trim().to_string()
    }

    /// URL of `origin`, or an empty string when the repository has no remote.
    pub fn remote_url(&self) -> String {
        let r = self.run_args(&["remote", "get-url", "origin"]);
        if r.ok() {
            r.out.trim().to_string()
        } else {
            String::new()
        }
    }

    pub fn discard(&self, item: &ChangeItem) -> GitResult {
        if item.untracked() {
            let full = Path::new(&self.repo_path).join(&item.path);
            // Use symlink_metadata so deleting an untracked symlink removes the
            // link itself instead of recursing into its target directory.
            let meta = match std::fs::symlink_metadata(&full) {
                Ok(meta) => meta,
                Err(e) => {
                    return GitResult { code: -1, err: e.to_string(), ..Default::default() };
                }
            };
            let res = if meta.is_dir() {
                std::fs::remove_dir_all(&full)
            } else {
                std::fs::remove_file(&full)
            };
            return match res {
                Ok(()) => GitResult::default(),
                Err(e) => GitResult { code: -1, err: e.to_string(), ..Default::default() },
            };
        }
        self.run(&format!("checkout -- {}", quote(&item.path)))
    }
}

/// Parse the NUL-separated `for-each-ref` output used by [`GitClient::get_branch_details`].
pub fn parse_branches(output: &str, current: &str) -> Vec<BranchInfo> {
    let mut list = Vec::new();
    for line in output.split('\n') {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let mut fields = line.splitn(9, '\0');
        let (
            Some(name),
            Some(full),
            Some(short_hash),
            Some(author),
            Some(email),
            Some(timestamp),
            Some(when),
            Some(subject),
            Some(symref),
        ) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        )
        else {
            continue;
        };
        // Skip symbolic refs such as refs/remotes/origin/HEAD.
        if !symref.trim().is_empty() {
            continue;
        }
        let name = name.trim().to_string();
        let full = full.trim().to_string();
        if name.is_empty() || full.is_empty() {
            continue;
        }
        let is_remote = full.starts_with("refs/remotes/");
        let email = email
            .trim()
            .trim_matches(|c| c == '<' || c == '>')
            .to_string();
        list.push(BranchInfo {
            is_current: !is_remote && !current.is_empty() && name == current,
            name,
            full,
            short_hash: short_hash.trim().to_string(),
            author: author.trim().to_string(),
            email,
            timestamp: timestamp.trim().parse().unwrap_or(0),
            when: when.trim().to_string(),
            subject: subject.trim().to_string(),
            is_remote,
        });
    }
    list
}

pub fn parse_stashes(output: &str) -> Vec<StashInfo> {
    let mut list = Vec::new();
    for line in output.split('\n') {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let mut fields = line.splitn(4, '\0');
        let hash = fields.next().unwrap_or("").trim();
        let selector = fields.next().unwrap_or("").trim();
        let subject = fields.next().unwrap_or("").trim();
        let when = fields.next().unwrap_or("").trim();
        if selector.is_empty() {
            continue;
        }
        list.push(StashInfo {
            hash: hash.to_string(),
            selector: selector.to_string(),
            subject: subject.to_string(),
            when: when.to_string(),
        });
    }
    list
}

fn split_n(s: &str, sep: char, count: usize) -> Vec<&str> {
    s.splitn(count, sep).collect()
}
