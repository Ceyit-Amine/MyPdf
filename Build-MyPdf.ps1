# Build the local Windows reader using a Rust MSVC toolchain and the Windows SDK.
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $env:PDFCRAFT_REQUIRE_WINRES = '1'
    $env:CARGO_PROFILE_DEV_DEBUG = '0'
    $env:CARGO_PROFILE_DEV_INCREMENTAL = 'false'
    cargo build --locked -p pdfcraft --config mypdf-build.toml
    if ($LASTEXITCODE -ne 0) { throw 'MyPdf build failed.' }
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
    $package = Join-Path $PSScriptRoot 'dist\MyPdf'
    New-Item -ItemType Directory -Force $package | Out-Null
    Copy-Item -LiteralPath (Join-Path $target 'debug\pdfcraft.exe') -Destination (Join-Path $package 'MyPdf.exe')
    Copy-Item -LiteralPath 'LICENSE-APACHE','LICENSE-MIT','NOTICE','ATTRIBUTION.md','MyPdf.md' -Destination $package
    Copy-Item -LiteralPath 'licenses' -Destination $package -Recurse -Force
    Get-Item (Join-Path $package 'MyPdf.exe')
} finally {
    Pop-Location
}
