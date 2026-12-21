# Builds the release exe, embeds the app icon + version resource and copies
# the single portable executable to dist\ along with its SHA256 checksum.
#
# Usage: powershell -ExecutionPolicy Bypass -File tools\build-release.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# Find cargo: PATH first, then the usual rustup location.
$cargo = (Get-Command cargo -ErrorAction SilentlyContinue | Select-Object -First 1).Source
if (-not $cargo) {
    $candidates = @(
        (Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe')
    )
    if ($env:CARGO_HOME) { $candidates = @((Join-Path $env:CARGO_HOME 'bin\cargo.exe')) + $candidates }
    $cargo = $candidates | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
}
if (-not $cargo) { throw 'cargo not found - install Rust from https://rustup.rs' }

& $cargo build --release --workspace --locked
if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
if (-not $version) { throw 'version not found in Cargo.toml' }

$dist = Join-Path $root 'dist'
$exe = Join-Path $dist 'FidelKeys.exe'
New-Item -ItemType Directory -Force $dist | Out-Null
Get-Process FidelKeys -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force
Copy-Item (Join-Path $root 'target\release\FidelKeys.exe') $exe -Force

# Absolute paths: the resource-update API does not resolve PowerShell's location.
$python = (Get-Command python -ErrorAction SilentlyContinue | Select-Object -First 1).Source
if (-not $python) { throw 'python not found - install Python 3 to embed the icon and version' }
& $python (Join-Path $root 'tools\set_icon.py') $exe (Join-Path $root 'assets\icon\fidelkeys.ico')
if ($LASTEXITCODE -ne 0) { throw 'icon/version embedding failed' }

$hash = (Get-FileHash -Algorithm SHA256 -Path $exe).Hash.ToLower()
"$hash  FidelKeys.exe" | Out-File -FilePath (Join-Path $dist 'SHA256SUMS.txt') -Encoding ascii
$size = (Get-Item $exe).Length
Write-Host "dist\FidelKeys.exe v$version ready ($size bytes)"
Write-Host "sha256: $hash"
