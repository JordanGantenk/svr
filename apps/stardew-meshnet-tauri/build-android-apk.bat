@echo off
title Build Stardew Meshnet Android APK
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0build-android-apk.ps1" %*
pause
