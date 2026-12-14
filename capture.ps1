# Writes the work done in build\winrust back into this repository: changes to WinRust's own files become
# patches\winrust.patch, Oxid's own files (the ones WinRust does not have) are copied to overlay\.
#
# Working on Oxid:  .\build.ps1  ->  edit in build\winrust  ->  .\build.ps1 -KeepTree  ->  .\capture.ps1  ->  commit
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$src = "$root\build\winrust"
if (-not (Test-Path "$src\.git")) { throw "build\winrust does not exist yet: run .\build.ps1 first" }

# WinRust's files (Cargo.lock is the build's own business: it is kept whole, in overlay\)
git -C $src diff --binary --full-index "--output=$root\patches\winrust.patch" HEAD -- . ":(exclude)Cargo.lock"
if ($LASTEXITCODE -ne 0) { throw "git diff failed" }

# Oxid's files: everything in the tree that WinRust neither has nor ignores
$own = @(git -C $src ls-files --others --exclude-standard) + "Cargo.lock"
Remove-Item "$root\overlay" -Recurse -Force
foreach ($f in $own) {
    $to = Join-Path "$root\overlay" $f
    New-Item -ItemType Directory -Force (Split-Path $to -Parent) | Out-Null
    Copy-Item (Join-Path $src $f) $to
}
Write-Host "patches\winrust.patch and overlay\ ($($own.Count) files) are up to date."
