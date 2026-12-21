&lt;div align=&quot;center&quot;&gt;
  &lt;img src=&quot;apps/stardew-meshnet-tauri/app-icon.png&quot; alt=&quot;SVR Logo&quot; width=&quot;128&quot; height=&quot;128&quot; /&gt;

  &lt;h1&gt;SVR — Stardew Valley Co-op Meshnet&lt;/h1&gt;

  &lt;p&gt;
    &lt;b&gt;Cross-platform multiplayer meshnet client for Stardew Valley (Windows &amp;amp; Android)&lt;/b&gt;&lt;br/&gt;
    Play LAN co-op anywhere without port forwarding, Hamachi, or extra VPNs.
  &lt;/p&gt;

  &lt;p&gt;
    &lt;a href=&quot;https://github.com/JordanGantenk/svr/releases&quot;&gt;
      &lt;img src=&quot;https://img.shields.io/github/v/release/JordanGantenk/svr?style=for-the-badge&amp;color=2ea043&quot; alt=&quot;Latest Release&quot; /&gt;
    &lt;/a&gt;
    &lt;a href=&quot;LICENSE&quot;&gt;
      &lt;img src=&quot;https://img.shields.io/badge/License-GPLv3-blue?style=for-the-badge&quot; alt=&quot;License: GPLv3&quot; /&gt;
    &lt;/a&gt;
    &lt;img src=&quot;https://img.shields.io/badge/Platform-Windows%20%7C%20Android-0078D6?style=for-the-badge&quot; alt=&quot;Platform&quot; /&gt;
    &lt;img src=&quot;https://img.shields.io/badge/Built%20With-Rust%20%2B%20Tauri%20v2-orange?style=for-the-badge&quot; alt=&quot;Rust + Tauri v2&quot; /&gt;
    &lt;a href=&quot;https://discord.gg/sVYTeRAV6y&quot;&gt;
      &lt;img src=&quot;https://img.shields.io/badge/Discord-Join%20Community-5865F2?style=for-the-badge&amp;logo=discord&amp;logoColor=white&quot; alt=&quot;Discord&quot; /&gt;
    &lt;/a&gt;
  &lt;/p&gt;

  &lt;p&gt;
    &lt;a href=&quot;#english&quot;&gt;&lt;b&gt;English&lt;/b&gt;&lt;/a&gt; &amp;nbsp;|&amp;nbsp;
    &lt;a href=&quot;#bahasa-indonesia&quot;&gt;&lt;b&gt;Bahasa Indonesia&lt;/b&gt;&lt;/a&gt;
  &lt;/p&gt;
&lt;/div&gt;

---

&lt;a id=&quot;english&quot;&gt;&lt;/a&gt;
# English

## Overview

**SVR (Stardew Valley Relay / Meshnet)** is a lightweight, high-performance multiplayer tunneling client written in **Rust (`tokio`)** and wrapped with **Tauri v2**. It bridges Stardew Valley's native UDP (`24642`) LAN multiplayer over a relay server so PC and Android players can host and join worlds effortlessly—even behind strict CGNAT or mobile data networks.

## Key Features

- **Public & Private Rooms** — Publish your farm to the live *Active Worlds* lobby or create a private Room ID protected by Discord OAuth.
- **Smart World Filters & Mod Safety** — Filter lobbies by `VANILLA` / `MOD` and `DESKTOP` / `MOBILE`, with automatic SMAPI cross-device compatibility warnings.
- **Seamless Background Operation**
  - **Windows:** Closing the window minimizes to the **System Tray** with live Room ID, Ping, and player count.
  - **Android:** Runs a persistent Foreground Service notification so your room stays connected while playing.
- **Host Moderation & Safe Links** — Kick or temporarily ban disruptive peers, post a *Room Note*, and share **Discord / Mod** links restricted to verified HTTPS domains.
- **Ephemeral Room Chat & Audio Cues** — Built-in room chat (auto-cleared every 24 hours) and toggleable join/leave sound alerts.
- **Built-in Diagnostics** — Automatic update checker and pre-start UDP port conflict detection.

## Downloads

Pre-built binaries are available on the [GitHub Releases](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2FJordanGantenk%2Fsvr%2Freleases) page:

| Platform | Architecture | Binary | Recommended For |
| :--- | :--- | :--- | :--- |
| **Windows** | 64-bit (`x86_64`) | `Stardew-Meshnet-x64.exe` | Most Windows 10 / 11 PCs & laptops |
| **Windows** | 32-bit (`i686`) | `Stardew-Meshnet-x86.exe` | Older 32-bit Windows systems |
| **Android** | 64-bit (`arm64-v8a`) | `Stardew-Meshnet-arm64.apk` | Most modern Android phones |
| **Android** | 32-bit (`armeabi-v7a`) | `Stardew-Meshnet-arm32.apk` | Older 32-bit Android phones |

## Server Status Notice

> **Important:** SVR currently operates on **1 dedicated relay server**.
> Before reporting lag, timeouts, or connection failures, please **check your connection to the server first**:
> - Live server health check: https://svr.nyvora.my.id/health
> - Check your in-app ping indicator and ensure your own internet connection is stable.

## Project Structure

```text
svr/
├── apps/
│   └── stardew-meshnet-tauri/   # Tauri v2 desktop & Android wrapper, icons, Android service
├── crates/
│   ├── sv-mesh-client/          # Core UDP tunnel engine & local UI HTTP server
│   └── sv-mesh-protocol/        # Shared binary packet protocol & crypto utilities
├── ui/                          # Frontend lobby, room controls, filters & audio cues
├── build-desktop-app.ps1        # Windows 64-bit & 32-bit build script
└── .github/workflows/           # Automated CI build workflows
```

## Building from Source

### Prerequisites
- [Rust](https://www.google.com/search?q=https%3A%2F%2Fwww.rust-lang.org%2Ftools%2Finstall) (stable toolchain) & `cargo`
- [Tauri CLI v2](https://www.google.com/search?q=https%3A%2F%2Fv2.tauri.app%2F) (`cargo install tauri-cli --version "^2" --locked`)
- **Windows:** MSVC Build Tools (Visual Studio C++ workload) + WebView2
- **Android:** Android Studio / Android SDK + NDK (`ANDROID_HOME` & `NDK_HOME` configured)

### Windows Desktop (`.exe` — 64-bit & 32-bit)

Double-click `build-desktop-app.bat` to build both architectures, or run PowerShell:

```powershell
# Build both 64-bit and 32-bit
.\build-desktop-app.ps1

# Or build a specific architecture
.\build-desktop-app.ps1 -Arch 64
.\build-desktop-app.ps1 -Arch 32
```

**Output:** `dist\Stardew-Meshnet-win-64bit.exe` and `dist\Stardew-Meshnet-win-32bit.exe`

### Android (`.apk` — 64-bit & 32-bit)

Navigate to `apps\stardew-meshnet-tauri` and run `build-android-apk.bat`, or use PowerShell:

```powershell
cd apps\stardew-meshnet-tauri

# Build both 64-bit (arm64-v8a) and 32-bit (armeabi-v7a)
.\build-android-apk.ps1

# Specific architecture or quick debug build
.\build-android-apk.ps1 -Arch 64
.\build-android-apk.ps1 -Arch 32
.\build-android-apk.ps1 -DebugBuild
```

**Output:** `dist\Stardew-Meshnet-android-64bit-release.apk` and `dist\Stardew-Meshnet-android-32bit-release.apk`

> **Note:** Release APKs must be `zipalign`-ed and signed with `apksigner` using your keystore before installing on Android devices.

## Community & Support

Have questions, looking for co-op partners, or need help? Join our official Discord server:

&lt;a href=&quot;https://discord.gg/sVYTeRAV6y&quot;&gt;
  &lt;img src=&quot;https://img.shields.io/badge/Join%20SVR%20Discord%20Server-5865F2?style=for-the-badge&amp;logo=discord&amp;logoColor=white&quot; alt=&quot;Join Discord&quot; /&gt;
&lt;/a&gt;

## Author & License

- **Creator & Maintainer:** **Jordan** ([@JordanGantenk](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2FJordanGantenk))
- **License:** Distributed under the [GNU General Public License v3.0 (GPL-3.0)](https://www.google.com/search?q=LICENSE).

---

&lt;a id=&quot;bahasa-indonesia&quot;&gt;&lt;/a&gt;
# Bahasa Indonesia

## Ringkasan

**SVR (Stardew Valley Relay / Meshnet)** adalah aplikasi klien multiplayer yang ringan dan cepat untuk **Stardew Valley**, dibangun dengan **Rust (`tokio`)** dan **Tauri v2**. Aplikasi ini menjembatani koneksi LAN UDP (`24642`) Stardew Valley lewat server relay sehingga pemain PC (Windows) dan HP (Android) bisa mabar dengan mudah tanpa port forwarding, Hamachi, atau VPN tambahan.

## Fitur Utama

- **Room Terbuka & Room Privat** — Tampilkan farm kamu di daftar *World Aktif*, atau buat Room ID privat dengan login Discord.
- **Filter World & Peringatan Mod** — Cari dan filter room berdasarkan `VANILLA` / `MOD` serta `DESKTOP` / `HP`, lengkap dengan peringatan kecocokan SMAPI antar perangkat.
- **Berjalan di Latar Belakang**
  - **Windows:** Menutup jendela (`X`) akan menyembunyikan aplikasi ke **System Tray** lengkap dengan status Room ID, Ping, dan jumlah pemain secara real-time.
  - **Android:** Menggunakan notifikasi Foreground Service agar koneksi room tetap aktif saat membuka game.
- **Kontrol Host & Link Aman** — Fitur **Kick / Ban sementara**, catatan room (*Room Note*), serta berbagi link **Discord / Mod** khusus domain HTTPS terverifikasi.
- **Room Chat & Suara Notifikasi** — Chat khusus dalam room (otomatis terhapus setiap 24 jam) dan suara notifikasi saat pemain bergabung/keluar (bisa di-mute).
- **Diagnostik Bawaan** — Cek pembaruan versi otomatis dan deteksi bentrok port UDP sebelum room dimulai.

## Unduhan

File siap pakai tersedia di halaman [GitHub Releases](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2FJordanGantenk%2Fsvr%2Freleases):

| Platform | Arsitektur | File | Disarankan Untuk |
| :--- | :--- | :--- | :--- |
| **Windows** | 64-bit (`x86_64`) | `Stardew-Meshnet-x64.exe` | Mayoritas PC & laptop Windows 10 / 11 |
| **Windows** | 32-bit (`i686`) | `Stardew-Meshnet-x86.exe` | PC & laptop Windows versi lama (32-bit) |
| **Android** | 64-bit (`arm64-v8a`) | `Stardew-Meshnet-arm64.apk` | Mayoritas HP Android modern |
| **Android** | 32-bit (`armeabi-v7a`) | `Stardew-Meshnet-arm32.apk` | HP Android lama / 32-bit |

## Catatan Status Server

> **Penting:** Saat ini SVR hanya memiliki **1 server relay aktif**.
> Sebelum komplain atau melaporkan lag/error koneksi, mohon **wajib cek koneksi ke server terlebih dahulu**:
> - Cek status server langsung di: https://svr.nyvora.my.id/health
> - Periksa indikator ping di dalam aplikasi dan pastikan koneksi internet masing-masing stabil.

## Struktur Proyek

```text
svr/
├── apps/
│   └── stardew-meshnet-tauri/   # Wrapper Tauri v2 Windows & Android, ikon, layanan Android
├── crates/
│   ├── sv-mesh-client/          # Mesin tunnel UDP & server UI lokal
│   └── sv-mesh-protocol/        # Protokol paket biner & utilitas enkripsi bersama
├── ui/                          # Antarmuka lobi, kontrol room, filter & notifikasi suara
├── build-desktop-app.ps1        # Skrip build Windows 64-bit & 32-bit
└── .github/workflows/           # Workflow CI build otomatis
```

## Build dari Source Code

### Persyaratan
- [Rust](https://www.google.com/search?q=https%3A%2F%2Fwww.rust-lang.org%2Ftools%2Finstall) (toolchain stabil) & `cargo`
- [Tauri CLI v2](https://www.google.com/search?q=https%3A%2F%2Fv2.tauri.app%2F) (`cargo install tauri-cli --version "^2" --locked`)
- **Windows:** MSVC Build Tools (Visual Studio C++) + WebView2
- **Android:** Android Studio / Android SDK + NDK (`ANDROID_HOME` & `NDK_HOME` terkonfigurasi)

### Build Windows Desktop (`.exe` — 64-bit & 32-bit)

Klik ganda `build-desktop-app.bat` untuk build kedua arsitektur, atau jalankan lewat PowerShell:

```powershell
# Build 64-bit dan 32-bit sekaligus
.\build-desktop-app.ps1

# Atau pilih satu arsitektur
.\build-desktop-app.ps1 -Arch 64
.\build-desktop-app.ps1 -Arch 32
```

**Output:** `dist\Stardew-Meshnet-win-64bit.exe` dan `dist\Stardew-Meshnet-win-32bit.exe`

### Build Android (`.apk` — 64-bit & 32-bit)

Masuk ke folder `apps\stardew-meshnet-tauri` lalu jalankan `build-android-apk.bat`, atau lewat PowerShell:

```powershell
cd apps\stardew-meshnet-tauri

# Build 64-bit (arm64-v8a) dan 32-bit (armeabi-v7a) sekaligus
.\build-android-apk.ps1

# Pilih satu arsitektur atau mode debug cepat
.\build-android-apk.ps1 -Arch 64
.\build-android-apk.ps1 -Arch 32
.\build-android-apk.ps1 -DebugBuild
```

**Output:** `dist\Stardew-Meshnet-android-64bit-release.apk` dan `dist\Stardew-Meshnet-android-32bit-release.apk`

> **Catatan:** APK mode release wajib melalui `zipalign` dan ditandatangani (`apksigner`) menggunakan keystore sebelum di-install di HP Android.

## Komunitas & Bantuan

Punya pertanyaan, cari teman mabar, atau butuh bantuan? Gabung ke server Discord resmi kami:

&lt;a href=&quot;https://discord.gg/sVYTeRAV6y&quot;&gt;
  &lt;img src=&quot;https://img.shields.io/badge/Gabung%20Server%20Discord%20SVR-5865F2?style=for-the-badge&amp;logo=discord&amp;logoColor=white&quot; alt=&quot;Gabung Discord&quot; /&gt;
&lt;/a&gt;

## Kreator & Lisensi

- **Kreator & Pengembang:** **Jordan** ([@JordanGantenk](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2FJordanGantenk))
- **Lisensi:** Dirilis di bawah lisensi [GNU General Public License v3.0 (GPL-3.0)](https://www.google.com/search?q=LICENSE).

&lt;p align=&quot;center&quot;&gt;
  Dibuat untuk komunitas mabar Stardew Valley oleh &lt;b&gt;Jordan&lt;/b&gt;.
&lt;/p&gt;
