# Reuse an existing draft release instead of making a new one:
#   powershell -File create-release.ps1 -ReleaseId 462455632
param([int64]$ReleaseId = 0)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)

# --- read the stored git credential for github.com (never printed) ---
$line = (Get-Content (Join-Path $env:USERPROFILE ".git-credentials") |
    Where-Object { $_ -match "github\.com" } | Select-Object -First 1)
if (-not $line) { throw "No github.com entry found in .git-credentials" }
$m = [regex]::Match($line, '^https://([^:]*):([^@]*)@github\.com')
if (-not $m.Success) { throw "Could not parse the github.com credential line" }
$user = [Uri]::UnescapeDataString($m.Groups[1].Value)
$token = [Uri]::UnescapeDataString($m.Groups[2].Value)
Write-Output ("credential user: " + $user)

$auth  = "Basic " + [Convert]::ToBase64String(
    [Text.Encoding]::UTF8.GetBytes($user + ":" + $token))
$headers = @{
    Authorization = $auth
    Accept        = "application/vnd.github+json"
    "X-ApiVersion" = "2022-11-28"
    "User-Agent"   = "echogit2-release"
}
$repo = "Echo-SGA/EchoGit2"
$exe  = Join-Path $root "dist\EchoGit2.exe"
if (-not (Test-Path $exe)) { throw "Missing $exe - run build.ps1 first" }

$vi = (Get-Item $exe).VersionInfo
$sizeKb = [math]::Round((Get-Item $exe).Length / 1KB, 0)
Write-Output ("asset: dist\EchoGit2.exe  $sizeKb KB  version " + $vi.FileVersion)

$notes = @"
**EchoGit2 1.0.0** - a fast, friendly, dark-themed Git client for Windows with a real interactive Git console.

Download ``EchoGit2.exe`` and run it. No installer, no runtime to download, no Electron, no browser engine. It uses the .NET Framework 4.8 that ships with Windows 10 and 11, and drives the ``git`` you already have installed.

## Requirements
- Windows 10 or Windows 11 (x64 or ARM64)
- [Git for Windows](https://git-scm.com/download/win) available in ``PATH`` (or at the standard install location)

## What's in 1.0.0

### Working tree
- Staged and unstaged changes in two groups with colored status badges (``M``, ``A``, ``D``, ``R``, ``U``, ``?``)
- Colored diff view for staged, unstaged and untracked files
- Stage, unstage, stage all, discard changes, delete untracked files (with confirmation)
- Rename detection and conflict markers
- Right-click actions: open file, reveal in Explorer, copy path

### Commits and branches
- Commit message box with **Ctrl+Enter** to commit
- Amend the last commit
- Branch dropdown, switch branches in one click, create a new branch from HEAD
- History list with hash, subject, author and relative time; full commit detail and diff below

### Interactive console
- A real shell: every command goes through ``cmd.exe`` in the repository directory, so pipes, flags and scripts all work
- Live streaming of stdout **and** stderr with UTF-8 output
- Handles ``\r`` progress updates (fetch/push/clone), ANSI SGR colors and backspace
- **stdin is forwarded** while a command runs - interactive commands such as ``git add -p``, ``git rebase -i`` or ``git commit`` prompts work
- **Stop** button (or Ctrl+C) kills the whole process tree
- Follows the output while you stay at the bottom; if you scroll up during a long command, the view stays where you put it
- Command history with Up/Down, ``clear``/``cls``, and ``cd`` inside the console
- Quick chips: ``status``, ``log``, ``fetch``, ``pull``, ``push``
- The file list refreshes automatically when a console command finishes

### Remote operations
- Fetch, Pull and Push stream their progress into the console
- Push automatically sets the upstream (``-u origin <branch>``) the first time
- Ahead/behind counts and upstream name in the status bar

### App
- Dark title bar on Windows 10/11, version shown in the title
- Welcome screen with recent repositories (double-click to open), Open button, drag-and-drop
- Custom thin dark scrollbars in the diff, history detail, commit diff and console views - no light system scrollbars anywhere
- Window size, splitter position and last repository remembered in ``%APPDATA%\EchoGit2``

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| ``Ctrl+O`` | Open a repository |
| ``F5`` | Refresh status, history and branches |
| ``Ctrl+Enter`` | Commit |
| ``Ctrl+1`` / ``Ctrl+2`` / ``Ctrl+3`` | Diff / History / Console tab |
| ``Ctrl+L`` | Jump to the console input |
| ``Enter`` | Run a console command, or send a line to the running command |
| ``Up`` / ``Down`` | Console command history |
| ``Ctrl+C`` | Stop the running console command |
| ``Esc`` | Close a dialog |
"@

# --- create the release (draft first so the asset upload is atomic) ---
$body = @{
    tag_name         = "v1.0.0"
    target_commitish = "main"
    name             = "EchoGit2 1.0.0"
    body             = $notes
    draft            = $true
    prerelease       = $false
} | ConvertTo-Json -Depth 6

if ($ReleaseId -gt 0)
{
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/$ReleaseId" -Headers $headers
    Write-Output ("reusing release id=" + $rel.id + " tag=" + $rel.tag_name + " draft=" + $rel.draft)
}
else
{
    $rel = Invoke-RestMethod -Method Post -Uri "https://api.github.com/repos/$repo/releases" `
        -Headers $headers -ContentType "application/json" -Body $body
    Write-Output ("created release id=" + $rel.id + " tag=" + $rel.tag_name + " draft=" + $rel.draft)
}

# --- attach the executable (assets upload through the dedicated upload host) ---
$uploadBase = $rel.upload_url.Split('{')[0]
if (-not $uploadBase) { $uploadBase = "https://uploads.github.com/repos/$repo/releases/$($rel.id)/assets" }
$uploadUri = "$uploadBase`?name=EchoGit2.exe"
foreach ($a in @($rel.assets))
{
    if ($a.name -eq "EchoGit2.exe") {
        Invoke-RestMethod -Method Delete -Uri $a.url -Headers $headers | Out-Null
        Write-Output ("removed old asset id=" + $a.id)
    }
}
$bytes = [IO.File]::ReadAllBytes($exe)
$asset = Invoke-RestMethod -Method Post -Uri $uploadUri -Headers $headers `
    -ContentType "application/octet-stream" -Body $bytes
Write-Output ("asset " + $asset.name + " size=" + $asset.size + " state=" + $asset.state)
Write-Output ("browser_download_url=" + $asset.browser_download_url)

# --- publish ---
Invoke-RestMethod -Method Patch -Uri "https://api.github.com/repos/$repo/releases/$($rel.id)" `
    -Headers $headers -ContentType "application/json" `
    -Body (@{ draft = $false } | ConvertTo-Json) | Out-Null

$check = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -Headers $headers
Write-Output ("published tag=" + $check.tag_name + " name=" + $check.name + `
    " assets=" + $check.assets.Count + " url=" + $check.html_url)
Write-Output ("tag_line=" + $check.assets[0].browser_download_url)
