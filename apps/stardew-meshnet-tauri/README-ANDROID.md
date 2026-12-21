# Stardew Meshnet Mobile (Android APK via Tauri v2)

Folder ini membungkus mesin Rust `sv-mesh-client` (`engine.rs` + `ui_server.rs` + `ui/index.html`) menjadi aplikasi native **Android (`.apk`)** dan **Desktop** tanpa CMD menggunakan **Tauri v2**.

## Prasyarat Build Android di Windows

1. **Rust** (`rustup`) sudah terpasang.
2. **Android Studio** (Android SDK Platform + **NDK** + Build-Tools).
3. Set Environment Variables Windows:
   - `JAVA_HOME` (biasanya `C:\Program Files\Android\Android Studio\jbr`)
   - `ANDROID_HOME` (biasanya `C:\Users\<NAMA>\AppData\Local\Android\Sdk`)
   - `NDK_HOME` (biasanya `%ANDROID_HOME%\ndk\<versi>`)

## Cara Build APK (1 Klik)

1. Double-click **`build-android-apk.bat`** di folder ini.
2. Masukkan URL server relay publik kamu (misal `https://relay.domainkamu.com`) agar langsung tertanam di dalam `.apk`.
3. Hasil `.apk` berada di:
   `src-tauri/gen/android/app/build/outputs/apk/universal/release/` (atau `debug/`).

## Agar Koneksi Tidak Putus di Background Android

1. Template **`android-templates/MeshnetForegroundService.kt`** sudah disediakan untuk menyalakan notifikasi latar belakang agar Android tidak mematikan socket UDP saat pindah ke *Stardew Valley*.
2. Di HP Android (khususnya Xiaomi/MIUI, Oppo, Vivo, Realme), buka **Pengaturan Aplikasi > Stardew Meshnet > Baterai** lalu pilih **Tidak dibatasi (Unrestricted)**.

## Cara Main di HP

1. Buka aplikasi **Stardew Meshnet** di Android, pilih room atau buka room baru.
2. Setelah status **Terhubung**, biarkan aplikasi berjalan di latar belakang.
3. Buka **Stardew Valley** di HP yang sama, masuk menu Co-op lalu masukkan **`127.0.0.1`**.
