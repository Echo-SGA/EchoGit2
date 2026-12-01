# EchoGit2

**Version 1.1.0** — a fast, friendly, dark-themed Git client for Windows, with a real interactive Git console.

EchoGit2 is a single small executable that runs out of the box. No installer, no runtime to download, no Electron, no browser engine. It uses the .NET Framework 4.8 that ships with Windows 10 and 11, and drives the `git` you already have installed.

![EchoGit2 icon](assets/EchoGit.ico)

## Why this stack

| Choice | Reason |
| --- | --- |
| **C# / WinForms** | Native Windows UI, instant startup, mature tooling. |
| **.NET Framework 4.8** | Preinstalled on Windows 10/11 — nothing to install. |
| **Built-in `csc.exe`** | Compiles with the C# compiler included in Windows; no SDK, no NuGet, no package restore. |
| **Custom-drawn controls** | Stock WinForms controls are light-themed, so every visible control — buttons, tabs, lists, inputs, menus, dialogs, scrollbars — is drawn by EchoGit2 for one consistent dark UI. |
| **~140 KB executable** | One file in `dist\EchoGit2.exe`, no dependencies beside Git itself. |

## Features

### Working tree
- Staged and unstaged changes in two clearly separated groups with colored status badges (`M`, `A`, `D`, `R`, `U`, `?`).
- Colored diff view for staged, unstaged and untracked files.
- Stage, unstage, stage all, discard changes and delete untracked files (with confirmation).
- Rename detection and conflict markers.
- Colored conflict blocks in the diff view (blue = your side, red = incoming) and an interactive resolver: **Accept current**, **Accept incoming**, **Keep both**, jump between conflicts, accept-all, or edit the marked lines yourself - the VS Code way. Ctrl+S saves, and the resolved file is staged automatically.
- Binary conflicts and delete/modify conflicts resolve with one-click whole-file choices (take either version, or keep the file deleted).
- Right-click actions: open file, reveal in Explorer, copy path.

### Commits and branches
- Commit message box with **Ctrl+Enter** to commit.
- Amend the last commit.
- Branch dropdown with the current branch checked; switch branches in one click.
- Create a new branch from HEAD.
- History list with hash, subject, author and relative time; full commit detail and diff below.

### Interactive console
- A real shell: every command goes through `cmd.exe` in the repository directory, so pipes, flags and scripts all work.
- Live streaming of stdout **and** stderr with UTF-8 output.
- Handles `\r` progress updates (fetch/push/clone), ANSI SGR colors and backspace.
- **stdin is forwarded** while a command runs — interactive commands such as `git add -p`, `git rebase -i` or `git commit` prompts work.
- **Stop** button (or Ctrl+C) kills the whole process tree.
- Follows the output while you stay at the bottom; if you scroll up during a long command, the view stays where you put it.
- Command history with Up/Down, `clear`/`cls`, and `cd` inside the console.
- Quick chips: `status`, `log`, `fetch`, `pull`, `push`.
- The file list refreshes automatically when a console command finishes.

### Remote operations
- Fetch, Pull and Push stream their progress into the console.
- Push automatically sets the upstream (`-u origin <branch>`) the first time.
- Ahead/behind counts and upstream name in the status bar.

### Help
- Built-in Git guide behind the **Help** button (or `F1`): a chapter list on the left, a readable page in the center, and a diagram on the right. Covers what Git is, the everyday loop, status badges, staging, commits, branches, conflict resolution, remotes, undo/recovery, console tips, shortcuts, FAQ, safety rules, and a four-chapter command reference covering the everyday and plumbing commands.
- Full guide in **English and Russian**, switchable inside the Help window; the selected language is remembered.

### App
- Dark title bar on Windows 10/11, with the version shown in the title.
- Welcome screen with recent repositories (double-click to open), Open button and drag-and-drop support.
- Custom thin dark scrollbars in the diff, history detail, commit diff and console views — no light system scrollbars anywhere.
- Window size, splitter position and last repository are remembered in `%APPDATA%\EchoGit2` (settings from an earlier EasyGit install are picked up once).
- Portable, single-file behavior: run `EchoGit2.exe [path]` to open a repository directly.

## Requirements

- Windows 10 or Windows 11 (x64 or ARM64).
- [Git for Windows](https://git-scm.com/download/win) available in `PATH` (or at the standard install location).

No .NET SDK, Visual Studio, or package restore is required.

## Build

```bat
build.bat
```

or directly:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\build.ps1
```

The output is `dist\EchoGit2.exe`. The build script locates the .NET Framework compiler (`csc.exe`) automatically, builds a multi-size icon from `assets\EchoGit.ico` (the source icon is never modified), embeds the manifest and icon, and reports the resulting size.

Source is written in plain C# 5 so the in-box `csc.exe` can compile it — no newer language features.

`tools\make-icon.ps1` is a scratch icon generator. It writes `obj\generated-app.ico` and refuses to touch `assets\EchoGit.ico`, which is the icon the app actually ships with.

## Run

```bat
dist\EchoGit2.exe
dist\EchoGit2.exe "C:\path\to\repo"
```

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+O` | Open a repository |
| `F1` | Open the built-in Git guide (English/Russian) |
| `F5` | Refresh status, history and branches |
| `Ctrl+Enter` | Commit |
| `Ctrl+1` / `Ctrl+2` / `Ctrl+3` | Diff / History / Console tab |
| `Ctrl+L` | Jump to the console input |
| `Enter` | Run a console command, or send a line to the running command |
| `Up` / `Down` | Console command history |
| `Ctrl+C` | Stop the running console command |
| `Esc` | Close a dialog |

## Project layout

```
src/
  Program.cs            entry point, crash logging, single-instance-free startup
  AppInfo.cs            application name and version shown in the title bar
  Theme.cs              palette, fonts, DPI scaling, drawing helpers, dark title bar
  Controls.cs           FlatButton, TabStrip, DarkList, DarkTextBox, FlatCheck,
                        DarkMenu, CardPanel, LogoBox
  ScrollBars.cs         ScrollBarEx + RichScroll: dark owner-drawn scrollbars that
                        replace the native ones in the text views
  DiffView.cs           colored RTF diff renderer
  ConsolePanel.cs       interactive shell with streaming I/O and stdin
  Git.cs                Git client: status v2 -z, log, branches, diffs, show,
                        unmerged stages (ls-files -u, cat-file blob :N:)
  ConflictResolver.cs   conflict model: parse, accept sides, restore, save
  ConflictPaint.cs      shared conflict coloring (blue/red RTF backgrounds)
  ConflictResolverForm.cs  the interactive resolver dialog
  HelpForm.cs           built-in bilingual Git guide window (chapters + page)
  HelpText.cs           all English/Russian guide text and captions
  HelpVisual.cs         hand-drawn GDI+ diagrams for the guide
  Dialogs.cs            dark message/prompt dialogs and folder picker
  MainForm.cs           main window, layout, refresh, diff/history tabs, welcome
  MainForm.Actions.cs   stage/commit/branch/remote actions, menus, settings
  AssemblyInfo.cs       file version 1.1.0.0
  app.manifest          DPI awareness, long paths, supported OS
assets/
  EchoGit.ico           application icon (source of truth, never rewritten)
tools/
  make-icon.ps1         scratch icon generator, writes obj\generated-app.ico
  create-release.ps1    GitHub Release helper (REST API): publishes the release and
                        attaches dist\EchoGit2.exe; reads the git credential at runtime
  screenshot.ps1        UI automation/screenshot helper used during development
  desktop-shot.ps1      desktop capture helper for menus and dialogs
build.ps1 / build.bat   compiler invocation
```

## Notes and limitations

- The conflict resolver is a single editable view of the conflicted file (VS Code style); a side-by-side or three-column merge view is not offered yet.
- Binary files show a summary rather than a rendered diff.
- Credential prompts are handled by Git for Windows (Git Credential Manager); interactive prompts also work in the console.
- The UI is system-DPI aware and lays out in scaled pixels; it is designed for 100–200% scaling.
- Console output is trimmed after roughly 250 KB of text so a very chatty command cannot grow the view forever.
