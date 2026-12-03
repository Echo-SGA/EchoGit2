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
    $exe = Join-Path $dist 'EchoGit2.exe'
    Copy-Item (Join-Path $root 'target\release\echogit.exe') $exe -Force

    $cargo = Get-Content (Join-Path $root 'Cargo.toml') -Encoding UTF8
    $m = [regex]::Match(($cargo -join "`n"), '(?m)^version\s*=\s*"([^"]+)"')
    if (-not $m.Success) { throw "Could not read version from Cargo.toml" }
    $version = $m.Groups[1].Value
    $zip = Join-Path $dist "EchoGit2-$version.zip"
    if (Test-Path $zip) { Remove-Item $zip -Force }
    Compress-Archive -Path $exe -DestinationPath $zip -CompressionLevel Optimal

    Write-Host "Built $exe"
    Write-Host "Built $zip"
}
finally {
    Pop-Location
}
