# Builds EchoGit2 for Windows and copies the single-file binary to dist\.
$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root
try {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        $env:Path += ";$env:USERPROFILE\.cargo\bin"
    }
    # Cargo writes progress and warnings to stderr; with ErrorActionPreference=Stop
    # PowerShell 5.1 would treat those as terminating errors, so relax it just
    # for the build and check the native exit code instead.
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    & cargo build --release
    $code = $LASTEXITCODE
    $ErrorActionPreference = $previous
    if ($code -ne 0) { throw "cargo build failed with exit code $code" }
    $dist = Join-Path $root 'dist'
    New-Item -ItemType Directory -Force $dist | Out-Null
    Copy-Item (Join-Path $root 'target\release\echogit.exe') (Join-Path $dist 'EchoGit2.exe') -Force
    Write-Host "Built $dist\EchoGit2.exe"
}
finally {
    Pop-Location
}
