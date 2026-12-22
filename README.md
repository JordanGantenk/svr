<div align="center">
<img src="apps/stardew-meshnet-tauri/app-icon.png" alt="SVR Logo" width="128" height="128" />

<h1>SVR — Stardew Valley Co-op Meshnet</h1>

<p>
<b>Cross-platform multiplayer client for Stardew Valley (Windows &amp; Android)</b><br/>
Play LAN co-op anywhere without port forwarding, Hamachi, or extra VPNs.
</p>

<p>
<a href="https://github.com/JordanGantenk/svr/releases">
<img src="https://img.shields.io/github/v/release/JordanGantenk/svr?style=for-the-badge&color=2ea043" alt="Latest Release" />
</a>
<a href="LICENSE">
<img src="https://img.shields.io/badge/License-GPLv3-blue?style=for-the-badge" alt="License: GPLv3" />
</a>
<img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Android-0078D6?style=for-the-badge" alt="Platform" />
<a href="https://discord.gg/sVYTeRAV6y">
<img src="https://img.shields.io/badge/Discord-Join%20Community-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord" />
</a>
</p>

<p>
<a href="#english"><b>English</b></a> &nbsp;|&nbsp;
<a href="#bahasa-indonesia"><b>Bahasa Indonesia</b></a>
</p>
</div>

# English

## What is SVR?

**SVR (Stardew Valley Relay / Meshnet)** is a lightweight multiplayer helper app for **Stardew Valley** on **Windows (PC/Laptop)** and **Android**. It lets you host and join co-op farms over the internet using Stardew Valley's built-in LAN multiplayer—no router port forwarding, no Hamachi, and no extra VPN required.

## Key Features

* **Public & Private Rooms:** List your farm in the public *Active Worlds* lobby, or create a private Room ID protected by Discord login.

* **World Filters & Mod Safety:** Search and filter worlds by `VANILLA` / `MOD` and `DESKTOP` / `MOBILE`, complete with SMAPI cross-device compatibility warnings.

* **Runs Smoothly in the Background:**

  * **Windows:** Closing the window minimizes the app to the **System Tray** with live Room ID, Ping, and player count.

  * **Android:** Keeps an active background notification so your room stays connected while you play.

* **Host Controls & Safe Links:** Kick or temporarily ban disruptive players, set a *Room Note*, and share **Discord / Mod** links restricted to verified HTTPS domains.

* **Room Chat & Audio Alerts:** Built-in room chat (automatically cleared after 24 hours) and toggleable join/leave notification sounds.

* **Auto-Update & Port Check:** Notifies you when a new version is released and checks for UDP port conflicts before starting a room.

## Downloads

Ready-to-use installers and APKs are available on the <a href="https://github.com/JordanGantenk/svr/releases"><b>GitHub Releases</b></a> page:

| Platform | Architecture | File | Recommended For | 
| ----- | ----- | ----- | ----- | 
| **Windows** | 64-bit (`x86_64`) | `Stardew-Meshnet-x64.exe` | Most Windows 10 / 11 PCs & laptops | 
| **Windows** | 32-bit (`i686`) | `Stardew-Meshnet-x86.exe` | Older 32-bit Windows systems | 
| **Android** | 64-bit (`arm64-v8a`) | `Stardew-Meshnet-arm64.apk` | Most modern Android phones | 
| **Android** | 32-bit (`armeabi-v7a`) | `Stardew-Meshnet-arm32.apk` | Older 32-bit Android phones | 

## How to Use

1. **Host:** Open SVR → select **Host** → choose Public or Private Room → click **Create Room** → open Stardew Valley (*Co-op → Host*).

2. **Guest:** Open SVR → pick a world from the list or enter a **Room ID** → click **Join Room** → open Stardew Valley (*Co-op → Join LAN Game*) and enter the local IP shown in SVR.

> **Installation Tips:**
>
> * **Windows:** If *Windows protected your PC (SmartScreen)* appears, click **More info → Run anyway** (open-source releases do not use a paid code-signing certificate).
>
> * **Android:** Allow installation from *Unknown Sources* and grant notification permission so the background service stays stable.

## Server Status Notice

> **Important:** SVR currently runs on **1 dedicated relay server**.
> Before reporting lag, timeouts, or connection issues, please **check your connection to the server first**:
>
> * Live server status: https://svr.nyvora.my.id/health
>
> * Check your in-app ping indicator and ensure your own internet connection is stable.

## Community & Support

Need help or looking for Stardew Valley co-op friends? Join our Discord server:

<a href="https://discord.gg/sVYTeRAV6y">
<img src="https://img.shields.io/badge/Join%20SVR%20Discord%20Server-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Join Discord" />
</a>

## Creator & License

* **Creator:** **Jordan** (<a href="https://github.com/JordanGantenk">@JordanGantenk</a>)

* **License:** <a href="LICENSE">GNU General Public License v3.0 (GPL-3.0)</a>

# Bahasa Indonesia

## Apa itu SVR?

**SVR (Stardew Valley Relay / Meshnet)** adalah aplikasi pendamping multiplayer yang ringan untuk **Stardew Valley** di **Windows (PC/Laptop)** dan **Android**. Aplikasi ini memudahkan kamu membuat dan bergabung ke world mabar lewat fitur LAN bawaan Stardew Valley—tanpa perlu port forwarding router, Hamachi, atau VPN tambahan.

## Fitur Utama

* **Room Terbuka & Room Privat:** Tampilkan farm kamu di daftar *World Aktif*, atau buat Room ID privat dengan login Discord.

* **Filter World & Peringatan Mod:** Cari dan filter room berdasarkan `VANILLA` / `MOD` serta `DESKTOP` / `HP`, lengkap dengan peringatan kecocokan SMAPI antar perangkat.

* **Berjalan Stabil di Latar Belakang:**

  * **Windows:** Menutup jendela (`X`) akan menyembunyikan aplikasi ke **System Tray** dengan status Room ID, Ping, dan jumlah pemain secara real-time.

  * **Android:** Menggunakan notifikasi latar belakang agar koneksi room tidak terputus saat membuka game.

* **Kontrol Host & Link Aman:** Fitur **Kick / Ban sementara**, catatan room (*Room Note*), serta berbagi link **Discord / Mod** khusus domain HTTPS terverifikasi.

* **Room Chat & Suara Notifikasi:** Chat khusus dalam room (otomatis terhapus setiap 24 jam) dan suara notifikasi saat pemain bergabung/keluar (bisa di-mute).

* **Cek Update & Cek Port Otomatis:** Memberi tahu jika ada versi terbaru dan mengecek bentrok port UDP sebelum room dimulai.

## Unduhan

Aplikasi siap pakai (`.exe` dan `.apk`) sudah tersedia langsung di halaman <a href="https://github.com/JordanGantenk/svr/releases"><b>GitHub Releases</b></a>:

| Platform | Arsitektur | File | Disarankan Untuk | 
| ----- | ----- | ----- | ----- | 
| **Windows** | 64-bit (`x86_64`) | `Stardew-Meshnet-x64.exe` | Mayoritas PC & laptop Windows 10 / 11 | 
| **Windows** | 32-bit (`i686`) | `Stardew-Meshnet-x86.exe` | PC & laptop Windows versi lama (32-bit) | 
| **Android** | 64-bit (`arm64-v8a`) | `Stardew-Meshnet-arm64.apk` | Mayoritas HP Android modern | 
| **Android** | 32-bit (`armeabi-v7a`) | `Stardew-Meshnet-arm32.apk` | HP Android lama / 32-bit | 

## Cara Pakai Singkat

1. **Host:** Buka SVR → pilih **Host** → pilih Room Terbuka atau Privat → klik **Buat Room** → buka Stardew Valley (*Co-op → Host*).

2. **Guest:** Buka SVR → pilih World dari daftar atau masukkan **Room ID** → klik **Gabung Room** → buka Stardew Valley (*Co-op → Join LAN Game*) lalu masukkan alamat IP lokal yang tampil di SVR.

> **Catatan Instalasi:**
>
> * **Windows:** Jika muncul peringatan *Windows protected your PC (SmartScreen)*, klik **More info → Run anyway** (aplikasi open-source belum memakai sertifikat berbayar).
>
> * **Android:** Izinkan pemasangan dari *Sumber Tidak Dikenal (Unknown Sources)* dan izinkan notifikasi agar layanan latar belakang berjalan stabil.

## Catatan Status Server

> **Penting:** Saat ini SVR hanya memiliki **1 server relay aktif**.
> Sebelum komplain atau melaporkan lag/error koneksi, mohon **wajib cek koneksi ke server terlebih dahulu**:
>
> * Cek status server langsung di: https://svr.nyvora.my.id/health
>
> * Periksa indikator ping di dalam aplikasi dan pastikan koneksi internet masing-masing stabil.

## Komunitas & Bantuan

Punya pertanyaan, butuh bantuan, atau mau cari teman mabar Stardew Valley? Gabung ke server Discord resmi kami:

<a href="https://discord.gg/sVYTeRAV6y">
<img src="https://img.shields.io/badge/Gabung%20Server%20Discord%20SVR-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Gabung Discord" />
</a>

## Kreator & Lisensi

* **Kreator:** **Jordan** (<a href="https://github.com/JordanGantenk">@JordanGantenk</a>)

* **Lisensi:** <a href="LICENSE">GNU General Public License v3.0 (GPL-3.0)</a>

<p align="center">
Dibuat untuk mempermudah komunitas mabar Stardew Valley oleh <b>Jordan</b>.
</p>
