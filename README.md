<div align="center">
<img src="apps/stardew-meshnet-tauri/app-icon.png" alt="SVR Logo" width="128" height="128" />
​<h1>SVR — Stardew Valley Co-op Meshnet</h1>
​<p>
<b>Cross-platform multiplayer meshnet client for Stardew Valley (Windows &amp; Android)</b><br/>
Play LAN co-op anywhere without port forwarding, Hamachi, or third-party VPNs.
</p>
​<p>
<a href="https://github.com/JordanGantenk/svr/releases">
<img src="https://img.shields.io/github/v/release/JordanGantenk/svr?style=for-the-badge&color=2ea043" alt="Latest Release" />
</a>
<a href="LICENSE">
<img src="https://img.shields.io/badge/License-GPLv3-blue?style=for-the-badge" alt="License: GPLv3" />
</a>
<img src="https://img.shields.io/badge/Platform-Windows%20%7C%20Android-0078D6?style=for-the-badge" alt="Platform" />
<img src="https://img.shields.io/badge/Built%20With-Rust%20%2B%20Tauri%20v2-orange?style=for-the-badge" alt="Rust + Tauri v2" />
<a href="https://discord.gg/sVYTeRAV6y">
<img src="https://img.shields.io/badge/Discord-Join%20Community-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord" />
</a>
</p>
</div>
​Overview
​SVR (Stardew Valley Relay / Meshnet) is a lightweight, high-performance multiplayer tunneling client written in Rust (tokio) and wrapped with Tauri v2. It bridges Stardew Valley's native UDP (24642) LAN multiplayer over a relay server so PC and Android players can host and join worlds effortlessly—even behind strict CGNAT or mobile data networks.
​Bahasa Indonesia: SVR adalah aplikasi klien multiplayer untuk Stardew Valley di Windows (64-bit & 32-bit) dan Android (64-bit & 32-bit) agar bisa mabar tanpa ribet port forwarding, Hamachi, atau VPN tambahan.
​Key Features
​Public & Private Rooms — Publish your farm to the live Active Worlds lobby or create a private Room ID protected by Discord OAuth.
​Smart World Filters & Mod Safety — Filter lobbies by VANILLA / MOD and DESKTOP / MOBILE, with automatic SMAPI cross-device compatibility warnings.
​Seamless Background Operation
​Windows: Closing the window minimizes to the System Tray with live Room ID, Ping, and player count.
​Android: Runs a persistent Foreground Service notification so your room stays connected while playing.
​Host Moderation & Safe Links — Kick or temporarily ban disruptive peers, post a Room Note, and share Discord / Mod links restricted to verified HTTPS domains.
​Ephemeral Room Chat & Audio Cues — Built-in room chat (auto-cleared every 24 hours) and toggleable join/leave sound alerts.
​Built-in Diagnostics — Automatic update checker and pre-start UDP port conflict detection.
​Downloads
​Pre-built binaries are available on the GitHub Releases page:
