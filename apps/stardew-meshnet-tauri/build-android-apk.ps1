<#
.SYNOPSIS
    Build Stardew Meshnet Android APK 64-bit (aarch64) & 32-bit (armv7) menggunakan Tauri v2.
    Jalankan dari folder apps/stardew-meshnet-tauri atau lewat build-android-apk.bat.
#>

param(
    [string]$RelayUrl = "",
    [switch]$DebugBuild,
    [ValidateSet("both", "64", "32")]
    [string]$Arch = "both"
)

$ErrorActionPreference = "Continue"
$AppDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$RootDir = Split-Path -Parent (Split-Path -Parent $AppDir)
Set-Location $AppDir

Write-Host "=== Build Stardew Meshnet Android APK (64-bit & 32-bit) ===" -ForegroundColor Cyan

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "[ERROR] cargo tidak ditemukan. Install Rust (rustup) dulu." -ForegroundColor Red
    exit 1
}

$tauriCheck = & cargo tauri --version 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Host "Tauri CLI belum terpasang. Memasang tauri-cli v2..." -ForegroundColor Yellow
    & cargo install tauri-cli --version "^2" --locked
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] Gagal memasang tauri-cli." -ForegroundColor Red
        exit 1
    }
}

if (-not $env:ANDROID_HOME -and -not $env:ANDROID_SDK_ROOT) {
    Write-Host "[ERROR] ANDROID_HOME belum diatur. Install Android Studio / Android SDK + NDK lalu set ANDROID_HOME dan NDK_HOME." -ForegroundColor Red
    exit 1
}

Write-Host "[1/5] Memastikan target Rust Android (64-bit aarch64 & 32-bit armv7)..." -ForegroundColor Green
& rustup target add aarch64-linux-android armv7-linux-androideabi

$androidGen = Join-Path $AppDir "src-tauri\gen\android"
if (-not (Test-Path $androidGen)) {
    Write-Host "[2/5] Menjalankan cargo tauri android init..." -ForegroundColor Green
    & cargo tauri android init
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] cargo tauri android init gagal." -ForegroundColor Red
        exit 1
    }
}

# Selalu terapkan ikon Toucan ke mipmap Android & ikon Tauri
if (Test-Path (Join-Path $AppDir "app-icon.png")) {
    Write-Host "[3/5] Menerapkan ikon Toucan ke Android APK..." -ForegroundColor Green
    & cargo tauri icon "app-icon.png"
}

# Salin network_security_config.xml, Foreground Service & MainActivity
$resXmlDir = Join-Path $androidGen "app\src\main\res\xml"
New-Item -ItemType Directory -Force -Path $resXmlDir | Out-Null
Copy-Item -Force (Join-Path $AppDir "android-templates\network_security_config.xml") (Join-Path $resXmlDir "network_security_config.xml")

$javaPkgDir = Join-Path $androidGen "app\src\main\java\id\stardew\meshnet"
if (Test-Path $javaPkgDir) {
    Copy-Item -Force (Join-Path $AppDir "android-templates\MeshnetForegroundService.kt") (Join-Path $javaPkgDir "MeshnetForegroundService.kt")
    Copy-Item -Force (Join-Path $AppDir "android-templates\MainActivity.kt") (Join-Path $javaPkgDir "MainActivity.kt")
}

$manifestPath = Join-Path $androidGen "app\src\main\AndroidManifest.xml"
if (Test-Path $manifestPath) {
    $manifest = [System.IO.File]::ReadAllText($manifestPath)
    $changed = $false
    if ($manifest -notmatch "networkSecurityConfig") {
        $manifest = $manifest -replace "<application", '<application android:networkSecurityConfig="@xml/network_security_config"'
        $changed = $true
    }
    $perms = @(
        'android.permission.FOREGROUND_SERVICE',
        'android.permission.FOREGROUND_SERVICE_DATA_SYNC',
        'android.permission.POST_NOTIFICATIONS',
        'android.permission.WAKE_LOCK'
    )
    foreach ($p in $perms) {
        if ($manifest -notmatch [regex]::Escape($p)) {
            $manifest = $manifest -replace "(<uses-permission[^>]*android\.permission\.INTERNET[^>]*/>)", "`$1`n    <uses-permission android:name=`"$p`" />"
            $changed = $true
        }
    }
    if ($manifest -notmatch "MeshnetForegroundService") {
        $svcTag = '        <service android:name=".MeshnetForegroundService" android:exported="false" android:foregroundServiceType="dataSync" />'
        $manifest = $manifest -replace "</application>", "$svcTag`n    </application>"
        $changed = $true
    }
    if ($changed) {
        [System.IO.File]::WriteAllText($manifestPath, $manifest, (New-Object System.Text.UTF8Encoding $false))
        Write-Host "[4/5] AndroidManifest.xml & Foreground Service diperbarui (UTF-8 tanpa BOM)." -ForegroundColor Green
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
Write-Host "Server default ditanam ke APK: $($env:DEFAULT_RELAY_SERVERS)" -ForegroundColor Yellow

$distDir = Join-Path $RootDir "dist"
New-Item -ItemType Directory -Force -Path $distDir | Out-Null

$modeName = if ($DebugBuild) { "debug" } else { "release" }
$targets = @()
if ($Arch -eq "both" -or $Arch -eq "64") {
    $targets += @{ TauriTarget = "aarch64"; ApkFolder = "arm64"; Label = "64-bit (arm64-v8a)"; OutName = "Stardew-Meshnet-android-64bit-$modeName.apk" }
}
if ($Arch -eq "both" -or $Arch -eq "32") {
    $targets += @{ TauriTarget = "armv7"; ApkFolder = "arm"; Label = "32-bit (armeabi-v7a)"; OutName = "Stardew-Meshnet-android-32bit-$modeName.apk" }
}

Write-Host "[5/5] Membangun APK ($modeName)..." -ForegroundColor Green
foreach ($t in $targets) {
    Write-Host "  -> Membangun Android $($t.Label)..." -ForegroundColor Cyan
    if ($DebugBuild) {
        & cargo tauri android build --apk --debug --target $t.TauriTarget
    } else {
        & cargo tauri android build --apk --target $t.TauriTarget
    }
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] Build APK $($t.Label) gagal. Periksa log di atas." -ForegroundColor Red
        exit 1
    }

    $apkRoot = Join-Path $androidGen "app\build\outputs\apk"
    $found = Get-ChildItem -Path $apkRoot -Recurse -Filter "*.apk" |
        Where-Object { $_.FullName -match $modeName -and ($_.FullName -match $t.ApkFolder -or $_.FullName -match "universal") } |
        Sort-Object LastWriteTime -Descending |
        Select-Object -First 1

    if ($found) {
        $dst = Join-Path $distDir $t.OutName
        Copy-Item -Force $found.FullName $dst
        Write-Host "     Tersimpan: $dst" -ForegroundColor Green
    }
}

Write-Host ""
Write-Host "=== BUILD APK SELESAI ===" -ForegroundColor Cyan
Write-Host "File APK siap install di folder dist:" -ForegroundColor Green
Get-ChildItem $distDir -Filter "Stardew-Meshnet-android-*.apk" | ForEach-Object {
    Write-Host "  $($_.FullName)" -ForegroundColor White
}
