# Changelog

All notable changes to EchoGit2 are documented here. Versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.7.1] - 2026-12-14

### Fixed

- `Ctrl+3` now focuses the Console input (and refreshes suggestions) instead of
  only switching to the Console tab.
- Console commands now report `Finished` only after stdout/stderr have drained.
  Late output can no longer appear after the completion line or leak into the
  next command, and an unexpectedly closed event channel releases the console
  instead of leaving it stuck as running.
- Diff and commit-detail requests are generation-checked, so a slow background
  Git process cannot overwrite the diff for a newer selection or repository.
- Switching repositories clears the previous status and changed-file rows
  immediately; if the new repository's status query fails, stale files from the
  old repository are no longer shown or actionable. Interactive repository
  switching is also refused while a Git operation or console command is running.
- The conflict resolver's binary/deleted whole-file buttons are enabled when
  the corresponding side exists, Ctrl+S no longer silently closes them without
  resolving, a staging failure keeps the window open with the error, and
  closing/cancelling an unresolved file no longer shows a "Conflict resolved"
  toast. Moving the caret no longer marks the document as edited.
- Discarding an untracked symlink removes the link instead of recursively
  deleting the directory it points at, and malformed status/console input can no
  longer panic on slicing or a poisoned stdin lock.

## [1.7.0] - 2026-12-07

### Added

- ECHO-MOD protection: when the team's ECHO-MOD repository is open (by its
  known local path or an `origin` pointing at `Echo-SGA/ECHO-MOD`), direct
  commits on `main` and pushes to `main` are refused before Git starts, and the
  Push and Commit buttons are disabled while `main` is checked out. The
  repository's `.githooks/pre-commit` and `.githooks/pre-push` scripts are
  restored automatically if missing, and `core.hooksPath` is pointed at
  `.githooks/` like `SETUP_HOOKS.bat` does.

### Fixed

- Background/focus refreshes no longer clear the busy indicator of a commit,
  push or other Git action that is still running, so UI actions cannot start a
  second Git process on top of the first. F5 now respects the busy state and an
  active Console command.
- Console commands now share the same busy state as UI actions: a command typed
  while a Git action runs is refused instead of colliding with it, and clicking
  Push/Pull/Fetch while a Console command runs shows a message instead of
  leaving the window stuck as busy.
- Refreshes are sequenced; a slow, older snapshot can no longer overwrite newer
  status, branch or stash data.
- `git status` failures (for example a transient `index.lock`) are no longer
  shown as a clean working tree.
- Pull, push, fetch, clone and quick Console commands now run `git` directly
  instead of through `cmd.exe`, so `%VAR%`-like text in remotes or branch names
  is passed through unchanged.
- Opening a changed file or the conflict resolver's external editor no longer
  goes through `cmd /c start`, which broke file names containing `&`, `%` or `^`.
- Long popup menus (branch dropdown, conflict jump list) are capped to the
  window height and can be scrolled instead of running off-screen.
- Stash actions and selection now use the stash commit hash, so a renumbered
  `stash@{N}` can no longer apply or drop the wrong stash.
- Clone URLs with embedded credentials are masked in the Console echo and
  history.
- Suggested clone folder names avoid reserved Windows device names and are
  capped in length.
- The `CHANGES · N` counter now matches the number of rows in the list.
- `cd` variants such as `cd..` and `cd\` now update the Console working folder.
- Conflict files with non-ASCII labels or custom marker sizes no longer crash the
  parser, and labels are read without slicing a UTF-8 character in half.
- Moving the caret between lines of different widths no longer puts it inside a
  multi-byte character (which crashed the next edit in the commit message).
- Resolving a conflict keeps the file's original encoding: UTF-8 with BOM,
  UTF-16 and ANSI/CP1251 are written back in their original form instead of
  being converted to plain UTF-8.
- Text edited in the conflict resolver no longer gains an extra trailing newline
  when saved, and removing the final newline now sticks.
- Console output is decoded with a streaming UTF-8/ANSI/CRLF state, so characters
  and colour sequences split across 2048-byte reads are no longer corrupted.
- The Console follows new output while a command runs until the user scrolls up.
- Closing the conflict resolver with the window close button asks before
  discarding edits and refreshes the main window afterwards.
- Switching repositories clears the old commit list, history scroll position and
  selection, so a stale diff from the previous repository is not shown.
- A partially staged file keeps the selection on its Staged or Unstaged row
  instead of jumping to the other copy after a refresh.
- Disabled buttons and checkboxes no longer receive clicks through their
  wrappers.
- Added and removed lines whose text starts with `++`/`--`, and context lines
  starting with `@@`, are now coloured correctly in diffs.
- Untracked binary files show `(binary or large file)` instead of an OS error.
- Left/Right/Home no longer reset the selection in the branch inspector.
- The recent-repository list is clamped to its visible height and cannot render
  blank after entries are removed.
- Git installed outside `PATH` is now found in its usual Program Files locations.
- Output written to a Git command's stdin no longer risks a deadlock with large
  input; the update page no longer flashes a console window.

## [1.6.1] - 2026-12-06

### Fixed

- Commands run in the Console now keep quoted arguments intact. Previously the
  Windows shell wrapper passed the quote characters to Git, so a command such as
  `git push -u origin "yadaun"` failed with `src refspec "yadaun" does not match
  any` even when the branch existed. This also affected commit messages, paths
  with spaces, and clone destinations.
- Arguments passed to the Console are now quoted for `cmd.exe` without doubling
  Windows backslashes, so cloning into normal Windows paths and pushing branches
  use the correct path and refspec text.

## [1.6.0] - 2026-12-04

### Added

- Clone a repository from the start screen or the **Repo** dropdown: paste an
  HTTPS or SSH URL, pick a destination folder, and watch `git clone` progress in
  the Console. The cloned repository opens automatically.
- Branch management from the branch inspector's **Actions** dropdown, or by
  right-clicking a branch: switch, merge into the current branch, rename, delete
  and copy the branch name.
- A **Stash** tab with **Save changes** and an **Actions** dropdown for apply,
  pop and drop. Untracked files are included when saving.
- `Ctrl+4` opens the Stash tab.

### Changed

- The repository menu button is now labelled **Repo** instead of **Open repo**,
  since it opens both opening and cloning actions.
- Dropdown menus open at fixed anchors beneath their buttons, and right-click
  branch actions open at the pointer, so menus no longer follow the cursor.
- Working tree changes list **Unstaged** first and **Staged** second, so staging
  a file moves it down instead of swapping the two sections.

### Fixed

- Dropdown menus no longer clip off the right or bottom edge of the window.

## [1.5.4] - 2026-12-04

### Fixed

- Console output and open diffs now follow the current theme colours when you
  switch themes, so text written under a dark theme stays readable in the light
  theme instead of remaining pale.

## [1.5.3] - 2026-12-04

### Added

- The main window refreshes the working tree, branches and commit history when
  it regains focus, so switching back from a terminal or editor shows current
  state. This can be turned off in **Settings → General**.

### Fixed

- Checkbox check marks are drawn as a centred icon instead of a clipped text
  glyph, so they no longer look squished.

## [1.5.2] - 2026-12-04

### Added

- Automatic startup updates now show an animated "Downloading update" popup with
  an indeterminate progress bar, a bobbing download arrow and loading dots. It
  blocks the main window until the update finishes, and if the download fails it
  stays open with the error and a Close button. Manual updates from Settings keep
  their existing behaviour.

## [1.5.1] - 2026-12-04

### Fixed

- The help guide chapter list now scrolls when the window is short, and the
  Previous/Next buttons stay clickable instead of being covered by list rows.
- The main window now remembers its resized windowed size and whether it was
  maximized, so it no longer reopens at full-screen size every time.

## [1.5.0] - 2026-12-03

### Added

- Full-text search in the built-in Git guide. Typing filters chapters by title,
  caption and body text, highlights the first match and jumps to it. `Ctrl+F`
  selects the query and `Up`/`Down` walk the results.
- Settings window (`Ctrl+,` or the top-bar button) with vertical page navigation
  on the left. **General** holds application behaviour and updates; **Appearance**
  holds the four themes: Default, Freezing White, Blackout, and a Custom theme
  with RGB sliders for every palette element. Changes apply immediately and are
  saved with the window state.
- Automatic updates from `https://github.com/Echo-SGA/EchoGit2/releases`. The
  General page has an enable/disable switch, a current-version readout, manual
  "Check for updates" and "Install" actions, and a link to the release page.
  When enabled, release builds check on startup, download `EchoGit2.exe`, swap
  it in and restart automatically.
- The command index chapter now lists the remaining Git commands in both
  languages instead of showing an empty body.
- Releases now include a `EchoGit2-<version>.zip` archive for manual downloads.
  The standalone `EchoGit2.exe` asset is still published because the built-in
  updater downloads that file directly.

## [1.4.1] - 2026-12-02

### Added

- Animated loading feedback. While a refresh, git action or long console
  command is running, a thin accent sweep moves along the bottom of the top bar
  and breathing dots appear next to the working status text.
- Menus and popups now fade in with a subtle downward drift: context menus, the
  branch inspector's author picker, console suggestions, and the conflict
  resolver menu.
- Opening a repository shows the loading indicator while the first status,
  history and branch queries run.

### Changed

- The branch inspector reloads in the background, keeping the window
  responsive and showing a small loader in its toolbar.
- Loading animations run at the display's native frame rate instead of a
  30 fps cap, and still honour the system reduced-motion setting.

## [1.4.0] - 2026-12-02

### Changed

- Refreshes are much faster. The commit history is reloaded only when `HEAD`
  changes, so staging, unstaging and working-tree edits no longer re-read and
  re-parse 250 commits. Status, history and branch queries run in parallel.
- The changed-files list caches row layout and no longer clones every row on
  each frame, so scrolling and repainting stay smooth with large working trees.
- Diff parsing for working-tree and commit diffs now happens off the UI thread,
  and an unchanged selected file is not re-diffed on background refreshes.
- Console trimming drops old output in one pass instead of shifting the buffer
  line by line, keeping long console sessions responsive.
- The branch inspector caches its filtered and sorted rows, author list and
  user-branch count; repaints no longer re-sort or rebuild them.
- Git output parsing allocates less: command output is decoded without an extra
  copy, CR stripping no longer copies whole buffers, and log and branch fields
  are parsed without per-entry vectors.
- The status-bar summary is rebuilt once per refresh instead of every frame.
- Background refreshes no longer reset the history scroll position when the
  commit list has not changed.

### Fixed

- Manual refresh still updates relative commit dates even when `HEAD` has not
  moved.

## [1.3.0] - 2026-12-02

### Added

- **Branch inspector** window, opened from the branch selector. It lists every
  local and remote branch with its tip author, relative update time and
  subject, supports searching by name, author or subject, sorts by last
  update, author or name, and highlights branches authored by you. An author
  dropdown restricts the list to a single author, and the list has a draggable
  scrollbar. Double-click or press Enter to switch, Esc to close.
- Author identities in the branch inspector now come from the GitHub login in
  `users.noreply.github.com` commit emails, so one person changing their
  display name no longer appears as several authors. The Author sort and the
  author dropdown follow that login.
- The branch inspector's author picker scrolls on its own; wheeling over it no
  longer scrolls the branch list underneath.

### Fixed

- Menu items now run their action reliably. The full-screen dismiss layer
  received the mouse-down before the item's mouse-up handler, so menus closed
  without doing anything.
- Diff and commit-detail panes now scroll horizontally when a line is wider
  than the pane. Drag the scrollbar at the bottom, Shift+wheel, or use a
  trackpad's horizontal gesture; long lines are no longer cut off.

## [1.2.2] - 2026-12-02

### Added

- Delayed tooltips on buttons and checkboxes. Resting the pointer for 700 ms
  shows a small themed bubble describing the action, so glyph buttons such as
  refresh and the conflict arrows are no longer a guessing game.
- The **Amend last commit** checkbox explains itself: it adds the staged
  changes to the previous commit instead of creating a new one.
- The conflict resolver's **Stage after saving** checkbox also has an
  explanation.

## [1.2.1] - 2026-12-02

### Fixed

- Tab in the console now completes the highlighted suggestion. The GPUI base
  layer binds Tab to focus traversal in its `Root` context, which consumed the
  key before the app's key listener ran; completion is now bound to an app
  action in a deeper `EchoGit` key context.

## [1.2.0] - 2026-12-02

EchoGit2 is now a native Rust application built directly on GPUI, the same UI
layer Zed uses. This release keeps the 1.1.0 feature set and the same dark
three-pane layout, but removes the .NET Framework dependency and ships as one
self-contained executable.

### Added

- Native Rust/GPUI implementation of every window: main window, bilingual
  help, interactive console, conflict resolver, menus, dialogs and tooltips.
- Single-file `EchoGit2.exe` that runs on a clean Windows 10/11 install with
  only [Git for Windows](https://git-scm.com/download/win) present.
- Multi-resolution application icon (16-256 px) and pre-scaled in-app logo, so
  the title bar, taskbar and About/help header stay crisp on every DPI.
- In-app guide rebuilt in GPUI with the original 18 chapters and 16 hand-drawn
  diagrams, in English and Russian, laid out coordinate-for-coordinate like the
  WinForms version.

### Fixed

- The changed-files list no longer leaves a blank gap above the commit box; the
  list, history and diff panes now fill their real available height.
- Long paths in the changed-files list, history rows and recent-repository list
  no longer slide underneath the scrollbar; they ellipsize before the track.
- Hover highlighting in lists, tabs, buttons, menu items and the help chapter
  list now repaints immediately on mouse move instead of only after scrolling.
- Help chapter rows are inset correctly and no longer overflow the panel.
- The window title now always matches the compiled version.

### Changed

- Replaced the C#/WinForms codebase with Rust; the C# sources remain available
  in the repository history.
- Release binaries no longer require .NET Framework 4.8.

## [1.1.0] - 2026-12-01

### Added

- Three-pane bilingual help window (English/Russian) with 18 chapters covering
  everyday Git use, safety rules, a command index and 16 explanatory diagrams.
- Language switch that preserves the current chapter and window geometry.
- Chapter navigation, previous/next buttons and a chapter counter.

### Fixed

- Help header language-switch spacing and alignment matched the original layout.
- Diagram sub-labels wrap the same way as the original GDI+ drawings.

## [1.0.0] - 2026-11-29

### Added

- Initial dark-themed WinForms Git client with staged/unstaged change groups,
  coloured status badges and diffs.
- Stage, unstage, stage all, discard and delete-untracked actions with
  confirmation.
- Commit message box with `Ctrl+Enter`, amend, branch switching and branch
  creation.
- History list with commit details and diffs.
- Real interactive console with streaming stdout/stderr, ANSI colours, stdin
  forwarding, command history and quick commands.
- Fetch/pull/push progress in the console, automatic upstream setup on first
  push, and ahead/behind counts.
- Welcome screen with recent repositories and drag-and-drop.
- Window size, splitter position and last repository persistence.

[1.7.0]: https://github.com/Echo-SGA/EchoGit2/compare/v1.6.1...v1.7.0
[1.6.1]: https://github.com/Echo-SGA/EchoGit2/compare/v1.6.0...v1.6.1
[1.6.0]: https://github.com/Echo-SGA/EchoGit2/compare/v1.5.4...v1.6.0
[1.5.4]: https://github.com/Echo-SGA/EchoGit2/compare/v1.5.3...v1.5.4
[1.5.3]: https://github.com/Echo-SGA/EchoGit2/compare/v1.5.2...v1.5.3
[1.5.2]: https://github.com/Echo-SGA/EchoGit2/compare/v1.5.1...v1.5.2
[1.5.1]: https://github.com/Echo-SGA/EchoGit2/compare/v1.5.0...v1.5.1
[1.5.0]: https://github.com/Echo-SGA/EchoGit2/compare/v1.4.1...v1.5.0
[1.4.1]: https://github.com/Echo-SGA/EchoGit2/compare/v1.4.0...v1.4.1
[1.4.0]: https://github.com/Echo-SGA/EchoGit2/compare/v1.3.0...v1.4.0
[1.3.0]: https://github.com/Echo-SGA/EchoGit2/compare/v1.2.2...v1.3.0
[1.2.2]: https://github.com/Echo-SGA/EchoGit2/compare/v1.2.1...v1.2.2
[1.2.1]: https://github.com/Echo-SGA/EchoGit2/compare/v1.2.0...v1.2.1
[1.2.0]: https://github.com/Echo-SGA/EchoGit2/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/Echo-SGA/EchoGit2/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/Echo-SGA/EchoGit2/releases/tag/v1.0.0
