//! Repository-specific safeguards for the team's ECHO-MOD repository.
//!
//! That repository ships `.githooks/pre-commit` and `.githooks/pre-push`
//! which forbid direct commits to `main` and pushes to `main`. The same rules
//! are mirrored here so the client can disable the buttons and refuse Console
//! commands before Git is started. The hooks stay the actual enforcement for
//! commands the parser does not understand (aliases, scripts, `-C`, ...).

use std::path::Path;

use crate::git;

pub const ECHO_MOD_PATH: &str =
    r"C:\Users\mww\Documents\My Games\ArmaReforgerWorkbench\addons\ECHO-MOD";
pub const ECHO_MOD_REMOTE: &str = "Echo-SGA/ECHO-MOD";
pub const HOOKS_DIR: &str = ".githooks";
pub const HOOKS_PATH: &str = ".githooks/";

pub const COMMIT_BLOCK: &str =
    "ECHO-MOD: direct commits to main are blocked. Switch to a feature branch first.";
pub const PUSH_BLOCK: &str = "ECHO-MOD: pushing to main is blocked.";

/// Result of [`ensure_hooks`], used to decide whether the user needs a notice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HookSetup {
    /// At least one hook file was restored from `HEAD`.
    pub restored: bool,
    /// `core.hooksPath` was missing or pointed somewhere else and was fixed.
    pub configured: bool,
    /// A hook is missing and could not be restored from `HEAD`.
    pub failed: bool,
}

/// Restore the tracked `.githooks` scripts and point the clone at them,
/// mirroring `SETUP_HOOKS.bat` (`git config --local core.hooksPath .githooks/`).
pub fn ensure_hooks(root: &str) -> HookSetup {
    let git = git::GitClient::new(root.to_string());
    let mut out = HookSetup::default();

    for hook in ["pre-commit", "pre-push"] {
        let path = Path::new(root).join(HOOKS_DIR).join(hook);
        if path.is_file() {
            continue;
        }
        let rel = format!("{HOOKS_DIR}/{hook}");
        if git.run_args(&["checkout", "HEAD", "--", &rel]).ok() && path.is_file() {
            out.restored = true;
        } else {
            out.failed = true;
        }
    }

    let current = git.run_args(&["config", "--local", "--get", "core.hooksPath"]);
    let current = if current.ok() {
        current.out.trim().to_string()
    } else {
        String::new()
    };
    let configured = current
        .trim_end_matches(['/', '\\'])
        .eq_ignore_ascii_case(HOOKS_PATH.trim_end_matches(['/', '\\']));
    if !configured
        && git
            .run_args(&["config", "--local", "core.hooksPath", HOOKS_PATH])
            .ok()
    {
        out.configured = true;
    }
    out
}

fn normalized(path: &str) -> String {
    path.trim()
        .trim_end_matches(['\\', '/'])
        .replace('/', "\\")
        .to_ascii_lowercase()
}

pub fn is_protected_path(path: &str) -> bool {
    !path.trim().is_empty() && normalized(path) == normalized(ECHO_MOD_PATH)
}

pub fn is_protected_remote(remote: &str) -> bool {
    let remote = remote.trim().trim_end_matches('/').to_ascii_lowercase();
    if remote.is_empty() {
        return false;
    }
    let remote = remote.strip_suffix(".git").unwrap_or(&remote);
    let remote = remote.trim_end_matches('/');
    let needle = ECHO_MOD_REMOTE.to_ascii_lowercase();
    // `https://host/Echo-SGA/ECHO-MOD`, `git@host:Echo-SGA/ECHO-MOD` and
    // `ssh://.../Echo-SGA/ECHO-MOD` all end with the team path, while forks
    // such as `ECHO-MOD-fork` do not.
    remote == needle
        || remote.ends_with(&format!("/{needle}"))
        || remote.ends_with(&format!(":{needle}"))
}

/// The repository is protected when it is opened from the known working copy
/// or when its `origin` points at the team repository (other clones).
pub fn is_protected_repo(path: &str, remote: &str) -> bool {
    is_protected_path(path) || is_protected_remote(remote)
}

/// True when `path` is `root` or a subdirectory of it.
pub fn path_is_inside(path: &str, root: &str) -> bool {
    let path = normalized(path);
    let root = normalized(root);
    !root.is_empty() && (path == root || path.starts_with(&(root + "\\")))
}

/// `git push` arguments (without the leading `push`) that would update the
/// remote `main` branch, either explicitly or by pushing the current branch.
pub fn push_reaches_main(args: &[String], current_branch: &str) -> bool {
    let mut push_all = false;
    let mut tags_only = false;
    let mut repo_option = false;
    let mut positional: Vec<&str> = Vec::new();
    let mut options_done = false;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if !options_done && arg == "--" {
            options_done = true;
            i += 1;
            continue;
        }
        if !options_done && arg.starts_with('-') && arg != "-" {
            match arg {
                "--all" | "--branches" | "--mirror" => push_all = true,
                "--tags" => tags_only = true,
                "--repo" => {
                    repo_option = true;
                    i += 2;
                    continue;
                }
                // Options whose value must not be mistaken for a refspec.
                "-o" | "--push-option" | "--receive-pack" | "--exec" => {
                    i += 2;
                    continue;
                }
                _ => {
                    if arg.starts_with("--repo=") {
                        repo_option = true;
                    }
                }
            }
            i += 1;
            continue;
        }
        positional.push(arg);
        i += 1;
    }

    if push_all {
        return true;
    }
    // Without `--repo` the first positional argument is the remote, not a
    // refspec.
    let refspecs: &[&str] = if repo_option || positional.is_empty() {
        &positional
    } else {
        &positional[1..]
    };
    if refspecs.is_empty() {
        // `--tags` alone does not update a branch.
        return !tags_only && current_branch == "main";
    }
    refspecs
        .iter()
        .any(|spec| refspec_targets_main(spec, current_branch))
}

fn refspec_targets_main(spec: &str, current_branch: &str) -> bool {
    let spec = spec.trim_start_matches('+');
    match spec.split_once(':') {
        Some((src, dst)) => {
            if dst.is_empty() {
                // Deleting `remote main`.
                return ref_is_main(src, current_branch);
            }
            let dst = dst.strip_prefix("refs/heads/").unwrap_or(dst);
            // `HEAD` on the remote is normally a symref to main.
            dst == "main" || dst == "HEAD"
        }
        None => ref_is_main(spec, current_branch),
    }
}

fn ref_is_main(src: &str, current_branch: &str) -> bool {
    let src = src.strip_prefix("refs/heads/").unwrap_or(src);
    src == "main" || (src == "HEAD" && current_branch == "main")
}

/// Split a Console line into the commands a shell would run, respecting
/// double quotes. `&&`, `||`, `;`, `|`, `&` and newlines are separators.
pub fn shell_segments(command: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut chars = command.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                quoted = !quoted;
                current.push(ch);
            }
            '&' | '|' | ';' | '\n' if !quoted => {
                if (ch == '&' || ch == '|') && chars.peek() == Some(&ch) {
                    chars.next();
                }
                let segment = current.trim();
                if !segment.is_empty() {
                    out.push(segment.to_string());
                }
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    let segment = current.trim();
    if !segment.is_empty() {
        out.push(segment.to_string());
    }
    out
}

/// Why a Console line must be refused in the protected repository, if it
/// invokes `git commit` on `main` or `git push` that would update `main`.
pub fn blocked_command(command: &str, current_branch: &str) -> Option<&'static str> {
    for segment in shell_segments(command) {
        let tokens = git::split_args(&segment);
        let Some(program) = tokens.first() else { continue };
        if !is_git_program(program) {
            continue;
        }

        let mut i = 1;
        let mut has_c = false;
        while i < tokens.len() {
            let token = tokens[i].as_str();
            if !token.starts_with('-') {
                break;
            }
            match token {
                // Commands aimed at another working directory are left to the
                // target repository's hooks.
                "-C" => {
                    has_c = true;
                    i += 2;
                }
                _ if token.starts_with("-C") && token.len() > 2 => {
                    has_c = true;
                    i += 1;
                }
                "-c" | "--git-dir" | "--work-tree" | "--namespace" | "--config-env"
                | "--super-prefix" | "--exec-path" => i += 2,
                _ => i += 1,
            }
        }
        if has_c {
            continue;
        }
        let Some(subcommand) = tokens.get(i).map(|s| s.to_ascii_lowercase()) else {
            continue;
        };
        let rest = &tokens[i + 1..];
        match subcommand.as_str() {
            "commit" if current_branch == "main" => return Some(COMMIT_BLOCK),
            "push" if push_reaches_main(rest, current_branch) => return Some(PUSH_BLOCK),
            _ => {}
        }
    }
    None
}

fn is_git_program(token: &str) -> bool {
    let token = token.to_ascii_lowercase();
    token == "git"
        || token == "git.exe"
        || token == "git.cmd"
        || token.ends_with("\\git.exe")
        || token.ends_with("/git.exe")
        || token.ends_with("\\git.cmd")
        || token.ends_with("/git.cmd")
}
