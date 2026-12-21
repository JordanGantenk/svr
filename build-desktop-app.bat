@echo off
title Build Stardew Meshnet Desktop Software
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0build-desktop-app.ps1" %*
pause
