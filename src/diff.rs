//! Diff line classification, from `src/DiffView.cs`.

use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffKind {
    Text = 1,
    Added = 2,
    Removed = 3,
    Hunk = 4,
    Meta = 5,
    Commit = 6,
}

impl DiffKind {
    pub fn color(self) -> u32 {
        match self {
            DiffKind::Text => theme::c_text(),
            DiffKind::Added => theme::c_green(),
            DiffKind::Removed => theme::c_red(),
            DiffKind::Hunk => theme::c_accent(),
            DiffKind::Meta => theme::c_muted(),
            DiffKind::Commit => theme::c_yellow(),
        }
    }
}

pub const MAX_LINES: usize = 6000;

pub fn classify(line: &str) -> DiffKind {
    // A context line inside a hunk can itself start with `@@`; only the
    // `@@ -old +new @@` header shape should be highlighted as a hunk.
    if line.starts_with("@@ ") || line.starts_with("@@-") || line.starts_with("@@@") {
        return DiffKind::Hunk;
    }
    if line.starts_with("diff --git") {
        return DiffKind::Commit;
    }
    if line.starts_with("+++") || line.starts_with("---") {
        return DiffKind::Meta;
    }
    if line.starts_with('+') {
        return DiffKind::Added;
    }
    if line.starts_with('-') {
        return DiffKind::Removed;
    }
    if line.starts_with("commit ") {
        return DiffKind::Commit;
    }
    if line.starts_with("Author:")
        || line.starts_with("AuthorDate:")
        || line.starts_with("Commit:")
        || line.starts_with("CommitDate:")
        || line.starts_with("Date:")
        || line.starts_with("index ")
        || line.starts_with("new file")
        || line.starts_with("deleted file")
        || line.starts_with("old mode")
        || line.starts_with("new mode")
        || line.starts_with("similarity")
        || line.starts_with("rename ")
        || line.starts_with("copy ")
        || line.starts_with("Binary files")
    {
        return DiffKind::Meta;
    }
    DiffKind::Text
}

#[derive(Clone, Debug)]
pub struct DiffLine {
    pub text: String,
    pub kind: DiffKind,
}

/// Parses a git diff into displayable, colored lines (capped at 6000).
pub fn parse_diff(diff: &str) -> Vec<DiffLine> {
    let normalized = diff.replace("\r\n", "\n").replace('\r', "\n");
    let raw: Vec<&str> = normalized.split('\n').collect();
    let mut n = raw.len();
    let truncated = n > MAX_LINES;
    if truncated {
        n = MAX_LINES;
    }
    let mut lines = Vec::with_capacity(n);
    // Inside a hunk, `+`/`-` always mean added/removed content, even when the
    // text starts with `++`/`--` (which would otherwise look like a file
    // header). Hunk state makes the classification unambiguous.
    let mut in_hunk = false;
    for line in raw.iter().take(n) {
        let kind = if in_hunk {
            if line.starts_with("@@ ") || line.starts_with("@@-") || line.starts_with("@@@") {
                DiffKind::Hunk
            } else if line.starts_with("diff --git") || line.starts_with("commit ") {
                in_hunk = false;
                classify(line)
            } else if line.starts_with('+') {
                DiffKind::Added
            } else if line.starts_with('-') {
                DiffKind::Removed
            } else if line.starts_with('\\') {
                DiffKind::Meta
            } else {
                DiffKind::Text
            }
        } else {
            let kind = classify(line);
            if kind == DiffKind::Hunk {
                in_hunk = true;
            }
            kind
        };
        lines.push(DiffLine { text: (*line).to_string(), kind });
    }
    if truncated {
        if let Some(last) = lines.last_mut() {
            last.text = format!("\u{2026} diff truncated, {} more lines", raw.len() - MAX_LINES);
            last.kind = DiffKind::Meta;
        }
    }
    lines
}
