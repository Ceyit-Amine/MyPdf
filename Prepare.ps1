# Reconstruct the working source in a new, ignored folder. No upstream remote is added to MyPdf.
[CmdletBinding()]
param([string]$BaseRepository = 'https://github.com/storytold/pdfcraft.git')
$ErrorActionPreference = 'Stop'
$revision = '04ca55ba5130260adc25934746d8f6a14d93fc09'
$work = Join-Path $PSScriptRoot 'work'
if (Test-Path -LiteralPath $work) { throw "The work directory already exists. Preserve any local edits and use a fresh checkout." }
function Invoke-SourceGit {
    & git -C $work @args
    if ($LASTEXITCODE -ne 0) { throw "Git failed while preparing MyPdf." }
}
New-Item -ItemType Directory -Path $work | Out-Null
Invoke-SourceGit init -q
Invoke-SourceGit config core.autocrlf false
Invoke-SourceGit fetch --depth=1 --no-tags $BaseRepository $revision
Invoke-SourceGit checkout -q --detach $revision
$patch = Join-Path $PSScriptRoot 'mypdf.patch'
Invoke-SourceGit apply --check $patch
Invoke-SourceGit apply $patch
$src = Join-Path $PSScriptRoot 'src'
Get-ChildItem -LiteralPath $src -Recurse -File | ForEach-Object {
    $destination = Join-Path $work $_.FullName.Substring($src.Length + 1)
    New-Item -ItemType Directory -Force -Path (Split-Path $destination) | Out-Null
    Copy-Item -LiteralPath $_.FullName -Destination $destination -Force
}
foreach ($file in 'Build-MyPdf.ps1','MyPdf.md','mypdf-build.toml') {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot $file) -Destination $work
}
Write-Host 'Source ready. Run .\work\Build-MyPdf.ps1 from the repository root.'
