# Creates (or reuses) the GitHub release for the version in Cargo.toml,
# uploads dist\EchoGit2.exe and dist\EchoGit2-<version>.zip, and publishes
# the release. The standalone executable asset is what the built-in updater
# downloads; the zip is the normal download for people.
#
# Prerequisites:
#   - run build.ps1 so both dist artifacts exist and match the version
#   - a github.com entry in %USERPROFILE%\.git-credentials
#
# Usage:
#   powershell -File tools\create-release.ps1
#   powershell -File tools\create-release.ps1 -KeepDraft
#   powershell -File tools\create-release.ps1 -ReleaseId 123456789

param(
    [int64]$ReleaseId = 0,
    [switch]$KeepDraft
)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Push-Location $root
try {
    # --- version and artifact -------------------------------------------------
    $cargo = Get-Content (Join-Path $root "Cargo.toml") -Encoding UTF8
    $m = [regex]::Match(($cargo -join "`n"), '(?m)^version\s*=\s*"([^"]+)"')
    if (-not $m.Success) { throw "Could not read version from Cargo.toml" }
    $version = $m.Groups[1].Value
    $tag = "v$version"

    $exe = Join-Path $root "dist\EchoGit2.exe"
    if (-not (Test-Path $exe)) { throw "Missing $exe - run build.ps1 first" }
    $vi = (Get-Item $exe).VersionInfo
    $sizeKb = [math]::Round((Get-Item $exe).Length / 1KB, 0)
    Write-Output ("asset: dist\EchoGit2.exe  $sizeKb KB  version " + $vi.FileVersion)
    if ($vi.FileVersion -ne $version) {
        throw "dist\EchoGit2.exe is version $($vi.FileVersion), expected $version - rebuild first"
    }

    $zip = Join-Path $root "dist\EchoGit2-$version.zip"
    if (-not (Test-Path $zip)) { throw "Missing $zip - run build.ps1 first" }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        $entry = $archive.Entries |
            Where-Object { $_.FullName -eq "EchoGit2.exe" } |
            Select-Object -First 1
        if (-not $entry) { throw "$zip does not contain EchoGit2.exe" }
        if ($entry.Length -ne (Get-Item $exe).Length) {
            throw "$zip does not contain the current dist\EchoGit2.exe - rebuild first"
        }
    }
    finally {
        $archive.Dispose()
    }
    $zipKb = [math]::Round((Get-Item $zip).Length / 1KB, 0)
    Write-Output ("asset: dist\EchoGit2-$version.zip  $zipKb KB  contains EchoGit2.exe")

    # --- release notes from CHANGELOG.md -------------------------------------
    $changelog = Get-Content (Join-Path $root "CHANGELOG.md") -Raw -Encoding UTF8
    $sectionPattern = '(?ms)^## \[' + [regex]::Escape($version) + '\][^\r\n]*\r?\n(.*?)(?=^## \[|\z)'
    $section = [regex]::Match($changelog, $sectionPattern)
    if (-not $section.Success) { throw "No [$version] section found in CHANGELOG.md" }
    $whatsNew = $section.Groups[1].Value.Trim()

    $notes = @"
**EchoGit2 $version** - a fast, friendly, dark-themed Git client for Windows.

Download ``EchoGit2-$version.zip``, unpack ``EchoGit2.exe`` and run it. No installer, no runtime to download, no Electron and no browser engine. It only needs Git for Windows.

The standalone ``EchoGit2.exe`` asset is also attached because the built-in updater downloads that file directly.

## Requirements
- Windows 10 or Windows 11 (x64)
- Git for Windows (https://git-scm.com/download/win)

## What's new
$whatsNew
"@

    # --- read the stored git credential for github.com (never printed) -------
    $line = (Get-Content (Join-Path $env:USERPROFILE ".git-credentials") |
        Where-Object { $_ -match "github\.com" } | Select-Object -First 1)
    if (-not $line) { throw "No github.com entry found in .git-credentials" }
    $cred = [regex]::Match($line, '^https://([^:]*):([^@]*)@github\.com')
    if (-not $cred.Success) { throw "Could not parse the github.com credential line" }
    $user = [Uri]::UnescapeDataString($cred.Groups[1].Value)
    $token = [Uri]::UnescapeDataString($cred.Groups[2].Value)

    $auth = "Basic " + [Convert]::ToBase64String(
        [Text.Encoding]::UTF8.GetBytes($user + ":" + $token))
    $headers = @{
        Authorization  = $auth
        Accept         = "application/vnd.github+json"
        "X-ApiVersion" = "2022-11-28"
        "User-Agent"   = "echogit2-release"
    }
    $repo = "Echo-SGA/EchoGit2"

    # --- create a draft, or reuse an existing release for this tag ----------
    $rel = $null
    if ($ReleaseId -gt 0) {
        $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/$ReleaseId" -Headers $headers
        Write-Output ("reusing release id=" + $rel.id + " tag=" + $rel.tag_name + " draft=" + $rel.draft)
    }
    else {
        try {
            $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/tags/$tag" -Headers $headers
            Write-Output ("found existing release id=" + $rel.id + " tag=" + $rel.tag_name + " draft=" + $rel.draft)
        }
        catch {
            $body = @{
                tag_name         = $tag
                target_commitish = "main"
                name             = "EchoGit2 $version"
                body             = $notes
                draft            = $true
                prerelease       = $false
            } | ConvertTo-Json -Depth 6
            $bodyBytes = [Text.Encoding]::UTF8.GetBytes($body)
            $rel = Invoke-RestMethod -Method Post -Uri "https://api.github.com/repos/$repo/releases" `
                -Headers $headers -ContentType "application/json; charset=utf-8" -Body $bodyBytes
            Write-Output ("created release id=" + $rel.id + " tag=" + $rel.tag_name + " draft=" + $rel.draft)
        }
    }

    # Keep the notes in sync when reusing a release.
    $patchBody = @{ name = "EchoGit2 $version"; body = $notes } | ConvertTo-Json -Depth 6
    $patchBytes = [Text.Encoding]::UTF8.GetBytes($patchBody)
    $rel = Invoke-RestMethod -Method Patch -Uri "https://api.github.com/repos/$repo/releases/$($rel.id)" `
        -Headers $headers -ContentType "application/json; charset=utf-8" -Body $patchBytes

    # Make sure the release uses our version tag. GitHub occasionally falls back
    # to an auto-generated "untagged-..." tag when a draft is published, so
    # retarget explicitly instead of relying on the create response.
    if ($rel.tag_name -ne $tag) {
        $fixBody = @{ tag_name = $tag; target_commitish = "main" } | ConvertTo-Json
        $rel = Invoke-RestMethod -Method Patch -Uri "https://api.github.com/repos/$repo/releases/$($rel.id)" `
            -Headers $headers -ContentType "application/json; charset=utf-8" `
            -Body ([Text.Encoding]::UTF8.GetBytes($fixBody))
        Write-Output ("retargeted release to tag=" + $rel.tag_name)
    }

    # --- attach the updater executable and the zip archive --------------------
    $assetSpecs = @(
        @{ Name = "EchoGit2.exe"; Path = $exe; Type = "application/octet-stream" },
        @{ Name = "EchoGit2-$version.zip"; Path = $zip; Type = "application/zip" }
    )
    $uploadBase = $rel.upload_url.Split('{')[0]
    if (-not $uploadBase) {
        $uploadBase = "https://uploads.github.com/repos/$repo/releases/$($rel.id)/assets"
    }
    foreach ($spec in $assetSpecs) {
        foreach ($a in @($rel.assets)) {
            if ($a.name -eq $spec.Name) {
                Invoke-RestMethod -Method Delete -Uri $a.url -Headers $headers | Out-Null
                Write-Output ("removed old asset " + $a.name + " id=" + $a.id)
            }
        }
        $uploadUri = $uploadBase + "?name=" + [Uri]::EscapeDataString($spec.Name)
        $bytes = [IO.File]::ReadAllBytes($spec.Path)
        $asset = Invoke-RestMethod -Method Post -Uri $uploadUri -Headers $headers `
            -ContentType $spec.Type -Body $bytes
        Write-Output ("asset " + $asset.name + " size=" + $asset.size + " state=" + $asset.state)
    }

    # Re-read the draft so we can confirm the updater's executable asset exists
    # before anyone can download this release.
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/$($rel.id)" -Headers $headers
    $assetNames = @($rel.assets | ForEach-Object { $_.name })
    foreach ($required in @("EchoGit2.exe", "EchoGit2-$version.zip")) {
        if (-not ($assetNames -contains $required)) {
            throw "Release is missing required asset $required"
        }
    }
    Write-Output ("assets ready: " + ($assetNames -join ", "))

    if ($KeepDraft) {
        Write-Output ("draft kept: " + $rel.html_url)
        return
    }

    # --- publish -------------------------------------------------------------
    Invoke-RestMethod -Method Patch -Uri "https://api.github.com/repos/$repo/releases/$($rel.id)" `
        -Headers $headers -ContentType "application/json" `
        -Body ([Text.Encoding]::UTF8.GetBytes((@{ draft = $false } | ConvertTo-Json))) | Out-Null

    $check = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -Headers $headers
    if ($check.tag_name -ne $tag) {
        $fixBody = @{ tag_name = $tag; target_commitish = "main" } | ConvertTo-Json
        Invoke-RestMethod -Method Patch -Uri "https://api.github.com/repos/$repo/releases/$($rel.id)" `
            -Headers $headers -ContentType "application/json; charset=utf-8" `
            -Body ([Text.Encoding]::UTF8.GetBytes($fixBody)) | Out-Null
        $check = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -Headers $headers
    }
    $checkNames = @($check.assets | ForEach-Object { $_.name })
    foreach ($required in @("EchoGit2.exe", "EchoGit2-$version.zip")) {
        if (-not ($checkNames -contains $required)) {
            throw "Published release is missing required asset $required"
        }
    }
    $zipAsset = $check.assets |
        Where-Object { $_.name -eq "EchoGit2-$version.zip" } |
        Select-Object -First 1
    $exeAsset = $check.assets |
        Where-Object { $_.name -eq "EchoGit2.exe" } |
        Select-Object -First 1
    Write-Output ("published tag=" + $check.tag_name + " name=" + $check.name +
        " assets=" + $checkNames.Count + " url=" + $check.html_url)
    Write-Output ("download=" + $zipAsset.browser_download_url)
    Write-Output ("updater=" + $exeAsset.browser_download_url)
}
finally {
    Pop-Location
}
