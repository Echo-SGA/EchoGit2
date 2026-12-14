//! Console output buffer + ANSI handling, from `src/ConsolePanel.cs`.

use std::io::Write;
use std::process::{ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use crate::theme;
use crate::ui::TextEdit;

pub const OUTPUT_CAP: usize = 250_000;
const TRIM_CHUNK: usize = 120_000;

#[derive(Clone, Debug, Default)]
pub struct ConsoleLine {
    pub runs: Vec<(String, u32)>,
}

impl ConsoleLine {
    pub fn text(&self) -> String {
        let mut s = String::new();
        for (t, _) in &self.runs {
            s.push_str(t);
        }
        s
    }
    fn len_chars(&self) -> usize {
        self.runs.iter().map(|(t, _)| t.chars().count()).sum()
    }
    fn push(&mut self, text: &str, color: u32) {
        if let Some(last) = self.runs.last_mut() {
            if last.1 == color {
                last.0.push_str(text);
                return;
            }
        }
        self.runs.push((text.to_string(), color));
    }
    fn backspace(&mut self) {
        if let Some(last) = self.runs.last_mut() {
            last.0.pop();
            if last.0.is_empty() {
                self.runs.pop();
            }
        }
    }
}

pub struct Console {
    pub lines: Vec<ConsoleLine>,
    pub chars: usize,
    pub history: Vec<String>,
    pub hist_index: usize,
    pub draft: String,
    pub work_dir: String,
    pub running: bool,
    pub pid: Option<u32>,
    pub stdin: Arc<Mutex<Option<ChildStdin>>>,
    pub scroll: f32,
    /// Keep the viewport pinned to the newest output until the user scrolls up.
    pub follow_tail: bool,
    /// Incomplete UTF-8 sequences left at the end of the previous read,
    /// tracked separately because stdout and stderr are independent streams.
    utf8_pending_out: Vec<u8>,
    utf8_pending_err: Vec<u8>,
    /// Incomplete ANSI escape sequence left at the end of the previous chunk.
    ansi_pending: String,
    /// SGR colour carried over from a previous chunk, if it was not reset.
    ansi_color: Option<u32>,
    /// A bare `\r` at the end of a chunk may be the first half of `\r\n`.
    pending_cr: bool,
    pub input: TextEdit,
    pub suggestion: Option<usize>,
    pub suggestions: Vec<String>,
    pub error_tail: Option<String>,
}

impl Default for Console {
    fn default() -> Self {
        Self {
            lines: vec![ConsoleLine::default()],
            chars: 0,
            history: Vec::new(),
            hist_index: 0,
            draft: String::new(),
            work_dir: String::new(),
            running: false,
            pid: None,
            stdin: Arc::new(Mutex::new(None)),
            scroll: 0.0,
            follow_tail: true,
            utf8_pending_out: Vec::new(),
            utf8_pending_err: Vec::new(),
            ansi_pending: String::new(),
            ansi_color: None,
            pending_cr: false,
            input: TextEdit::default(),
            suggestion: None,
            suggestions: Vec::new(),
            error_tail: None,
        }
    }
}

impl Console {
    pub fn clear(&mut self) {
        self.lines = vec![ConsoleLine::default()];
        self.chars = 0;
        self.scroll = 0.0;
        self.follow_tail = true;
        self.utf8_pending_out.clear();
        self.utf8_pending_err.clear();
        self.ansi_pending.clear();
        self.ansi_color = None;
        self.pending_cr = false;
    }

    /// Recolour existing output after a theme change. Runs keep their role
    /// instead of staying locked to the palette that was active when they were
    /// printed.
    pub fn recolor(&mut self, old: &theme::Palette, new: &theme::Palette) {
        for line in &mut self.lines {
            for (_, color) in &mut line.runs {
                *color = theme::remap_cached_color(*color, old, new);
            }
        }
    }

    pub fn banner(&mut self) {
        self.clear();
        self.write_line("EchoGit2 console", theme::c_accent());
        let wd = if self.work_dir.is_empty() { "(none)" } else { &self.work_dir };
        self.write_line(&format!("Working directory: {wd}"), theme::c_muted());
        self.write_line(
            "Any command works here \u{2014} git or Windows shell. Output streams live, and stdin is forwarded while a command runs.",
            theme::c_faint(),
        );
        self.write_line("", theme::c_text());
    }

    pub fn echo_git(&mut self, cmd: &str) {
        self.write("> ", theme::c_accent());
        self.write(&format!("git {cmd}"), theme::c_text());
        self.new_line();
    }

    pub fn note(&mut self, text: &str, error: bool) {
        self.write_line(text, if error { theme::c_red() } else { theme::c_faint() });
    }

    pub fn write_line(&mut self, text: &str, color: u32) {
        self.write(text, color);
        self.new_line();
    }

    pub fn write(&mut self, text: &str, color: u32) {
        if text.is_empty() {
            return;
        }
        if self.lines.is_empty() {
            self.lines.push(ConsoleLine::default());
        }
        if let Some(last) = self.lines.last_mut() {
            last.push(text, color);
        }
        self.chars += text.chars().count();
    }

    pub fn new_line(&mut self) {
        self.lines.push(ConsoleLine::default());
        self.chars += 1;
    }

    fn erase_current_line(&mut self) {
        if let Some(last) = self.lines.last_mut() {
            let removed: usize = last.len_chars();
            last.runs.clear();
            self.chars = self.chars.saturating_sub(removed);
        }
    }

    fn backspace(&mut self) {
        if let Some(last) = self.lines.last_mut() {
            last.backspace();
            self.chars = self.chars.saturating_sub(1);
        }
    }

    /// Decode a raw read from the child process without splitting UTF-8
    /// characters at the buffer boundary.
    pub fn apply_bytes(&mut self, bytes: &[u8], is_err: bool) {
        if bytes.is_empty() {
            return;
        }
        let pending = if is_err {
            &mut self.utf8_pending_err
        } else {
            &mut self.utf8_pending_out
        };
        pending.extend_from_slice(bytes);
        let buf = std::mem::take(pending);
        match std::str::from_utf8(&buf) {
            Ok(text) => self.apply_chunk(text, is_err),
            Err(err) if err.error_len().is_none() => {
                // Only the tail is incomplete: decode the valid prefix and
                // keep the rest for the next read.
                let valid = err.valid_up_to();
                let tail = buf[valid..].to_vec();
                if is_err {
                    self.utf8_pending_err = tail;
                } else {
                    self.utf8_pending_out = tail;
                }
                let text = String::from_utf8_lossy(&buf[..valid]).into_owned();
                if !text.is_empty() {
                    self.apply_chunk(&text, is_err);
                }
            }
            // Genuinely invalid bytes cannot be completed later, so replace
            // them now instead of stalling the decoder forever.
            Err(_) => self.apply_chunk(&String::from_utf8_lossy(&buf), is_err),
        }
    }

    /// Flush any partial UTF-8/CR state when the child process has finished.
    pub fn finish_stream(&mut self) {
        for is_err in [false, true] {
            let pending = if is_err {
                std::mem::take(&mut self.utf8_pending_err)
            } else {
                std::mem::take(&mut self.utf8_pending_out)
            };
            if !pending.is_empty() {
                let text = String::from_utf8_lossy(&pending).into_owned();
                self.apply_chunk(&text, is_err);
            }
        }
        if self.pending_cr {
            self.pending_cr = false;
            self.erase_current_line();
            self.trim();
        }
        // A final ANSI sequence that never received its terminator is noise;
        // drop it like the old parser did.
        self.ansi_pending.clear();
    }

    /// Streaming chunk from stdout (err = true uses the pink error base color).
    pub fn apply_chunk(&mut self, s: &str, is_err: bool) {
        if s.is_empty() && self.ansi_pending.is_empty() && !self.pending_cr {
            return;
        }
        let combined;
        let s = if self.ansi_pending.is_empty() {
            s
        } else {
            combined = format!("{}{}", std::mem::take(&mut self.ansi_pending), s);
            &combined
        };
        let base = if is_err { theme::c_console_stderr() } else { theme::c_text() };
        let mut cur_color = self.ansi_color.unwrap_or(base);
        let chars: Vec<char> = s.chars().collect();
        let mut run = String::new();
        let mut i = 0usize;

        if self.pending_cr {
            self.pending_cr = false;
            if chars.first() == Some(&'\n') {
                self.new_line();
                i = 1;
            } else {
                self.erase_current_line();
            }
        }

        while i < chars.len() {
            let ch = chars[i];
            if ch == '\u{1b}' {
                self.flush_run(&mut run, cur_color);
                if !Self::ansi_complete(&chars, i) {
                    let tail: String = chars[i..].iter().collect();
                    // Keep a bounded fragment so a malformed stream cannot
                    // grow the buffer without limit.
                    if tail.len() <= 64 {
                        self.ansi_pending = tail;
                    }
                    self.ansi_color = if cur_color == base { None } else { Some(cur_color) };
                    self.trim();
                    return;
                }
                i = Self::parse_ansi(&chars, i, &mut cur_color);
                continue;
            }
            if ch == '\r' {
                self.flush_run(&mut run, cur_color);
                if i + 1 < chars.len() && chars[i + 1] == '\n' {
                    self.new_line();
                    i += 2;
                    continue;
                }
                if i + 1 == chars.len() {
                    // Might be the first half of a CRLF split across reads.
                    self.pending_cr = true;
                    i += 1;
                    continue;
                }
                self.erase_current_line();
                i += 1;
                continue;
            }
            if ch == '\n' {
                self.flush_run(&mut run, cur_color);
                self.new_line();
                i += 1;
                continue;
            }
            if ch == '\u{8}' {
                self.flush_run(&mut run, cur_color);
                self.backspace();
                i += 1;
                continue;
            }
            run.push(ch);
            i += 1;
        }
        self.flush_run(&mut run, cur_color);
        self.ansi_color = if cur_color == base { None } else { Some(cur_color) };
        self.trim();
    }

    fn ansi_complete(s: &[char], i: usize) -> bool {
        let mut j = i + 1;
        if j >= s.len() {
            return false;
        }
        if s[j] == '[' {
            j += 1;
            while j < s.len() && !(s[j] >= '@' && s[j] <= '~') {
                j += 1;
            }
            j < s.len()
        } else {
            true
        }
    }

    fn flush_run(&mut self, run: &mut String, color: u32) {
        if run.is_empty() {
            return;
        }
        let text = std::mem::take(run);
        self.write(&text, color);
    }

    fn parse_ansi(s: &[char], i: usize, cur_color: &mut u32) -> usize {
        let mut j = i + 1;
        if j >= s.len() {
            return s.len();
        }
        if s[j] == '[' {
            j += 1;
            let start = j;
            while j < s.len() && !(s[j] >= '@' && s[j] <= '~') {
                j += 1;
            }
            if j >= s.len() {
                return s.len();
            }
            let final_ch = s[j];
            let body: String = s[start..j].iter().collect();
            if final_ch == 'm' {
                Self::apply_sgr(&body, cur_color);
            }
            return j + 1;
        }
        j + 1
    }

    fn apply_sgr(body: &str, cur_color: &mut u32) {
        if body.is_empty() {
            *cur_color = theme::c_text();
            return;
        }
        for part in body.split(';') {
            let Ok(v) = part.parse::<i32>() else { continue };
            match v {
                0 => *cur_color = theme::c_text(),
                39 => *cur_color = theme::c_text(),
                31 | 91 => *cur_color = theme::c_red(),
                32 | 92 => *cur_color = theme::c_green(),
                33 | 93 => *cur_color = theme::c_yellow(),
                34 | 94 => *cur_color = theme::c_accent(),
                35 | 95 => *cur_color = theme::c_purple(),
                36 | 96 => *cur_color = theme::c_console_cyan(),
                37 | 97 => *cur_color = theme::c_text(),
                90 => *cur_color = theme::c_muted(),
                _ => {}
            }
        }
    }

    fn trim(&mut self) {
        if self.chars <= OUTPUT_CAP {
            return;
        }

        // Drop whole lines in one pass. Removing each line one by one is
        // quadratic once the console holds thousands of lines.
        let mut removed = 0usize;
        let mut drop_count = 0usize;
        while removed < TRIM_CHUNK {
            let Some(line) = self.lines.get(drop_count) else {
                break;
            };
            let n = line.len_chars();
            if removed + n > TRIM_CHUNK {
                break;
            }
            removed += n + 1;
            drop_count += 1;
        }
        if drop_count > 0 {
            self.lines.drain(0..drop_count);
        }

        if removed < TRIM_CHUNK {
            if let Some(first) = self.lines.first_mut() {
                let take = TRIM_CHUNK - removed;
                let text = first.text();
                let rest: String = text.chars().skip(take).collect();
                *first = ConsoleLine { runs: vec![(rest, theme::c_text())] };
                removed = TRIM_CHUNK;
            }
        }
        self.chars = self.chars.saturating_sub(removed);
    }

    pub fn add_history(&mut self, cmd: &str) {
        if self.history.last().map(|s| s == cmd) != Some(true) {
            self.history.push(cmd.to_string());
        }
        if self.history.len() > 200 {
            self.history.remove(0);
        }
        self.hist_index = self.history.len();
        self.draft.clear();
    }

    pub fn history_prev(&mut self) {
        if self.history.is_empty() {
            return;
        }
        if self.hist_index == self.history.len() {
            self.draft = self.input.text.clone();
        }
        if self.hist_index > 0 {
            self.hist_index -= 1;
        }
        self.input.set_text(self.history[self.hist_index].clone());
    }

    pub fn history_next(&mut self) {
        if self.hist_index >= self.history.len() {
            return;
        }
        self.hist_index += 1;
        let text = if self.hist_index == self.history.len() {
            self.draft.clone()
        } else {
            self.history[self.hist_index].clone()
        };
        self.input.set_text(text);
    }

    pub fn send_stdin(&mut self, line: &str) {
        let mut guard = match self.stdin.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(pipe) = guard.as_mut() {
            let _ = pipe.write_all(format!("{line}\r\n").as_bytes());
            let _ = pipe.flush();
            drop(guard);
            self.write(&format!("\u{2192} {line}"), theme::c_faint());
            self.new_line();
        }
    }
}

/// Hide credentials embedded in URL userinfo before a command is echoed to the
/// console or stored in its history.
///
/// `https://user:token@host/repo.git` becomes `https://user:***@host/repo.git`
/// and `https://token@host/repo.git` becomes `https://***@host/repo.git`.
/// Non-URL text (including `git@host:repo` SSH remotes) is left untouched.
pub fn redact_command(cmd: &str) -> String {
    let mut out = String::with_capacity(cmd.len());
    let mut rest = cmd;
    loop {
        let Some(scheme_end) = rest.find("://") else {
            out.push_str(rest);
            break;
        };
        let after = scheme_end + 3;
        out.push_str(&rest[..after]);
        let tail = &rest[after..];
        let token_end = tail
            .find(|c: char| c.is_whitespace() || c == '"' || c == '\'')
            .unwrap_or(tail.len());
        let token = &tail[..token_end];
        let authority_end = token
            .find(|c: char| c == '/' || c == '?' || c == '#')
            .unwrap_or(token.len());
        match token[..authority_end].rfind('@') {
            Some(at) => {
                let userinfo = &token[..at];
                if let Some((user, _)) = userinfo.split_once(':') {
                    out.push_str(user);
                    out.push_str(":***@");
                } else {
                    out.push_str("***@");
                }
                out.push_str(&token[at + 1..]);
            }
            None => out.push_str(token),
        }
        rest = &tail[token_end..];
    }
    out
}

pub enum ConsoleEvent {
    Chunk(Vec<u8>, bool),
    StdoutDone,
    Finished(i32),
    Failed(String),
}

/// Launch `cmd.exe /d /s /c "chcp 65001>nul & <cmd>"`, streaming output through a channel.
pub fn spawn_command(cmd: &str, work_dir: &str, stdin: Arc<Mutex<Option<ChildStdin>>>) -> (mpsc::Receiver<ConsoleEvent>, u32) {
    let mut command = Command::new("cmd.exe");
    command.arg("/d").arg("/s").arg("/c");
    // Pass the whole command line as one raw argument. Letting Command build
    // the Windows command line would escape embedded quotes as \" which
    // cmd.exe does not understand; quoted arguments such as a branch name
    // would then reach git with the quote characters still attached.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.raw_arg(format!("\"chcp 65001>nul & {cmd}\""));
    }
    #[cfg(not(windows))]
    {
        command.arg(format!("chcp 65001>nul & {cmd}"));
    }
    spawn_stream(command, work_dir, stdin)
}

/// Run `git` directly with an argument vector, streaming output through the
/// console channel. Bypassing `cmd.exe` keeps user-supplied URLs and branch
/// names free of shell quoting and `%VAR%` expansion.
pub fn spawn_git(
    args: &[String],
    work_dir: &str,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
) -> (mpsc::Receiver<ConsoleEvent>, u32) {
    let mut command = Command::new(crate::git::find_git());
    command.args(args);
    spawn_stream(command, work_dir, stdin)
}

fn spawn_stream(
    mut command: Command,
    work_dir: &str,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
) -> (mpsc::Receiver<ConsoleEvent>, u32) {
    let (tx, rx) = mpsc::channel();
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("GIT_PAGER", "cat")
        .env("PAGER", "cat")
        .env("GIT_TERMINAL_PROMPT", "1")
        .env("GIT_FLUSH", "1")
        .env("TERM", "dumb");
    if !work_dir.is_empty() {
        command.current_dir(work_dir);
    }
    // GUI app: never flash a console window for the child process.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = match command.spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(ConsoleEvent::Failed(e.to_string()));
            return (rx, 0);
        }
    };
    let pid = child.id();
    if let Some(pipe) = child.stdin.take() {
        match stdin.lock() {
            Ok(mut slot) => *slot = Some(pipe),
            Err(poisoned) => *poisoned.into_inner() = Some(pipe),
        }
    }
    // Track how many output readers are still running. The waiter below must
    // not announce `Finished` while a reader can still deliver chunks, or Git
    // output can land after the console already printed its final status line
    // (or even after the next command started).
    let readers = Arc::new(AtomicUsize::new(0));
    let out_tx = tx.clone();
    if let Some(mut so) = child.stdout.take() {
        readers.fetch_add(1, Ordering::AcqRel);
        let done = readers.clone();
        std::thread::spawn(move || {
            use std::io::Read;
            let mut buf = [0u8; 2048];
            loop {
                match so.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if out_tx.send(ConsoleEvent::Chunk(buf[..n].to_vec(), false)).is_err() {
                            break;
                        }
                    }
                }
            }
            done.fetch_sub(1, Ordering::AcqRel);
        });
    }
    let err_tx = tx.clone();
    if let Some(mut se) = child.stderr.take() {
        readers.fetch_add(1, Ordering::AcqRel);
        let done = readers.clone();
        std::thread::spawn(move || {
            use std::io::Read;
            let mut buf = [0u8; 2048];
            loop {
                match se.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if err_tx.send(ConsoleEvent::Chunk(buf[..n].to_vec(), true)).is_err() {
                            break;
                        }
                    }
                }
            }
            done.fetch_sub(1, Ordering::AcqRel);
        });
    }
    std::thread::spawn(move || {
        let code = match child.wait() {
            Ok(status) => status.code().unwrap_or(-1),
            Err(_) => -1,
        };
        // Normally both pipes hit EOF immediately after the process exits. If
        // a detached grandchild inherited a pipe, do not hang forever waiting
        // for it: after a short drain window the UI stops listening anyway.
        let deadline = Instant::now() + Duration::from_millis(500);
        while readers.load(Ordering::Acquire) > 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        let _ = tx.send(ConsoleEvent::StdoutDone);
        let _ = tx.send(ConsoleEvent::Finished(code));
    });
    (rx, pid)
}

pub fn kill_tree(pid: u32) {
    let mut command = Command::new("taskkill");
    command.arg("/T").arg("/F").arg("/PID").arg(pid.to_string());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    if let Ok(mut child) = command.spawn() {
        let _ = child.wait();
    }
}
