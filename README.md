# EchoGit2

**Version 1.5.4** - a fast, friendly, dark-themed Git client for Windows with a
real interactive Git console.

See [CHANGELOG.md](CHANGELOG.md) for release notes and the history of changes.

Download the latest `EchoGit2-<version>.zip` from the
[releases page](https://github.com/Echo-SGA/EchoGit2/releases), unpack
`EchoGit2.exe`, and run it. The standalone `EchoGit2.exe` asset is also
published there because the built-in updater downloads that file directly.

EchoGit2 is a single small executable that runs out of the box: no installer, no
runtime to download, no Electron, no browser engine. It is written in Rust on
top of [gpui-kit](https://gpui-kit.com) (the GPUI layer Zed uses) and drives the
`git` you already have installed.

The project started life as a C# / WinForms application. The Rust port is now
the only implementation in the tree; the original C# sources remain available
in the repository's git history.

## Features

### Working tree
- Staged and unstaged changes in two clearly separated groups with coloured
  status badges (`M`, `A`, `D`, `R`, `U`, `?`).
- Coloured diff view for staged, unstaged and untracked files.
- Long diff lines scroll horizontally with the bottom scrollbar, Shift+wheel or
  a trackpad's horizontal gesture.
- Stage, unstage, stage all, discard changes and delete untracked files (with
  confirmation).
- Rename detection and conflict markers.
- Coloured conflict blocks in the diff view (blue = your side, red = incoming)
  and an interactive resolver: **Accept current**, **Accept incoming**,
  **Keep both**, jump between conflicts, accept-all, or edit the marked lines
  yourself — the VS Code way. Ctrl+S saves, and the resolved file is staged
  automatically.
- Binary conflicts and delete/modify conflicts resolve with one-click whole-file
  choices (take either version, or keep the file deleted).
- Right-click actions: open file, reveal in Explorer, copy path.

### Commits and branches
- Clone a repository from the start screen or the **Open repo** dropdown, with
  live `git clone` progress in the Console.
- Commit message box with **Ctrl+Enter** to commit.
- Amend the last commit.
- Branch dropdown with the current branch checked; switch branches in one click.
- Branch inspector window with search, a single-author filter grouped by GitHub
  login, sorting by last update, author or name, and a scrollbar; your branches
  are highlighted.
- Branch **Actions** dropdown to switch, merge, rename, delete or copy a branch.
- Create a new branch from HEAD.
- History list with hash, subject, author and relative time; full commit detail
  and diff below.
- **Stash** tab to save changes (including untracked files), then apply, pop or
  drop a stash from one **Actions** dropdown.

### Interactive console
- A real shell: every command goes through `cmd.exe` in the repository
  directory, so pipes, flags and scripts all work.
- Live streaming of stdout **and** stderr with UTF-8 output.
- Handles `\r` progress updates (fetch/push/clone), ANSI SGR colours and
  backspace.
- Command history, autocomplete suggestions, stop button and stdin forwarding.
- Quick commands and one-click copy.

### Guide and settings
- Built-in bilingual Git guide (EN/RU) with full-text search, 18 chapters and
  hand-drawn diagrams.
- Settings window with pages down the left: **General** (application behaviour
  and updates) and **Appearance** (themes and palette).
- Four themes: **Default**, **Freezing White**, **Blackout**, and a custom theme
  where every palette element can be given any RGB colour.
- Optional automatic updates from the project's GitHub releases. EchoGit2 checks
  on startup, downloads the new single-file executable, swaps it in and
  restarts; you can also check and install by hand from General.
- Recent repositories, window size, theme, automatic-update choice and last
  repository persisted to `%APPDATA%\EchoGit2`.

## Requirements

- Windows 10 or 11 (x64).
- Git for Windows. It is looked up in `Program Files\Git\cmd\git.exe`,
  `Program Files (x86)\Git\cmd\git.exe`,
  `%LOCALAPPDATA%\Programs\Git\cmd\git.exe` and finally on `PATH`.

Nothing else is needed at run time: the build statically links the C runtime, so
`EchoGit2.exe` is a single file that runs on a clean Windows install.

## Build

```powershell
# once: Rust with the MSVC toolchain + Visual Studio Build Tools (C++ workload)
rustup toolchain install stable-x86_64-pc-windows-msvc
winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

cargo build --release
```

The binary is `target\release\echogit.exe`. `build.ps1` (or `build.bat`) wraps
the same steps, copies the result to `dist\EchoGit2.exe`, and packs
`dist\EchoGit2-<version>.zip` for releases.

## Tests

The core test harness lives in `src/tests.rs` and runs with:

```powershell
.\run-tests.ps1
# or directly:
cargo test
```

`.\run-tests.ps1 -Smoke` additionally builds the app, launches the real window
against a repository and checks that it comes up with the expected title.

It covers the basic functions end to end:

- **git layer** — `init`, status parsing, staging/unstaging, commit, log,
  branches, diffs (staged, unstaged, untracked), discard, `rev-parse`,
  repository discovery, quoted arguments and commit messages.
- **diff parsing** — classification of every line kind, CRLF normalisation and
  the 6000-line cap.
- **conflicts** — marker parsing (2-way and diff3), malformed regions,
  current/incoming/base painting, truncation, CP1251 round-trip and binary
  detection.
- **console** — ANSI SGR colours, `\r`/`\n` handling, backspace, stderr colour,
  history navigation.
- **suggestions** — prefix matching, shell metacharacter handling.
- **settings** — path helpers, defaults, auto-update flag and theme/custom-palette
  round-trips.
- **updates** — semantic version comparison used to detect newer GitHub releases.
- **guide data** — all 18 chapters in both languages, numbering, captions,
  search matching and every diagram variant.

## Layout

| Module | Responsibility |
| --- | --- |
| `src/theme.rs` | runtime themes, palette and type scale |
| `src/preferences.rs` | settings window, page navigation and custom palette editor |
| `src/update.rs` | GitHub release checks and self updater |
| `src/ui.rs` | buttons, checkbox, text fields, scrollbars, app logo |
| `src/git.rs` | git subprocess layer and status/log parsing |
| `src/diff.rs` | diff line classification |
| `src/console.rs` | console process pump + ANSI parsing |
| `src/conflict.rs` | conflict model and painting |
| `src/resolve.rs` | conflict resolver window |
| `src/help.rs`, `src/help_data.rs` | guide window, diagrams and text |
| `src/app.rs`, `src/panels.rs` | main window, menus and actions |
| `src/settings.rs` | window/recent persistence |
| `src/suggest.rs` | console command suggestions |
| `src/tests.rs` | core test harness |

`help_data.rs` was generated from the original guide text, so the English and
Russian chapters are identical to the C# version.

## Keyboard

`Ctrl+O` open repository · `Ctrl+,` settings · `F1` help · `F5` refresh ·
`Ctrl+Enter` commit · `Ctrl+1/2/3` Diff/History/Console · `Ctrl+L` console input ·
`Up`/`Down` console history · `Ctrl+C` stop a running command · `Esc` close a
dialog/menu. In the guide: type to search, `Ctrl+F` select the query,
`Up`/`Down` change chapters, `Esc` clear the search or close the window. In the
resolver: `Ctrl+S` / `Ctrl+Enter` save, `Esc` cancel.

## Notes

- The guide diagrams are drawn with GPUI primitives; they keep the same sizes,
  positions and palette as the original GDI+ drawings.
- Text fields use a small built-in editor (caret, selection, clipboard,
  home/end/arrows, vertical movement) instead of a native `TextBox`; IME
  composition is not supported.
- Window and panel metrics are the original logical pixels; GPUI scales them for
  the monitor DPI automatically.
- The app icon and in-app logo are pre-scaled per DPI bucket so they stay crisp
  at 16–256 px (`tools\make-icon.ps1`, `tools\make-logo.ps1`).
