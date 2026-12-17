# Builds Oxid and puts the release together: dist\oxid-<version>-windows-x64.zip and its SHA-256.
#
#   .\build.ps1                 fetch WinRust (the commit in winrust.lock), apply Oxid to it, build, package
#   .\build.ps1 -KeepTree       build and package build\winrust as it is now (while working on Oxid: see capture.ps1)
#
# Needs git and Rust (stable, MSVC toolchain). Everything it makes is in build\ and dist\.
param([string]$Version = "0.2.3", [switch]$KeepTree)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$src = "$root\build\winrust"

$pin = @{}
Get-Content "$root\winrust.lock" | ForEach-Object { if ($_ -match '^\s*(\w+)\s*=\s*(\S+)') { $pin[$Matches[1]] = $Matches[2] } }
function Invoke-Git { git -C $src @args; if ($LASTEXITCODE -ne 0) { throw "git $($args -join ' ') failed" } }

if (-not $KeepTree) {
    # WinRust, exactly as it is at the pinned commit
    $stamp = "$root\build\winrust.commit"
    if (-not (Test-Path "$src\.git")) {
        New-Item -ItemType Directory -Force $src | Out-Null
        Invoke-Git init -q
        Invoke-Git remote add origin $pin.repository
        Invoke-Git config core.autocrlf false   # the files as the repository has them: the patch is made against those
    }
    if (-not (Test-Path $stamp) -or (Get-Content $stamp) -ne $pin.commit) {
        Write-Host "Fetching WinRust $($pin.version) ($($pin.commit.Substring(0, 7)))..."
        Invoke-Git fetch -q --depth 1 origin $pin.commit
        Set-Content $stamp $pin.commit -Encoding ascii
    }
    Invoke-Git checkout -q -f --detach $pin.commit
    Invoke-Git clean -q -fd                      # Oxid's files of an earlier build (target\ is ignored, so it stays)
    # ...then Oxid: its changes to WinRust's files, and its own files next to them
    Invoke-Git apply --whitespace=nowarn "$root\patches\winrust.patch"
    Copy-Item "$root\overlay\*" $src -Recurse -Force
}
if (-not (Test-Path "$src\plugins\oxid-settings\Cargo.toml")) { throw "build\winrust is not prepared: run .\build.ps1 without -KeepTree first" }

# Rust writes the full path of every source file into a program (for panic messages): the builder's home folder, and
# so their user name, would ship in the release. They are cut down to names that say nothing.
# (This variable replaces the flags of WinRust's .cargo\config.toml, so the static C runtime is asked for again here.)
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$src\target" }
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$flags = @("-C", "target-feature=+crt-static",
    "--remap-path-prefix=$env:USERPROFILE=~",
    "--remap-path-prefix=$cargoHome=cargo",
    "--remap-path-prefix=$src=oxid")
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
$env:OXID_VERSION = $Version  # the bar writes it into its diary
cargo build --release --locked --manifest-path "$src\Cargo.toml" -p topbar -p oxid-settings
$built = $LASTEXITCODE
Remove-Item Env:\CARGO_ENCODED_RUSTFLAGS
if ($built -ne 0) { throw "the build failed" }
foreach ($exe in "topbar.exe", "oxid-settings.exe") {
    $text = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes("$target\release\$exe"))
    if ($text.IndexOf($env:USERPROFILE, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "$exe still holds a path under $env:USERPROFILE" }
}

$name = "oxid-$Version-windows-x64"
$out = "$root\dist\$name"
Remove-Item $out, "$root\dist\$name.zip" -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item "$target\release\topbar.exe", "$target\release\oxid-settings.exe" $out
Copy-Item "$root\installer\*" $out -Recurse -Force
Compress-Archive -Path $out -DestinationPath "$root\dist\$name.zip"
$hash = (Get-FileHash "$root\dist\$name.zip" -Algorithm SHA256).Hash.ToLower()
Set-Content "$root\dist\$name.zip.sha256" "$hash  $name.zip" -Encoding ascii
Write-Host "$root\dist\$name.zip"
Write-Host "sha256 $hash"
