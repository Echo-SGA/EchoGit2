# Test harness for EchoGit2.
#
# Runs the full core test suite: git layer against temporary repositories,
# diff parsing, conflict parsing/painting, console ANSI handling, command
# suggestions, settings helpers and the generated guide data.
#
#   .\run-tests.ps1            core tests
#   .\run-tests.ps1 -Smoke     also build and launch the real window once
#   .\run-tests.ps1 -NoCapture show test stdout
param(
    [switch]$NoCapture,
    [switch]$Smoke
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Push-Location $root
try {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        $env:Path += ";$env:USERPROFILE\.cargo\bin"
    }

    $cargoArgs = @('test', '--bin', 'echogit')
    if ($NoCapture) { $cargoArgs += @('--', '--nocapture') }

    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Tests failed (exit $LASTEXITCODE)." -ForegroundColor Red
        exit $LASTEXITCODE
    }
    Write-Host "All core tests passed." -ForegroundColor Green

    if ($Smoke) {
        Write-Host "Smoke test: building and launching the app..." -ForegroundColor Cyan
        & cargo build
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

        $exe = Join-Path $root 'target\debug\echogit.exe'
        $proc = Start-Process $exe -ArgumentList $root -PassThru
        $deadline = (Get-Date).AddSeconds(20)
        $title = ''
        while ((Get-Date) -lt $deadline) {
            Start-Sleep -Milliseconds 250
            $proc.Refresh()
            if ($proc.HasExited) { break }
            if ($proc.MainWindowTitle) { $title = $proc.MainWindowTitle; break }
        }
        $alive = -not $proc.HasExited
        if ($alive) { $proc.Kill(); $proc.WaitForExit() }

        if (-not $alive -or $title -notlike 'EchoGit2*') {
            Write-Host "Smoke test failed (window title: '$title')." -ForegroundColor Red
            exit 1
        }
        Write-Host "Smoke test passed: window '$title'." -ForegroundColor Green
    }
}
finally {
    Pop-Location
}
