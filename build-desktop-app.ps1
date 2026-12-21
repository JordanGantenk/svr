<#
.SYNOPSIS
    Membangun software desktop native Stardew Meshnet 64-bit & 32-bit (.exe + installer) via Tauri v2.
#>

param(
    [string]$RelayUrl = "",
    [ValidateSet("both", "64", "32")]
    [string]$Arch = "both"
)

$ErrorActionPreference = "Continue"
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$TauriAppDir = Join-Path $Root "apps\stardew-meshnet-tauri"
Set-Location $TauriAppDir

Write-Host "=== Build Stardew Meshnet Desktop (64-bit & 32-bit) ===" -ForegroundColor Cyan

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "[ERROR] cargo tidak ditemukan. Install Rust (rustup) terlebih dahulu." -ForegroundColor Red
    exit 1
}

$tauriCheck = & cargo tauri --version 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Host "[1/4] Memasang tauri-cli v2 (sekali saja)..." -ForegroundColor Yellow
    & cargo install tauri-cli --version "^2" --locked
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] Gagal memasang tauri-cli." -ForegroundColor Red
        exit 1
    }
}

if (-not $RelayUrl) {
    $RelayUrl = Read-Host "Masukkan URL Server Relay (kosongkan untuk default https://svr.nyvora.my.id)"
}
if ($RelayUrl.Trim()) {
    $env:DEFAULT_RELAY_SERVERS = $RelayUrl.Trim()
} else {
    $env:DEFAULT_RELAY_SERVERS = "https://svr.nyvora.my.id"
}
Write-Host "Server default ditanam ke aplikasi: $($env:DEFAULT_RELAY_SERVERS)" -ForegroundColor Yellow

# Pastikan ikon lengkap dari app-icon.png (Toucan)
if (Test-Path (Join-Path $TauriAppDir "app-icon.png")) {
    Write-Host "[2/4] Memastikan ikon aplikasi Toucan terbaru..." -ForegroundColor Green
    & cargo tauri icon "app-icon.png" | Out-Null
}

$targets = @()
if ($Arch -eq "both" -or $Arch -eq "64") {
    $targets += @{ Triple = "x86_64-pc-windows-msvc"; Label = "64-bit"; OutName = "Stardew-Meshnet-win-64bit.exe" }
}
if ($Arch -eq "both" -or $Arch -eq "32") {
    $targets += @{ Triple = "i686-pc-windows-msvc"; Label = "32-bit"; OutName = "Stardew-Meshnet-win-32bit.exe" }
}

Write-Host "[3/4] Memastikan target Rust Windows (64-bit & 32-bit)..." -ForegroundColor Green
foreach ($t in $targets) {
    & rustup target add $t.Triple
}

$distDir = Join-Path $Root "dist"
New-Item -ItemType Directory -Force -Path $distDir | Out-Null

Stop-Process -Name "Stardew-Meshnet" -Force -ErrorAction SilentlyContinue
Stop-Process -Name "Stardew-Meshnet-win-64bit" -Force -ErrorAction SilentlyContinue
Stop-Process -Name "Stardew-Meshnet-win-32bit" -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

Write-Host "[4/4] Memulai build desktop..." -ForegroundColor Green
foreach ($t in $targets) {
    Write-Host "  -> Membangun Windows $($t.Label) ($($t.Triple))..." -ForegroundColor Cyan
    & cargo tauri build --target $t.Triple
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] Build $($t.Label) gagal. Periksa pesan error di atas." -ForegroundColor Red
        exit 1
    }
    $exeSrc = Join-Path $TauriAppDir "src-tauri\target\$($t.Triple)\release\stardew-meshnet-tauri.exe"
    $exeDst = Join-Path $distDir $t.OutName
    if (Test-Path $exeSrc) {
        Copy-Item -Force $exeSrc $exeDst
        Write-Host "     Tersimpan: $exeDst" -ForegroundColor Green
    }
}

Write-Host ""
Write-Host "=== BUILD DESKTOP SELESAI ===" -ForegroundColor Cyan
Write-Host "File portable siap pakai:" -ForegroundColor Green
Get-ChildItem $distDir -Filter "Stardew-Meshnet-win-*.exe" | ForEach-Object {
    Write-Host "  $($_.FullName)" -ForegroundColor White
}
