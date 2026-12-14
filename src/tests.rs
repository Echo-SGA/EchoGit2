//! Core test harness: all non-UI functionality (git layer, diff parsing,
//! conflict parsing, console/ANSI handling, suggestions, settings helpers and
//! the generated guide data).
//!
//! Run with `cargo test` or `.\run-tests.ps1`.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::conflict::{self, Choice, ConflictDoc, EncodingKind, LineKind};
use crate::branches::{self, BranchSort};
use crate::app::{cd_argument, clone_folder_name, doc_line_width, ChangeRow, DocView};
use crate::console::{redact_command, Console, OUTPUT_CAP};
use crate::diff::{self, DiffKind};
use crate::git::{self, BranchInfo, ChangeItem, GitClient, RepoStatus};
use crate::help::{self, Style, Visual};
use crate::policy;
use crate::settings;
use crate::suggest;
use crate::theme;
use crate::ui::char_index;
use crate::update;

// ---------------------------------------------------------------- change items

#[test]
fn change_item_flags_mirror_git_status_letters() {
    let untracked = ChangeItem { path: "a.txt".into(), x: '?', y: '?', ..Default::default() };
    assert!(untracked.untracked());
    assert!(!untracked.staged());
    // Untracked rows count as unstaged for the "x unstaged" counters.
    assert!(untracked.unstaged());
    assert_eq!(untracked.display_code(), '?');

    let added = ChangeItem { path: "b.txt".into(), x: 'A', y: '.', ..Default::default() };
    assert!(added.staged());
    assert!(!added.unstaged());
    assert_eq!(added.display_code(), 'A');

    let modified = ChangeItem { path: "c.txt".into(), x: '.', y: 'M', ..Default::default() };
    assert!(!modified.staged());
    assert!(modified.unstaged());
    assert_eq!(modified.display_code(), 'M');

    let both = ChangeItem { path: "d.txt".into(), x: 'M', y: 'M', ..Default::default() };
    assert!(both.staged() && both.unstaged());
    assert_eq!(both.display_code(), 'M');

    let conflicted = ChangeItem { path: "e.txt".into(), x: 'U', y: 'U', ..Default::default() };
    assert!(conflicted.conflicted());
    assert_eq!(conflicted.display_code(), 'U');
}

#[test]
fn repo_status_counts_group_changes() {
    let mut st = RepoStatus::default();
    st.items = vec![
        ChangeItem { x: 'A', y: '.', ..Default::default() },
        ChangeItem { x: '.', y: 'M', ..Default::default() },
        ChangeItem { x: '?', y: '?', ..Default::default() },
        ChangeItem { x: 'U', y: 'U', ..Default::default() },
    ];
    assert_eq!(st.staged_count(), 2); // A plus the U conflict row
    assert_eq!(st.unstaged_count(), 3); // M, the untracked row and the conflict row
    assert_eq!(st.conflicted_count(), 1);
}

// ---------------------------------------------------------------- diff parsing

#[test]
fn diff_classification_matches_original_rules() {
    assert_eq!(diff::classify("@@ -1,2 +1,2 @@"), DiffKind::Hunk);
    assert_eq!(diff::classify("diff --git a/x b/x"), DiffKind::Commit);
    assert_eq!(diff::classify("commit abc123"), DiffKind::Commit);
    assert_eq!(diff::classify("+++ b/x"), DiffKind::Meta);
    assert_eq!(diff::classify("--- a/x"), DiffKind::Meta);
    assert_eq!(diff::classify("+new line"), DiffKind::Added);
    assert_eq!(diff::classify("-old line"), DiffKind::Removed);
    assert_eq!(diff::classify("index abb..def 100644"), DiffKind::Meta);
    assert_eq!(diff::classify("Author: Someone"), DiffKind::Meta);
    assert_eq!(diff::classify("new file mode 100644"), DiffKind::Meta);
    assert_eq!(diff::classify("Binary files a/x and b/x differ"), DiffKind::Meta);
    assert_eq!(diff::classify(" plain context"), DiffKind::Text);
    assert_eq!(diff::classify("@@context line"), DiffKind::Text);

    assert_eq!(DiffKind::Added.color(), theme::c_green());
    assert_eq!(DiffKind::Removed.color(), theme::c_red());
    assert_eq!(DiffKind::Hunk.color(), theme::c_accent());
}

#[test]
fn parse_diff_classifies_hunk_content_before_headers() {
    let text = "--- a/x\n+++ b/x\n@@ -1,3 +1,3 @@\n---removed\n+++added\n@@context\n";
    let lines = diff::parse_diff(text);
    let by_text = |needle: &str| {
        lines
            .iter()
            .find(|line| line.text == needle)
            .unwrap_or_else(|| panic!("{needle} missing from diff"))
            .kind
    };
    assert_eq!(by_text("---removed"), DiffKind::Removed);
    assert_eq!(by_text("+++added"), DiffKind::Added);
    assert_eq!(by_text("@@context"), DiffKind::Text);
    assert_eq!(by_text("--- a/x"), DiffKind::Meta);
    assert_eq!(by_text("+++ b/x"), DiffKind::Meta);
}

#[test]
fn parse_diff_normalizes_newlines_and_keeps_color_kinds() {
    let text = "diff --git a/a b/a\r\nindex 1..2 100644\r\n--- a/a\r\n+++ b/a\r\n@@ -1 +1 @@\r\n-old\r\n+new\r\n";
    let lines = diff::parse_diff(text);
    assert_eq!(lines.len(), 8); // trailing empty line after the final newline
    assert_eq!(lines[0].kind, DiffKind::Commit);
    assert_eq!(lines[4].kind, DiffKind::Hunk);
    assert_eq!(lines[5].text, "-old");
    assert_eq!(lines[5].kind, DiffKind::Removed);
    assert_eq!(lines[6].text, "+new");
    assert_eq!(lines[6].kind, DiffKind::Added);
}

#[test]
fn parse_diff_caps_at_six_thousand_lines() {
    let mut text = String::new();
    for i in 0..6100 {
        text.push_str(&format!("+line {i}\n"));
    }
    let lines = diff::parse_diff(&text);
    assert_eq!(lines.len(), diff::MAX_LINES);
    let last = lines.last().unwrap();
    assert_eq!(last.kind, DiffKind::Meta);
    assert!(last.text.contains("diff truncated"));
}

// ---------------------------------------------------------------- suggestions

#[test]
fn suggestion_prefix_filtering() {
    let hits = suggest::matches("git sta", 3);
    assert_eq!(hits.len(), 3);
    assert!(hits.iter().all(|s| s.to_lowercase().starts_with("git sta")));
    assert_eq!(hits[0], "git status");

    assert!(suggest::matches("", 10).is_empty());
    assert!(suggest::matches("ls", 10).is_empty());
    assert!(suggest::matches("git log | head", 10).is_empty());
    assert!(suggest::matches("git log > out.txt", 10).is_empty());

    let local = suggest::matches("cl", 10);
    assert!(local.contains(&"clear".to_string()) || local.contains(&"cls".to_string()));

    let all_git = suggest::matches("git", 10_000);
    assert!(all_git.len() > 50);
    assert!(all_git.iter().all(|s| s.starts_with("git")));
}

// ---------------------------------------------------------------- console / ANSI

#[test]
fn console_plain_text_and_newlines() {
    let mut c = Console::default();
    c.apply_chunk("hello", false);
    assert_eq!(c.lines.len(), 1);
    assert_eq!(c.lines[0].text(), "hello");
    assert_eq!(c.lines[0].runs[0].1, theme::c_text());

    c.apply_chunk(" world\nsecond", false);
    assert_eq!(c.lines.len(), 2);
    assert_eq!(c.lines[0].text(), "hello world");
    assert_eq!(c.lines[1].text(), "second");
}

#[test]
fn console_ansi_colors_and_reset() {
    let mut c = Console::default();
    c.apply_chunk("plain \x1b[31mred\x1b[0m \x1b[32mgreen\x1b[0m", false);
    assert_eq!(c.lines[0].text(), "plain red green");
    let runs = &c.lines[0].runs;
    assert!(runs.iter().any(|(t, col)| t == "red" && *col == theme::c_red()));
    assert!(runs.iter().any(|(t, col)| t == "green" && *col == theme::c_green()));
    assert!(runs.iter().any(|(t, col)| t == "plain " && *col == theme::c_text()));
}

#[test]
fn console_carriage_return_overwrites_current_line() {
    let mut c = Console::default();
    c.apply_chunk("downloading 10%\rdownloading 100%", false);
    assert_eq!(c.lines.len(), 1);
    assert_eq!(c.lines[0].text(), "downloading 100%");

    let mut c = Console::default();
    c.apply_chunk("one\r\ntwo", false);
    assert_eq!(c.lines.len(), 2);
    assert_eq!(c.lines[0].text(), "one");
    assert_eq!(c.lines[1].text(), "two");
}

#[test]
fn console_backspace_and_stderr_base_color() {
    let mut c = Console::default();
    c.apply_chunk("abc\u{8}\u{8}", false);
    assert_eq!(c.lines[0].text(), "a");

    let mut err = Console::default();
    err.apply_chunk("bad", true);
    assert_eq!(err.lines[0].runs[0].1, theme::c_console_stderr());
}

#[test]
fn console_utf8_split_across_reads_is_preserved() {
    let mut c = Console::default();
    let text = "привет, мир";
    for byte in text.as_bytes() {
        // Simulate a pipe whose 2048-byte reads land inside a UTF-8 symbol.
        c.apply_bytes(std::slice::from_ref(byte), false);
    }
    c.finish_stream();
    assert_eq!(c.lines[0].text(), text);
    assert!(!c.lines[0].text().contains('\u{fffd}'));
}

#[test]
fn console_ansi_and_crlf_split_across_reads() {
    let mut c = Console::default();
    c.apply_bytes(b"a\x1b[3", false);
    c.apply_bytes(b"1mred\x1b[0m\r", false);
    c.apply_bytes(b"\nb", false);
    c.finish_stream();
    assert_eq!(c.lines.len(), 2);
    assert_eq!(c.lines[0].text(), "ared");
    assert!(c
        .lines[0]
        .runs
        .iter()
        .any(|(t, col)| t == "red" && *col == theme::c_red()));
    assert_eq!(c.lines[1].text(), "b");
}

#[test]
fn console_finishes_a_truncated_utf8_tail() {
    let mut c = Console::default();
    // First two bytes of a three-byte symbol never receive the third one.
    c.apply_bytes(&"€".as_bytes()[..2], false);
    c.finish_stream();
    assert_eq!(c.lines[0].text(), "\u{fffd}");
}

#[test]
fn console_ansi_color_survives_a_chunk_boundary() {
    let mut c = Console::default();
    c.apply_chunk("\x1b[31mred", false);
    c.apply_chunk(" text", false);
    assert_eq!(c.lines[0].text(), "red text");
    assert_eq!(c.lines[0].runs.len(), 1);
    assert_eq!(c.lines[0].runs[0].1, theme::c_red());

    // A reset returns the following text to the normal colour.
    c.apply_chunk("\x1b[0m plain", false);
    assert_eq!(c.lines[0].text(), "red text plain");
    let last = c.lines[0].runs.last().unwrap();
    assert_eq!(last.0, " plain");
    assert_eq!(last.1, theme::c_text());
}

#[test]
fn console_plain_text_still_works_through_apply_chunk() {
    // The public text entry point used by the rest of the app and tests must
    // keep working unchanged.
    let mut c = Console::default();
    c.apply_chunk("ok\n", false);
    c.apply_chunk("done", false);
    assert_eq!(c.lines.len(), 2);
    assert_eq!(c.lines[0].text(), "ok");
    assert_eq!(c.lines[1].text(), "done");
}

#[test]
fn console_preserves_quoted_arguments() {
    let repo = TempRepo::new("console-quotes");
    init_repo(&repo);
    let git = repo.git();
    repo.write("a.txt", "a\n");
    assert!(git.stage("a.txt").ok());
    assert!(git.run_args(&["commit", "-m", "base"]).ok());

    let stdin = std::sync::Arc::new(std::sync::Mutex::new(None));
    let (rx, _pid) = crate::console::spawn_command(
        "git rev-parse --verify \"HEAD\"",
        &repo.dir.to_string_lossy(),
        stdin,
    );
    let mut code = None;
    loop {
        match rx.recv_timeout(std::time::Duration::from_secs(10)) {
            Ok(crate::console::ConsoleEvent::Finished(c)) => {
                code = Some(c);
                break;
            }
            Ok(crate::console::ConsoleEvent::Failed(err)) => panic!("spawn failed: {err}"),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    assert_eq!(
        code,
        Some(0),
        "quoted HEAD must reach git without the quote characters"
    );
}

#[test]
fn console_spawn_git_runs_without_shell() {
    let repo = TempRepo::new("console-git-direct");
    init_repo(&repo);
    let stdin = std::sync::Arc::new(std::sync::Mutex::new(None));
    let args = vec!["status".to_string(), "--porcelain".to_string()];
    let (rx, _pid) = crate::console::spawn_git(
        &args,
        &repo.dir.to_string_lossy(),
        stdin,
    );
    let mut code = None;
    loop {
        match rx.recv_timeout(std::time::Duration::from_secs(10)) {
            Ok(crate::console::ConsoleEvent::Finished(c)) => {
                code = Some(c);
                break;
            }
            Ok(crate::console::ConsoleEvent::Failed(err)) => panic!("spawn failed: {err}"),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    assert_eq!(code, Some(0), "direct git status should succeed");
}

#[test]
fn console_finished_is_sent_after_every_output_chunk() {
    let stdin = std::sync::Arc::new(std::sync::Mutex::new(None));
    let dir = std::env::temp_dir();
    let (rx, _pid) = crate::console::spawn_command(
        "for /L %i in (1,1,3000) do @echo 0123456789abcdefghijklmnopqrstuvwxyz%i",
        &dir.to_string_lossy(),
        stdin,
    );
    let mut chunks = 0usize;
    let mut finished = false;
    let mut chunk_after_finished = false;
    loop {
        match rx.recv_timeout(std::time::Duration::from_secs(15)) {
            Ok(crate::console::ConsoleEvent::Chunk(_, _)) => {
                if finished {
                    chunk_after_finished = true;
                }
                chunks += 1;
            }
            Ok(crate::console::ConsoleEvent::Finished(code)) => {
                assert_eq!(code, 0);
                finished = true;
            }
            Ok(crate::console::ConsoleEvent::Failed(err)) => panic!("spawn failed: {err}"),
            Ok(crate::console::ConsoleEvent::StdoutDone) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                panic!("timed out waiting for console command");
            }
        }
    }
    assert!(finished, "console command never reported Finished");
    assert!(chunks > 0, "console command produced no output");
    assert!(
        !chunk_after_finished,
        "output arrived after the console command was marked finished"
    );
}

#[test]
fn console_redacts_embedded_credentials() {
    assert_eq!(
        redact_command("git clone https://user:secret@host/repo.git"),
        "git clone https://user:***@host/repo.git"
    );
    assert_eq!(
        redact_command("git clone https://ghp_token@host/repo.git"),
        "git clone https://***@host/repo.git"
    );
    assert_eq!(
        redact_command("git clone git@host:user/repo.git"),
        "git clone git@host:user/repo.git"
    );
    assert_eq!(
        redact_command("echo https://host/a@b/c"),
        "echo https://host/a@b/c"
    );
    assert_eq!(redact_command("cd /tmp && echo hi"), "cd /tmp && echo hi");
}

#[test]
fn cached_console_and_diff_colors_follow_theme_changes() {
    let old = theme::Palette::DEFAULT;
    let new = theme::Palette::FREEZING_WHITE;

    let mut console = Console::default();
    console.write_line("plain", old.text);
    console.write_line("error", old.red);
    console.recolor(&old, &new);
    assert_eq!(console.lines[0].runs[0].1, new.text);
    assert_eq!(console.lines[1].runs[0].1, new.red);

    let mut doc = DocView::message("message", old.muted);
    doc.recolor(&old, &new);
    assert_eq!(doc.lines[0].color, new.muted);

    assert_eq!(theme::remap_cached_color(0x123456, &old, &new), 0x123456);
}

#[test]
fn console_trim_drops_old_output_and_keeps_the_tail() {
    let mut c = Console::default();
    let chunk = "line 0123456789\n".repeat(1_000);
    for _ in 0..60 {
        c.apply_chunk(&chunk, false);
    }
    assert!(c.chars <= OUTPUT_CAP, "console kept {} chars", c.chars);
    let last = c
        .lines
        .iter()
        .rev()
        .map(|line| line.text())
        .find(|text| !text.is_empty());
    assert_eq!(last.as_deref(), Some("line 0123456789"));

    let mut long = Console::default();
    long.apply_chunk(&"x".repeat(OUTPUT_CAP + 10_000), false);
    assert_eq!(long.chars, OUTPUT_CAP + 10_000 - 120_000);
    assert_eq!(long.lines[0].text().chars().count(), long.chars);
}

#[test]
fn console_history_dedupes_and_navigates() {
    let mut c = Console::default();
    c.add_history("git status");
    c.add_history("git status");
    c.add_history("git log");
    assert_eq!(c.history.len(), 2);
    c.input.set_text("draft");
    c.history_prev();
    assert_eq!(c.input.text, "git log");
    c.history_prev();
    assert_eq!(c.input.text, "git status");
    c.history_next();
    assert_eq!(c.input.text, "git log");
    c.history_next();
    assert_eq!(c.input.text, "draft");
}

// ---------------------------------------------------------------- conflicts

#[test]
fn conflict_document_parses_two_sided_region() {
    let mut doc = ConflictDoc::default();
    doc.lines = vec![
        "before".into(),
        "<<<<<<< HEAD".into(),
        "ours".into(),
        "=======".into(),
        "theirs".into(),
        ">>>>>>> feature".into(),
        "after".into(),
    ];
    doc.parse();
    assert_eq!(doc.regions.len(), 1);
    let r = &doc.regions[0];
    assert_eq!((r.start_line, r.sep_line, r.end_line), (1, 3, 5));
    assert_eq!(r.current_label, "HEAD");
    assert_eq!(r.incoming_label, "feature");
    assert!(!r.malformed);
    assert!(doc.has_conflict_markers());
}

#[test]
fn conflict_document_parses_diff3_base_block() {
    let mut doc = ConflictDoc::default();
    doc.lines = vec![
        "<<<<<<< ours".into(),
        "a".into(),
        "||||||| base".into(),
        "b".into(),
        "=======".into(),
        "c".into(),
        ">>>>>>> theirs".into(),
    ];
    doc.parse();
    assert_eq!(doc.regions.len(), 1);
    assert_eq!(doc.regions[0].base_line, Some(2));
    assert!(!doc.regions[0].malformed);
}

#[test]
fn conflict_document_flags_missing_separator() {
    let mut doc = ConflictDoc::default();
    doc.lines = vec!["<<<<<<< HEAD".into(), "ours".into(), ">>>>>>> other".into()];
    doc.parse();
    assert_eq!(doc.regions.len(), 1);
    assert!(doc.regions[0].malformed);
}

#[test]
fn conflict_markers_with_unicode_labels_do_not_panic() {
    let mut doc = ConflictDoc::default();
    doc.lines = vec![
        "<<<<<<<ВЕТКА".into(),
        "ours".into(),
        "=======".into(),
        "theirs".into(),
        ">>>>>>>ИХ".into(),
    ];
    doc.parse();
    assert_eq!(doc.regions.len(), 1);
    assert_eq!(doc.regions[0].current_label, "ВЕТКА");
    assert_eq!(doc.regions[0].incoming_label, "ИХ");
}

#[test]
fn conflict_markers_accept_non_default_marker_size() {
    let mut doc = ConflictDoc::default();
    doc.lines = vec![
        "<<<<<<<< mine".into(),
        "ours".into(),
        "========".into(),
        "theirs".into(),
        ">>>>>>>> theirs".into(),
    ];
    doc.parse();
    assert_eq!(doc.regions.len(), 1);
    assert_eq!(doc.regions[0].current_label, "mine");
    assert_eq!(doc.regions[0].incoming_label, "theirs");
}

#[test]
fn conflict_paint_classifies_sides_and_truncates() {
    let lines: Vec<String> = [
        "ctx",
        "<<<<<<< HEAD",
        "ours",
        "||||||| base",
        "base",
        "=======",
        "theirs",
        ">>>>>>> other",
        "tail",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let kinds = conflict::classify_for_paint(&lines);
    assert_eq!(kinds[0], LineKind::Plain);
    assert_eq!(kinds[1], LineKind::OpenMarker);
    assert_eq!(kinds[2], LineKind::Current);
    assert_eq!(kinds[3], LineKind::BaseMarker);
    assert_eq!(kinds[4], LineKind::Base);
    assert_eq!(kinds[5], LineKind::SepMarker);
    assert_eq!(kinds[6], LineKind::Incoming);
    assert_eq!(kinds[7], LineKind::CloseMarker);
    assert_eq!(kinds[8], LineKind::Plain);

    let painted = conflict::paint_lines(&lines, 4);
    assert_eq!(painted.len(), 5);
    assert_eq!(painted[4].kind, LineKind::Info);
    assert!(painted[4].text.contains("truncated"));
}

#[test]
fn conflict_cp1251_roundtrip_and_binary_detection() {
    let text = "Привет, мир!";
    let bytes = conflict::encode_cp1251(text);
    assert_eq!(conflict::decode_cp1251(&bytes), text);
    assert!(bytes.len() < text.len()); // one byte per Cyrillic character

    assert!(conflict::looks_binary("abc\0def"));
    assert!(!conflict::looks_binary("plain text\nwith lines"));
    assert!(!conflict::looks_binary(""));
}

#[test]
fn conflict_doc_defaults_are_text_and_utf8() {
    let doc = ConflictDoc::default();
    assert_eq!(doc.encoding_kind(), EncodingKind::Utf8);
    assert!(doc.regions.is_empty());
    assert!(!doc.binary);
}

#[test]
fn conflict_editor_text_preserves_trailing_newlines() {
    let mut doc = ConflictDoc::default();
    doc.load_from_text("a\r\nb\r\n");
    assert_eq!(doc.editor_text(), "a\nb\n");

    doc.set_text("a\nb\nc\n");
    assert_eq!(doc.final_text(), "a\r\nb\r\nc\r\n");

    // Removing the trailing newline must actually remove it.
    doc.set_text("a\nb");
    assert_eq!(doc.final_text(), "a\r\nb");

    doc.set_text("");
    assert_eq!(doc.final_text(), "");
}

#[test]
fn conflict_load_preserves_original_encoding_on_save() {
    let repo = TempRepo::new("conflict-encoding");
    init_repo(&repo);
    let root = repo.dir.to_string_lossy().to_string();
    let git = repo.git();

    let bom = b"\xEF\xBB\xBF<<<<<<< HEAD\r\nours\r\n=======\r\ntheirs\r\n>>>>>>> x\r\n";
    std::fs::write(repo.path("bom.txt"), bom).unwrap();
    let mut doc = ConflictDoc::default();
    assert!(doc.load(&git, &root, "bom.txt"));
    assert_eq!(doc.encoding_kind(), EncodingKind::Utf8Bom);
    doc.save().expect("save UTF-8 BOM file");
    assert_eq!(std::fs::read(repo.path("bom.txt")).unwrap(), bom);

    let text = "<<<<<<< HEAD\r\nнаши\r\n=======\r\nчужие\r\n>>>>>>> x\r\n";
    let mut utf16 = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        utf16.extend_from_slice(&unit.to_le_bytes());
    }
    std::fs::write(repo.path("utf16.txt"), &utf16).unwrap();
    let mut doc16 = ConflictDoc::default();
    assert!(doc16.load(&git, &root, "utf16.txt"));
    assert_eq!(doc16.encoding_kind(), EncodingKind::Utf16);
    doc16.save().expect("save UTF-16 file");
    assert_eq!(std::fs::read(repo.path("utf16.txt")).unwrap(), utf16);

    let ansi = conflict::encode_cp1251("<<<<<<< HEAD\r\nПривет\r\n=======\r\nПока\r\n>>>>>>> x\r\n");
    std::fs::write(repo.path("ansi.txt"), &ansi).unwrap();
    let mut doc_ansi = ConflictDoc::default();
    assert!(doc_ansi.load(&git, &root, "ansi.txt"));
    assert_eq!(doc_ansi.encoding_kind(), EncodingKind::Ansi);
    doc_ansi.save().expect("save ANSI file");
    assert_eq!(std::fs::read(repo.path("ansi.txt")).unwrap(), ansi);
}

// ---------------------------------------------------------------- settings

#[test]
fn settings_file_name_handles_windows_and_posix_paths() {
    assert_eq!(settings::file_name("C:\\work\\repo\\"), "repo");
    assert_eq!(settings::file_name("C:/work/repo"), "repo");
    assert_eq!(settings::file_name("/home/me/repo"), "repo");
    assert_eq!(settings::file_name("repo"), "repo");
    assert_eq!(settings::file_name("C:\\"), "");
    assert_eq!(settings::file_name(""), "");
}

#[test]
fn settings_defaults_are_empty() {
    let s = settings::Settings::default();
    assert_eq!(s.width, None);
    assert_eq!(s.height, None);
    assert!(!s.maximized);
    assert_eq!(s.split, None);
    assert!(s.help_lang.is_empty());
    assert_eq!(s.last_repo, None);
    assert_eq!(s.theme, theme::ThemeKind::Default);
    assert_eq!(s.custom_theme, theme::Palette::DEFAULT);
    assert!(s.auto_update);
    assert!(s.refresh_on_focus);
    assert!(!s.layout_saved);
}

#[test]
fn themes_and_roles_round_trip() {
    for kind in theme::ThemeKind::ALL {
        assert_eq!(theme::ThemeKind::from_key(kind.key()), Some(kind));
    }
    for role in theme::ThemeRole::ALL {
        assert_eq!(theme::ThemeRole::from_key(role.key()), Some(*role));
        let mut palette = theme::Palette::DEFAULT;
        role.set(&mut palette, 0x123456);
        assert_eq!(role.get(&palette), 0x123456);
    }
    assert_eq!(
        theme::Palette::for_theme(theme::ThemeKind::Blackout, theme::Palette::DEFAULT),
        theme::Palette::BLACKOUT
    );
    assert_eq!(
        theme::Palette::for_theme(theme::ThemeKind::Custom, theme::Palette::FREEZING_WHITE),
        theme::Palette::FREEZING_WHITE
    );
}

#[test]
fn update_version_comparison_handles_common_forms() {
    assert!(update::is_newer("1.10.0", "1.9.9"));
    assert!(update::is_newer("2.0.0", "1.99.99"));
    assert!(update::is_newer("1.4.2", "1.4.1"));
    assert!(update::is_newer("v1.5.0", "1.4.1"));
    assert!(update::is_newer("1.4.1.1", "1.4.1"));
    assert!(!update::is_newer("1.4.1", "1.4.1"));
    assert!(!update::is_newer("1.4.0", "1.4.1"));
    assert!(!update::is_newer("0.9.0", "1.0.0"));
}

// ---------------------------------------------------------------- help data

#[test]
fn help_guide_has_all_chapters_in_both_languages() {
    let en = help::help_data::ENGLISH;
    let ru = help::help_data::RUSSIAN;
    assert_eq!(en.len(), 18);
    assert_eq!(ru.len(), 18);

    for (i, (a, b)) in en.iter().zip(ru.iter()).enumerate() {
        // Chapter numbers are 0-based in the original guide data.
        assert_eq!(a.number, i as i32);
        assert_eq!(b.number, i as i32);
        assert!(!a.title.is_empty());
        assert!(!b.title.is_empty());
        assert!(!a.caption.is_empty());
        assert!(!b.caption.is_empty());
        // Every chapter must have some body text, and both languages stay in sync.
        assert!(!a.blocks.is_empty(), "chapter {} has no body", a.number);
        assert!(!b.blocks.is_empty(), "chapter {} has no body", b.number);
        assert_eq!(a.blocks.len(), b.blocks.len(), "chapter {} block count", a.number);
    }

    let en_blocks: usize = en.iter().map(|c| c.blocks.len()).sum();
    let ru_blocks: usize = ru.iter().map(|c| c.blocks.len()).sum();
    assert_eq!(en_blocks, ru_blocks);
    assert!(en_blocks > 100);
}

#[test]
fn help_search_is_case_insensitive_and_matches_all_words() {
    assert!(help::matches_query("git push origin main", "PUSH"));
    assert!(help::matches_query("git push origin main", "git push"));
    assert!(!help::matches_query("git push origin main", "git pull"));
    assert!(help::matches_query("Ветки и слияния", "ВЕТКИ"));
    assert!(help::matches_query("anything", "  "));
}

#[test]
fn help_search_finds_chapters_and_first_block() {
    let chapters = help::help_data::ENGLISH;
    assert_eq!(help::matching_chapters(chapters, "worktree"), vec![17]);
    assert!(help::chapter_match_count(&chapters[17], "worktree") >= 1);
    assert!(help::first_matching_block(&chapters[17], "worktree").is_some());

    let hits = help::matching_chapters(chapters, "push");
    assert!(hits.contains(&16));
    assert!(!hits.contains(&17));
    assert_eq!(help::matching_chapters(chapters, "").len(), chapters.len());

    let ru = help::help_data::RUSSIAN;
    assert!(help::matching_chapters(ru, "ВЕТКИ").contains(&6));
}

#[test]
fn help_guide_covers_every_visual_and_style() {
    let mut visuals = std::collections::HashSet::new();
    let mut styles = std::collections::HashSet::new();
    for chapter in help::help_data::ENGLISH {
        visuals.insert(format!("{:?}", chapter.visual));
        for block in chapter.blocks {
            styles.insert(format!("{:?}", block.style));
            if block.style != Style::Spacer {
                assert!(!block.text.trim().is_empty(), "empty {:?} block", block.style);
            }
        }
    }
    for v in [
        Visual::SaveGame,
        Visual::FourPlaces,
        Visual::Loop,
        Visual::Badges,
        Visual::Staging,
        Visual::Timeline,
        Visual::Branches,
        Visual::Conflict,
        Visual::Remote,
        Visual::Rewind,
        Visual::Console,
        Visual::Keys,
        Visual::Question,
        Visual::Shield,
        Visual::Command,
        Visual::CommandIndex,
    ] {
        assert!(visuals.contains(&format!("{v:?}")), "guide is missing visual {v:?}");
    }
    assert!(styles.len() >= 5);
}

// ---------------------------------------------------------------- command line

#[test]
fn git_quote_and_split_args() {
    assert_eq!(git::quote("a\"b\\c"), "\"a\\\"b\\\\c\"");
    assert_eq!(git::quote_cmd(r"C:\mods\my repo"), "\"C:\\mods\\my repo\"");
    assert_eq!(git::quote_cmd("C:\\mods\\trailing\\"), "\"C:\\mods\\trailing\\\\\"");
    assert_eq!(git::quote_cmd("a\"b"), "\"a\\\"b\"");
    assert_eq!(
        git::split_args(r#"commit -m "hello world" --amend"#),
        vec!["commit", "-m", "hello world", "--amend"]
    );
    assert!(git::split_args("   ").is_empty());
    assert_eq!(
        git::split_args(r#"a "b \"c\" d" e"#),
        vec!["a", "b \"c\" d", "e"]
    );
}

// ---------------------------------------------------------------- git layer

static REPO_SEQ: AtomicUsize = AtomicUsize::new(0);

struct TempRepo {
    dir: PathBuf,
}

impl TempRepo {
    fn new(tag: &str) -> Self {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let seq = REPO_SEQ.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "echogit-test-{}-{}-{}-{}",
            std::process::id(),
            stamp,
            seq,
            tag
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp repo dir");
        Self { dir }
    }

    fn git(&self) -> GitClient {
        GitClient::new(self.dir.to_string_lossy().to_string())
    }

    fn write(&self, name: &str, body: &str) {
        std::fs::write(self.dir.join(name), body).expect("write test file");
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.join(name)).expect("read test file")
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

impl Drop for TempRepo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn init_repo(repo: &TempRepo) -> String {
    let git = repo.git();
    let init = git.run("init");
    assert!(init.ok(), "git init failed: {}", init.text());

    assert!(git.run_args(&["config", "user.name", "EchoGit Test"]).ok());
    assert!(git.run_args(&["config", "user.email", "echogit@example.test"]).ok());
    assert!(git.run_args(&["config", "commit.gpgsign", "false"]).ok());
    // Keep working-tree bytes identical to what the test writes.
    assert!(git.run_args(&["config", "core.autocrlf", "false"]).ok());

    // HEAD is unborn until the first commit, so take the branch name from
    // `status --branch` rather than `rev-parse --abbrev-ref HEAD`.
    let branch = git.get_status().branch;
    assert!(!branch.is_empty() && branch != "?", "no branch after init");
    branch
}

fn find<'a>(status: &'a RepoStatus, path: &str) -> &'a ChangeItem {
    status
        .items
        .iter()
        .find(|c| c.path == path)
        .unwrap_or_else(|| panic!("{path} missing from status: {status:?}"))
}

#[test]
fn git_version_is_available() {
    let version = git::git_version();
    assert!(version.contains("git version"), "unexpected git version: {version}");
}

#[test]
fn git_resolve_root_detects_repository() {
    let repo = TempRepo::new("root");
    let git = repo.git();
    assert!(git.run("init").ok());
    let root = git::resolve_root(&repo.dir.to_string_lossy()).expect("resolve_root");
    let found = Path::new(&root).canonicalize().unwrap();
    let expected = repo.dir.canonicalize().unwrap();
    assert_eq!(found, expected);
}

#[test]
fn git_resolve_root_rejects_plain_directory() {
    let repo = TempRepo::new("not-a-repo");
    assert!(git::resolve_root(&repo.dir.to_string_lossy()).is_none());
}

#[test]
fn git_workflow_status_diff_commit_stage_discard() {
    let repo = TempRepo::new("workflow");
    let branch = init_repo(&repo);
    let git = repo.git();

    repo.write("hello.txt", "one\n");

    let status = git.get_status();
    assert_eq!(status.branch, branch);
    let item = find(&status, "hello.txt");
    assert!(item.untracked());
    assert_eq!(item.display_code(), '?');

    let untracked_diff = git.diff_untracked("hello.txt");
    assert!(untracked_diff.contains("hello.txt"));
    assert!(untracked_diff.contains("+one"));

    assert!(git.stage("hello.txt").ok());
    let status = git.get_status();
    let item = find(&status, "hello.txt");
    assert!(item.staged());
    assert_eq!(item.display_code(), 'A');
    assert_eq!(status.staged_count(), 1);

    let cached = git.diff_cached("hello.txt");
    assert!(cached.contains("+one"));

    let commit = git.run_args(&["commit", "-m", "first commit"]);
    assert!(commit.ok(), "commit failed: {}", commit.text());
    assert!(git.has_head());

    let log = git.get_log(5);
    assert_eq!(log[0].subject, "first commit");
    assert!(!log[0].hash.is_empty());
    assert!(!log[0].short.is_empty());
    assert_eq!(git.head_hash().as_deref(), Some(log[0].hash.as_str()));

    assert!(git.get_branches().iter().any(|b| b == &branch));
    assert!(git.show_commit(&log[0].hash).contains("first commit"));

    // Unstaged modification.
    repo.write("hello.txt", "two\n");
    let status = git.get_status();
    let item = find(&status, "hello.txt");
    assert!(item.unstaged());
    assert_eq!(item.display_code(), 'M');
    let work = git.diff_worktree("hello.txt");
    assert!(work.contains("-one"));
    assert!(work.contains("+two"));

    // Stage then unstage.
    assert!(git.stage("hello.txt").ok());
    assert!(git.get_status().items.iter().any(|c| c.path == "hello.txt" && c.staged()));
    assert!(git.unstage("hello.txt").ok());
    let status = git.get_status();
    let item = find(&status, "hello.txt");
    assert!(item.unstaged() && !item.staged());

    // Discard restores the committed content.
    assert!(git.discard(item).ok());
    assert_eq!(repo.read("hello.txt"), "one\n");
    assert!(!git.get_status().items.iter().any(|c| c.path == "hello.txt"));

    // Discard an untracked file removes it.
    repo.write("scratch.txt", "temporary\n");
    let status = git.get_status();
    let item = find(&status, "scratch.txt");
    assert!(item.untracked());
    assert!(git.discard(item).ok());
    assert!(!repo.path("scratch.txt").exists());
}

#[test]
fn git_commit_message_with_quotes_survives() {
    let repo = TempRepo::new("quotes");
    init_repo(&repo);
    let git = repo.git();
    repo.write("a.txt", "x\n");
    assert!(git.stage("a.txt").ok());
    let r = git.run_args(&["commit", "-m", "fix: \"quoted\" subject"]);
    assert!(r.ok(), "commit failed: {}", r.text());
    assert_eq!(git.get_log(1)[0].subject, "fix: \"quoted\" subject");
}

#[test]
fn git_unstage_works_before_first_commit() {
    let repo = TempRepo::new("unstage-empty");
    init_repo(&repo);
    let git = repo.git();
    assert_eq!(git.head_hash(), None, "unborn branch has no HEAD");
    repo.write("first.txt", "a\n");
    assert!(git.stage("first.txt").ok());
    assert!(find(&git.get_status(), "first.txt").staged());
    assert!(git.unstage("first.txt").ok());
    let status = git.get_status();
    assert_eq!(find(&status, "first.txt").display_code(), '?');
}

#[test]
fn git_log_reports_relative_date_and_author() {
    let repo = TempRepo::new("log");
    init_repo(&repo);
    let git = repo.git();
    repo.write("b.txt", "b\n");
    assert!(git.stage("b.txt").ok());
    assert!(git.run_args(&["commit", "-m", "second"]).ok());
    let entry = &git.get_log(1)[0];
    assert_eq!(entry.author, "EchoGit Test");
    assert!(!entry.when.is_empty());
    assert_eq!(entry.subject, "second");
}

// ---------------------------------------------------------------- branch inspector

fn sample_branch(name: &str, author: &str, email: &str, ts: i64, subject: &str) -> BranchInfo {
    BranchInfo {
        name: name.into(),
        author: author.into(),
        email: email.into(),
        timestamp: ts,
        subject: subject.into(),
        ..Default::default()
    }
}

#[test]
fn parse_branches_marks_current_and_skips_symrefs() {
    let out = concat!(
        "main\0refs/heads/main\0aaa1111\0Alice\0<alice@example.com>\01700000000\03 days ago\0initial\0\n",
        "origin/HEAD\0refs/remotes/origin/HEAD\0bbb2222\0Bob\0<bob@example.com>\01600000000\02 weeks ago\0remote head\0refs/remotes/origin/main\n",
        "origin/feature\0refs/remotes/origin/feature\0ccc3333\0Bob\0<bob@example.com>\01500000000\0last week\0work in progress\0\n",
    );
    let list = git::parse_branches(out, "main");
    assert_eq!(list.len(), 2, "symbolic remote HEAD must be skipped");
    assert_eq!(list[0].name, "main");
    assert!(list[0].is_current);
    assert!(!list[0].is_remote);
    assert_eq!(list[0].email, "alice@example.com");
    assert_eq!(list[0].timestamp, 1_700_000_000);
    assert_eq!(list[1].name, "origin/feature");
    assert!(list[1].is_remote);
    assert!(!list[1].is_current);
}

#[test]
fn parse_branches_accepts_crlf_output() {
    let out = concat!(
        "main\0refs/heads/main\0aaa1111\0Alice\0<alice@example.com>\01700000000\03 days ago\0initial\0\r\n",
        "origin/feature\0refs/remotes/origin/feature\0ccc3333\0Bob\0<bob@example.com>\01500000000\0last week\0work in progress\0\r\n",
    );
    let list = git::parse_branches(out, "main");
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].name, "main");
    assert_eq!(list[0].when, "3 days ago");
    assert_eq!(list[0].subject, "initial");
    assert_eq!(list[1].subject, "work in progress");
}

// ---------------------------------------------------------------- stashes / clone

#[test]
fn parse_stashes_reads_hash_selector_subject_and_age() {
    let out = concat!(
        "aaaa1111\0stash@{0}\0WIP on main: 1234 note\02 minutes ago\r\n",
        "bbbb2222\0stash@{1}\0On feature: keep this\0yesterday\n",
        "\n",
        "\0\0no selector\0ignored\n",
    );
    let list = git::parse_stashes(out);
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].hash, "aaaa1111");
    assert_eq!(list[0].selector, "stash@{0}");
    assert_eq!(list[0].subject, "WIP on main: 1234 note");
    assert_eq!(list[0].when, "2 minutes ago");
    assert_eq!(list[1].hash, "bbbb2222");
    assert_eq!(list[1].selector, "stash@{1}");
    assert_eq!(list[1].subject, "On feature: keep this");
    assert_eq!(list[1].when, "yesterday");
}

#[test]
fn git_stash_list_and_pop_roundtrip() {
    let repo = TempRepo::new("stash-roundtrip");
    init_repo(&repo);
    let git = repo.git();
    repo.write("a.txt", "one\n");
    assert!(git.stage("a.txt").ok());
    assert!(git.run_args(&["commit", "-m", "base"]).ok());
    repo.write("a.txt", "two\n");
    repo.write("new.txt", "new\n");

    assert!(git.run("stash push --include-untracked -m \"work in progress\"").ok());
    let list = git.get_stashes();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].selector, "stash@{0}");
    assert!(!list[0].hash.is_empty(), "stash hash is recorded");
    assert!(list[0].subject.starts_with("On "));
    assert!(list[0].subject.ends_with("work in progress"));
    assert!(!list[0].when.is_empty());
    assert!(!repo.path("new.txt").exists(), "untracked file is stashed");

    assert!(git.run("stash pop").ok());
    assert!(git.get_stashes().is_empty());
    assert_eq!(repo.read("a.txt"), "two\n");
    assert_eq!(repo.read("new.txt"), "new\n");
}

#[test]
fn clone_folder_name_handles_url_shapes() {
    assert_eq!(clone_folder_name("https://github.com/user/repo.git"), "repo");
    assert_eq!(clone_folder_name("https://github.com/user/repo/"), "repo");
    assert_eq!(clone_folder_name("https://github.com/user/repo.git?ref=main"), "repo");
    assert_eq!(clone_folder_name("git@github.com:user/my-repo.git"), "my-repo");
    assert_eq!(clone_folder_name("ssh://git@host/user/Repo"), "Repo");
    assert_eq!(clone_folder_name("https://host/user/repo..."), "repo");
    assert_eq!(clone_folder_name("https://host/user/re<po>"), "re-po-");
    assert_eq!(clone_folder_name("   "), "repository");
    assert_eq!(clone_folder_name(""), "repository");
}

#[test]
fn clone_folder_name_avoids_reserved_windows_names() {
    assert_eq!(clone_folder_name("https://host/u/CON.git"), "CON-repo");
    assert_eq!(clone_folder_name("https://host/u/nul"), "nul-repo");
    assert_eq!(clone_folder_name("https://host/u/COM1"), "COM1-repo");
    assert_eq!(clone_folder_name("https://host/u/LPT9.git"), "LPT9-repo");
    assert_eq!(clone_folder_name("https://host/u/CON.tar.gz"), "CON.tar.gz-repo");
    assert_eq!(clone_folder_name("https://host/u/COM0"), "COM0");
    assert_eq!(clone_folder_name("https://host/u/CONSOLE"), "CONSOLE");
    let long = format!("https://host/u/{}", "a".repeat(200));
    assert_eq!(clone_folder_name(&long).chars().count(), 80);
}

#[test]
fn cd_prefix_recognises_common_forms() {
    assert_eq!(cd_argument("cd .."), Some(" .."));
    assert_eq!(cd_argument("cd.."), Some(".."));
    assert_eq!(cd_argument("CD\\"), Some("\\"));
    assert_eq!(cd_argument("cd /tmp"), Some(" /tmp"));
    assert_eq!(cd_argument("cdrom"), None);
    assert_eq!(cd_argument("cd"), None);
}

#[test]
fn branch_filter_matches_name_author_and_subject() {
    let list = vec![
        sample_branch("main", "Alice", "alice@x", 300, "release prep"),
        sample_branch("feature/login", "Bob", "bob@x", 100, "add login form"),
        sample_branch("fix/crash", "Carol", "carol@x", 200, "repair crash"),
    ];
    let names = |q: &str| {
        branches::filtered_indices(&list, q, None, BranchSort::Name, false)
            .into_iter()
            .map(|i| list[i].name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(""), vec!["feature/login", "fix/crash", "main"]);
    assert_eq!(names("LOGIN"), vec!["feature/login"]);
    assert_eq!(names("carol"), vec!["fix/crash"]);
    assert_eq!(names("release"), vec!["main"]);
    assert!(names("nothing").is_empty());
}

#[test]
fn github_login_parses_noreply_addresses() {
    assert_eq!(
        branches::github_login("12345+sxrrry@users.noreply.github.com").as_deref(),
        Some("sxrrry")
    );
    assert_eq!(
        branches::github_login("octocat@users.noreply.github.com").as_deref(),
        Some("octocat")
    );
    assert_eq!(branches::github_login("alice@example.com"), None);
    assert_eq!(branches::github_login(""), None);

    assert_eq!(
        branches::identity_key("Sorrry", "12345+sxrrry@users.noreply.github.com"),
        "sxrrry"
    );
    assert_eq!(
        branches::identity_key("Sorrry", "Sorrry@Example.com"),
        "sorrry@example.com"
    );
    assert_eq!(branches::identity_key("Sorrry", ""), "sorrry");
}

#[test]
fn branch_filter_restricts_to_a_single_author() {
    let list = vec![
        sample_branch(
            "main",
            "Alice",
            "11+alice@users.noreply.github.com",
            300,
            "release prep",
        ),
        sample_branch(
            "feature/login",
            "Bob",
            "22+bob@users.noreply.github.com",
            100,
            "add login form",
        ),
        sample_branch(
            "bob/experiment",
            "Robert",
            "22+bob@users.noreply.github.com",
            200,
            "try things",
        ),
        sample_branch("fix/crash", "Carol", "carol@example.com", 150, "repair crash"),
    ];
    let by = |author: Option<&str>| {
        branches::filtered_indices(&list, "", author, BranchSort::Name, false)
            .into_iter()
            .map(|i| list[i].name.clone())
            .collect::<Vec<_>>()
    };
    // Both Bob and Robert share the noreply login `bob`, so one filter finds
    // both branches even though their display names differ.
    assert_eq!(by(Some("bob")), vec!["bob/experiment", "feature/login"]);
    assert_eq!(by(Some("BOB")), vec!["bob/experiment", "feature/login"]);
    assert_eq!(by(Some("alice")), vec!["main"]);
    assert_eq!(by(Some("carol@example.com")), vec!["fix/crash"]);
    assert_eq!(by(Some("Nobody")), Vec::<String>::new());
    assert_eq!(by(None).len(), 4);
}

#[test]
fn author_list_is_unique_sorted_and_counted() {
    let list = vec![
        sample_branch(
            "a",
            "Old Alice",
            "1+alice@users.noreply.github.com",
            1,
            "",
        ),
        sample_branch(
            "b",
            "Alice A.",
            "1+alice@users.noreply.github.com",
            2,
            "",
        ),
        sample_branch("c", "Bob", "bob@example.com", 3, ""),
        sample_branch("d", "Robert", "bob@example.com", 4, ""),
        sample_branch("e", "Carol", "carol@example.com", 5, ""),
        sample_branch("f", "", "", 6, ""),
        sample_branch("g", "  ", "", 7, ""),
    ];
    let authors = branches::authors_of(&list);
    assert_eq!(
        authors,
        vec![
            branches::AuthorEntry {
                key: "alice".into(),
                label: "alice".into(),
                count: 2,
            },
            branches::AuthorEntry {
                key: "bob@example.com".into(),
                label: "Bob".into(),
                count: 2,
            },
            branches::AuthorEntry {
                key: "carol@example.com".into(),
                label: "Carol".into(),
                count: 1,
            },
        ]
    );
}

#[test]
fn branch_sort_orders_by_update_author_and_name() {
    let list = vec![
        // Display names are deliberately out of order; the Author sort must
        // follow the GitHub logins instead.
        sample_branch(
            "main",
            "Zed",
            "1+alice@users.noreply.github.com",
            300,
            "a",
        ),
        sample_branch(
            "feature/login",
            "Alice",
            "2+bob@users.noreply.github.com",
            100,
            "b",
        ),
        sample_branch(
            "fix/crash",
            "Bob",
            "3+carol@users.noreply.github.com",
            200,
            "c",
        ),
    ];
    let order = |sort: BranchSort, desc: bool| {
        branches::filtered_indices(&list, "", None, sort, desc)
            .into_iter()
            .map(|i| list[i].name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(order(BranchSort::Updated, true), vec!["main", "fix/crash", "feature/login"]);
    assert_eq!(order(BranchSort::Updated, false), vec!["feature/login", "fix/crash", "main"]);
    assert_eq!(order(BranchSort::Author, false), vec!["main", "feature/login", "fix/crash"]);
    assert_eq!(order(BranchSort::Author, true), vec!["fix/crash", "feature/login", "main"]);
    assert_eq!(order(BranchSort::Name, false), vec!["feature/login", "fix/crash", "main"]);
}

#[test]
fn user_branch_matches_email_then_name() {
    let by_email = sample_branch("mine", "Someone Else", "Me@Example.com", 1, "");
    assert!(branches::is_user_branch(&by_email, "me", "me@example.com"));
    assert!(!branches::is_user_branch(&by_email, "me", "other@example.com"));

    let no_email = sample_branch("mine", "Sorrry", "", 1, "");
    assert!(branches::is_user_branch(&no_email, "sorrry", ""));
    assert!(!branches::is_user_branch(&no_email, "someone", ""));
}

#[test]
fn doc_view_tracks_horizontal_extent() {
    assert_eq!(doc_line_width("abc"), 24.0);
    assert_eq!(doc_line_width("a\tb"), 48.0);

    let mut view = DocView::default();
    let long = format!("+{}", "x".repeat(200));
    view.set_diff(&format!("+short\n{long}"));
    assert!(view.content_w >= 200.0 * 8.0);

    view.view_w.set(400.0);
    assert!(view.max_hscroll() > 0.0);

    view.hscroll = 123.0;
    view.set_diff("+short");
    assert_eq!(view.hscroll, 0.0, "new diffs start at the left edge");
}

#[test]
fn char_index_never_lands_inside_a_multibyte_char() {
    assert_eq!(char_index("аб", 0, 4, 0), 0);
    assert_eq!(char_index("аб", 0, 4, 1), 2);
    assert_eq!(char_index("аб", 0, 4, 2), 4);
    // Moving down from a long ASCII line into a shorter Cyrillic one used to
    // return byte offset 3, the middle of 'б'.
    let text = "aaaaaaaa\nаб";
    let idx = char_index(text, text.find('\n').unwrap() + 1, text.len(), 8);
    assert!(text.is_char_boundary(idx));
    assert_eq!(idx, text.len());
}

fn sample_change_row(path: &str, staged: bool) -> ChangeRow {
    ChangeRow::Item {
        path: path.into(),
        name: path.into(),
        dir: String::new(),
        badge: 'M',
        color: 0,
        staged,
        orig: String::new(),
        untracked: false,
        conflicted: false,
    }
}

#[test]
fn change_row_uid_distinguishes_staged_and_unstaged_rows() {
    let unstaged = sample_change_row("a.txt", false);
    let staged = sample_change_row("a.txt", true);
    assert_ne!(unstaged.uid(), staged.uid());
    assert_eq!(unstaged.uid(), "i:false:a.txt");
    assert_eq!(staged.uid(), "i:true:a.txt");
    assert_ne!(
        ChangeRow::Header("Unstaged".into()).uid(),
        ChangeRow::Header("Staged".into()).uid()
    );
}

// ---------------------------------------------------------------- end to end

/// Builds a real repository that exercises the paths the app uses: branches,
/// a merge conflict in a UTF-8 BOM file, stash, a partially staged file,
/// untracked text/binary files and history.
#[test]
fn end_to_end_repository_scenarios() {
    let repo = TempRepo::new("e2e");
    let main = init_repo(&repo);
    let git = repo.git();
    let root = repo.dir.to_string_lossy().to_string();

    let bom = |middle: &str| {
        format!("\u{feff}строка 1\r\n{middle}\r\nстрока 3\r\n").into_bytes()
    };

    std::fs::write(repo.path("bom.txt"), bom("main line")).unwrap();
    repo.write("readme.txt", "base\n");
    assert!(git.stage("bom.txt").ok());
    assert!(git.stage("readme.txt").ok());
    assert!(git.run_args(&["commit", "-m", "base"]).ok());

    // Two branches change the same line.
    assert!(git.run_args(&["checkout", "-b", "feature"]).ok());
    std::fs::write(repo.path("bom.txt"), bom("feature line")).unwrap();
    assert!(git.stage("bom.txt").ok());
    assert!(git.run_args(&["commit", "-m", "feature"]).ok());

    assert!(git.run_args(&["checkout", &main]).ok());
    std::fs::write(repo.path("bom.txt"), bom("main changed")).unwrap();
    assert!(git.stage("bom.txt").ok());
    assert!(git.run_args(&["commit", "-m", "main change"]).ok());

    // A real merge conflict, as the app would see it.
    let merge = git.run_args(&["merge", "feature"]);
    assert!(!merge.ok(), "merge should conflict: {}", merge.text());
    let status = git.get_status();
    assert!(find(&status, "bom.txt").conflicted());
    assert_eq!(status.conflicted_count(), 1);

    // The resolver must keep the BOM and write the incoming side.
    let mut doc = ConflictDoc::default();
    assert!(doc.load(&git, &root, "bom.txt"));
    assert_eq!(doc.encoding_kind(), EncodingKind::Utf8Bom);
    doc.accept_all(Choice::Incoming);
    doc.save().expect("save resolved conflict");
    let resolved = std::fs::read(repo.path("bom.txt")).unwrap();
    assert!(resolved.starts_with(&[0xEF, 0xBB, 0xBF]));
    let resolved_text = String::from_utf8(resolved[3..].to_vec()).unwrap();
    assert!(resolved_text.contains("feature line"), "{resolved_text:?}");
    assert!(!resolved_text.contains("<<<<<<<"), "{resolved_text:?}");

    assert!(git.stage("bom.txt").ok());
    assert!(git.run_args(&["commit", "-m", "merge feature"]).ok());

    // History and branches.
    let log = git.get_log(20);
    assert!(log.len() >= 3, "log: {log:?}");
    assert!(log.iter().any(|c| c.subject.contains("merge feature")));
    let branches = git.get_branches();
    assert!(branches.iter().any(|b| b == "feature"), "{branches:?}");
    assert!(branches.iter().any(|b| b == &main), "{branches:?}");
    let details = git.get_branch_details(&main);
    assert!(details.iter().any(|b| b.is_current && b.name == main));

    // Stash round-trip.
    repo.write("readme.txt", "stashed change\n");
    let stash = git.run_args(&["stash", "push", "-m", "smoke stash"]);
    assert!(stash.ok(), "{}", stash.text());
    let stashes = git.get_stashes();
    assert_eq!(stashes.len(), 1, "stashes: {stashes:?}");
    assert!(stashes[0].subject.contains("smoke stash"));
    assert!(git.run_args(&["stash", "pop"]).ok());

    // A file with both staged and unstaged changes.
    repo.write("readme.txt", "staged line\n");
    assert!(git.stage("readme.txt").ok());
    repo.write("readme.txt", "unstaged line\n");
    let status = git.get_status();
    let partial = find(&status, "readme.txt");
    assert!(partial.staged() && partial.unstaged(), "{partial:?}");
    assert!(!git.diff_cached("readme.txt").trim().is_empty());
    assert!(!git.diff_worktree("readme.txt").trim().is_empty());

    // Untracked text and binary files.
    repo.write("new.txt", "hello\n");
    assert!(git.diff_untracked("new.txt").contains("+hello"));
    std::fs::write(repo.path("blob.bin"), [0xFF, 0xFE, 0x00, 0x01]).unwrap();
    let binary = git.diff_untracked("blob.bin").to_lowercase();
    assert!(
        binary.contains("binary") || binary.contains("large"),
        "unexpected binary diff: {binary}"
    );

    // Repository root detection, as used when opening the folder.
    let found = Path::new(&git::resolve_root(&root).expect("resolve_root"))
        .canonicalize()
        .unwrap();
    assert_eq!(found, repo.dir.canonicalize().unwrap());
}

// ---------------------------------------------------------------- policy

fn policy_args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn policy_recognizes_the_echo_mod_repository() {
    let root = policy::ECHO_MOD_PATH;
    assert!(policy::is_protected_path(root));
    assert!(policy::is_protected_path(&root.replace('\\', "/").to_uppercase()));
    assert!(policy::is_protected_path(&format!("{root}\\")));
    assert!(!policy::is_protected_path(&format!("{root}-backup")));
    assert!(!policy::is_protected_path(""));

    assert!(policy::is_protected_remote("https://github.com/Echo-SGA/ECHO-MOD.git"));
    assert!(policy::is_protected_remote("git@github.com:Echo-SGA/ECHO-MOD.git"));
    assert!(!policy::is_protected_remote("https://github.com/Echo-SGA/other"));
    assert!(!policy::is_protected_remote(
        "https://github.com/Echo-SGA/ECHO-MOD-fork.git"
    ));

    // Other clones are covered through `origin` as well.
    assert!(policy::is_protected_repo(
        r"D:\clones\echo-mod",
        "git@github.com:Echo-SGA/ECHO-MOD.git"
    ));
    assert!(!policy::is_protected_repo(
        r"D:\clones\other",
        "https://github.com/Echo-SGA/other"
    ));
}

#[test]
fn policy_path_contains_subdirectories_only() {
    let root = policy::ECHO_MOD_PATH;
    assert!(policy::path_is_inside(root, root));
    assert!(policy::path_is_inside(&format!("{root}\\addons"), root));
    assert!(policy::path_is_inside(&format!("{root}/Scripts/Game"), root));
    assert!(!policy::path_is_inside(&format!("{root}-2"), root));
    assert!(!policy::path_is_inside(r"C:\Users\mww", root));
    assert!(!policy::path_is_inside("", root));
}

#[test]
fn policy_push_detection_covers_refspecs_and_bare_push() {
    // Arguments after the leading `push`.
    let push = |line: &str, branch: &str| {
        let parts: Vec<&str> = line.split_whitespace().collect();
        policy::push_reaches_main(&policy_args(&parts), branch)
    };

    for line in [
        "",
        "origin",
        "origin main",
        "origin refs/heads/main",
        "origin HEAD:main",
        "origin HEAD:refs/heads/main",
        "origin :main",
        "origin +main:main",
        "origin main:main",
        "-u origin main",
        "origin --delete main",
        "--all",
        "--mirror",
    ] {
        assert!(push(line, "main"), "should block on main: {line:?}");
    }
    for line in [
        "origin feature",
        "origin main:feature",
        "origin --delete feature",
        "--tags",
    ] {
        assert!(!push(line, "main"), "should allow on main: {line:?}");
    }

    // Explicitly pushing main is blocked from any branch.
    assert!(push("origin main", "feature"));
    assert!(push("origin HEAD:main", "feature"));
    assert!(!push("", "feature"));
    assert!(!push("origin", "feature"));
    assert!(!push("origin HEAD", "feature"));
}

#[test]
fn policy_splits_console_commands_like_a_shell() {
    assert_eq!(
        policy::shell_segments("git status && git push origin main"),
        vec!["git status", "git push origin main"]
    );
    assert_eq!(
        policy::shell_segments(r#"git commit -m "a && b" ; git push"#),
        vec![r#"git commit -m "a && b""#, "git push"]
    );
    assert_eq!(
        policy::shell_segments("git fetch\n git pull | cat"),
        vec!["git fetch", "git pull", "cat"]
    );
    assert!(policy::shell_segments("   ").is_empty());
}

#[test]
fn policy_blocks_only_main_commit_and_push() {
    let block = |line: &str, branch: &str| policy::blocked_command(line, branch);

    assert_eq!(
        block("git commit -m work", "main"),
        Some(policy::COMMIT_BLOCK)
    );
    // Globals must not hide the subcommand.
    assert_eq!(
        block("git -c core.hooksPath=/dev/null commit -m work", "main"),
        Some(policy::COMMIT_BLOCK)
    );
    assert_eq!(
        block("git status && git push origin main", "main"),
        Some(policy::PUSH_BLOCK)
    );
    assert_eq!(
        block("git push origin main", "feature"),
        Some(policy::PUSH_BLOCK)
    );
    assert_eq!(block("git push --progress --no-verify", "feature"), None);
    assert_eq!(block("git push origin feature", "main"), None);
    assert_eq!(block("git commit -m work", "feature"), None);
    assert_eq!(block("git status", "main"), None);
    assert_eq!(block("git log --grep=commit", "main"), None);

    // `-C` targets another repository; its own hooks decide.
    assert_eq!(block(r#"git -C "C:\other" commit -m work"#, "main"), None);
    assert_eq!(block(r#"git -C"C:\other" commit -m work"#, "main"), None);

    // Full paths and upper-case program names are still recognised.
    assert_eq!(
        block(r#""C:\Program Files\Git\cmd\git.exe" push"#, "main"),
        Some(policy::PUSH_BLOCK)
    );
    assert_eq!(
        block("GIT.EXE push origin main", "feature"),
        Some(policy::PUSH_BLOCK)
    );
}

#[test]
fn policy_restores_hooks_and_sets_hookspath() {
    let repo = TempRepo::new("policy-hooks");
    init_repo(&repo);
    let git = repo.git();
    std::fs::create_dir_all(repo.dir.join(".githooks")).unwrap();
    repo.write(".githooks/pre-commit", "#!/bin/sh\nexit 0\n");
    repo.write(".githooks/pre-push", "#!/bin/sh\nexit 0\n");
    assert!(git.stage(".githooks/pre-commit").ok());
    assert!(git.stage(".githooks/pre-push").ok());
    assert!(git.run_args(&["commit", "-m", "hooks"]).ok());

    std::fs::remove_file(repo.path(".githooks/pre-commit")).unwrap();
    std::fs::remove_file(repo.path(".githooks/pre-push")).unwrap();
    let _ = git.run_args(&["config", "--local", "--unset", "core.hooksPath"]);

    let root = repo.dir.to_string_lossy().to_string();
    let setup = policy::ensure_hooks(&root);
    assert!(setup.restored, "{setup:?}");
    assert!(setup.configured, "{setup:?}");
    assert!(!setup.failed, "{setup:?}");
    assert!(repo.path(".githooks/pre-commit").is_file());
    assert!(repo.path(".githooks/pre-push").is_file());
    let cfg = git.run_args(&["config", "--local", "--get", "core.hooksPath"]);
    assert_eq!(cfg.out.trim(), policy::HOOKS_PATH);

    // Nothing left to fix on the second pass.
    assert_eq!(policy::ensure_hooks(&root), policy::HookSetup::default());
}
