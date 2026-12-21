# Stardew Meshnet (Client Build — 64-bit & 32-bit)

Aplikasi klien **Stardew Valley Co-op** untuk **Windows Desktop (`.exe` 64-bit & 32-bit)** dan **Android (`.apk` 64-bit & 32-bit)** berbasis Tauri v2 + Rust.

## Build Windows Desktop (64-bit & 32-bit)
- Klik ganda `build-desktop-app.bat` (otomatis membangun 64-bit & 32-bit), atau pilih salah satu lewat PowerShell:
  - `.\build-desktop-app.ps1 -Arch 64`
  - `.\build-desktop-app.ps1 -Arch 32`
- Output:
  - `dist\Stardew-Meshnet-win-64bit.exe`
  - `dist\Stardew-Meshnet-win-32bit.exe`

## Build Android APK (64-bit & 32-bit)
- Masuk ke `apps\stardew-meshnet-tauri` lalu jalankan `build-android-apk.bat` (atau `.\build-android-apk.ps1 -DebugBuild` untuk debug cepat).
- Bisa juga pilih satu arsitektur:
  - `.\build-android-apk.ps1 -Arch 64` (arm64-v8a)
  - `.\build-android-apk.ps1 -Arch 32` (armeabi-v7a)
- Output:
  - `dist\Stardew-Meshnet-android-64bit-*.apk`
  - `dist\Stardew-Meshnet-android-32bit-*.apk`
