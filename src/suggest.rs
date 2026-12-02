//! The suggestion command list, from `src/GitSuggest.cs`.

use std::sync::OnceLock;

pub static COMMANDS: &[&str] = &[
    "git status",
    "git status -s",
    "git status -sb",
    "git add",
    "git add -A",
    "git add -u",
    "git add .",
    "git add -p",
    "git commit -m \"message\"",
    "git commit -am \"message\"",
    "git commit --amend",
    "git commit --amend --no-edit",
    "git log",
    "git log --oneline -20",
    "git log --oneline --graph --all --decorate",
    "git diff",
    "git diff --staged",
    "git diff --stat",
    "git pull",
    "git pull --rebase",
    "git pull --ff-only",
    "git push",
    "git push -u origin",
    "git push --force-with-lease",
    "git push --tags",
    "git fetch",
    "git fetch --all",
    "git fetch --prune",
    "git switch",
    "git switch -c",
    "git switch -",
    "git checkout",
    "git checkout -b",
    "git branch",
    "git branch -a",
    "git branch -vv",
    "git branch -d",
    "git branch -m",
    "git merge",
    "git merge --abort",
    "git merge --continue",
    "git rebase",
    "git rebase -i HEAD~3",
    "git rebase --abort",
    "git rebase --continue",
    "git stash",
    "git stash pop",
    "git stash list",
    "git stash apply",
    "git stash drop",
    "git restore",
    "git restore --staged",
    "git restore --source=",
    "git reset",
    "git reset --soft HEAD~1",
    "git reset --hard HEAD~1",
    "git revert",
    "git remote -v",
    "git remote add origin",
    "git remote set-url origin",
    "git remote show origin",
    "git clone",
    "git init",
    "git config --global user.name",
    "git config --global user.email",
    "git config --list",
    "git tag",
    "git tag -a",
    "git tag -d",
    "git blame",
    "git grep",
    "git show",
    "git help",
    "git help -a",
    "git reflog",
    "git cherry-pick",
    "git cherry-pick --abort",
    "git clean -n",
    "git clean -fd",
    "git log --follow",
    "git log -S",
    "git log --author=",
    "git diff --name-only",
    "git show --stat",
    "git rev-parse HEAD",
    "git rev-parse --abbrev-ref HEAD",
    "git shortlog -sn",
    "git describe --tags",
    "git ls-files",
    "git check-ignore -v",
    "git rm",
    "git rm --cached",
    "git mv",
    "git worktree add",
    "git bisect start",
    "git submodule update --init",
    "git gc",
    "git fsck",
    "cd",
    "clear",
    "cls",
];

static LOWER: OnceLock<Vec<String>> = OnceLock::new();

/// Commands that start with the text already typed, best first.
pub fn matches(input: &str, max: usize) -> Vec<String> {
    let text = input.trim_start();
    if text.is_empty() {
        return Vec::new();
    }
    if text.contains('|') || text.contains('>') || text.contains('"') {
        return Vec::new();
    }
    let lower = text.to_lowercase();
    let git_like = lower.starts_with("git") || "git".starts_with(&lower);
    let local_like = "cd".starts_with(&lower) || "clear".starts_with(&lower) || "cls".starts_with(&lower);
    if !git_like && !local_like {
        return Vec::new();
    }
    let needle = text.trim_end().to_lowercase();
    let lower_cmds = LOWER.get_or_init(|| COMMANDS.iter().map(|c| c.to_lowercase()).collect());
    let mut out = Vec::new();
    for (i, cmd) in lower_cmds.iter().enumerate() {
        if cmd.starts_with(&needle) {
            out.push(COMMANDS[i].to_string());
            if out.len() >= max {
                break;
            }
        }
    }
    out
}
