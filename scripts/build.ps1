param([switch]$Check, [switch]$DebugBuild)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if ($Check) {
    cargo fmt --check
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    cargo clippy --release --locked --all-targets -- -D warnings
    exit $LASTEXITCODE
}

$cargoArgs = @('build', '--release', '--locked')
if ($DebugBuild) {
    cargo build --locked
    exit $LASTEXITCODE
}

& cargo @cargoArgs
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$exe = Join-Path $root 'target\release\radio2000.exe'
Write-Host "Built $exe ($((Get-Item $exe).Length) bytes)"
