use std::io::Write;
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;
use sv_mesh_client::ui_server::run_ui_server;
use tracing::{error, info};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use serde::Deserialize;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Debug, Deserialize)]
struct LocalStatusPayload {
    mode: Option<String>,
    room_id: Option<u32>,
    ping_ms: Option<f64>,
    connected_devices: Option<u16>,
}

fn send_local_quit_signal() {
    let addr = SocketAddr::from(([127, 0, 0, 1], 25100));
    if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(250)) {
        let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
        let _ = stream.write_all(
            b"POST /local/app/quit HTTP/1.1\r\nHost: 127.0.0.1:25100\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        );
        let _ = stream.flush();
        std::thread::sleep(Duration::from_millis(120));
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
async fn fetch_local_status() -> Option<LocalStatusPayload> {
    let mut stream = tokio::time::timeout(
        Duration::from_millis(800),
        tokio::net::TcpStream::connect("127.0.0.1:25100"),
    )
    .await
    .ok()?
    .ok()?;

    let req = b"GET /local/status HTTP/1.1\r\nHost: 127.0.0.1:25100\r\nConnection: close\r\n\r\n";
    stream.write_all(req).await.ok()?;
    stream.flush().await.ok()?;

    let mut buf = Vec::with_capacity(2048);
    tokio::time::timeout(Duration::from_millis(800), stream.read_to_end(&mut buf))
        .await
        .ok()?
        .ok()?;

    let raw = String::from_utf8_lossy(&buf);
    let body = raw.split("\r\n\r\n").nth(1)?;
    serde_json::from_str::<LocalStatusPayload>(body.trim()).ok()
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .try_init();

    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let bind_addr = SocketAddr::from(([127, 0, 0, 1], 25100));
                info!(%bind_addr, "Menyalakan backend Stardew Meshnet di dalam Tauri v2...");
                match run_ui_server(bind_addr).await {
                    Ok(()) => {
                        handle.exit(0);
                    }
                    Err(err) => {
                        error!(%err, "Backend UI server berhenti dengan error");
                    }
                }
            });

            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                let info_room = MenuItem::with_id(
                    app,
                    "info_room",
                    "Room: Belum masuk room",
                    false,
                    None::<&str>,
                )?;
                let info_ping =
                    MenuItem::with_id(app, "info_ping", "Ping: -", false, None::<&str>)?;
                let info_players = MenuItem::with_id(
                    app,
                    "info_players",
                    "Pemain di Room: 0 orang",
                    false,
                    None::<&str>,
                )?;
                let sep = PredefinedMenuItem::separator(app)?;
                let show_item = MenuItem::with_id(
                    app,
                    "show_window",
                    "Buka Stardew Meshnet",
                    true,
                    None::<&str>,
                )?;
                let quit_item = MenuItem::with_id(
                    app,
                    "quit_app",
                    "Keluar & Tutup Room",
                    true,
                    None::<&str>,
                )?;

                let menu = Menu::with_items(
                    app,
                    &[
                        &info_room,
                        &info_ping,
                        &info_players,
                        &sep,
                        &show_item,
                        &quit_item,
                    ],
                )?;

                let mut tray_builder = TrayIconBuilder::with_id("main-tray")
                    .tooltip("Stardew Meshnet - Berjalan di latar belakang")
                    .menu(&menu)
                    .show_menu_on_left_click(false)
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "show_window" => show_main_window(app),
                        "quit_app" => {
                            send_local_quit_signal();
                            app.exit(0);
                        }
                        _ => {}
                    })
                    .on_tray_icon_event(|tray, event| {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = event
                        {
                            show_main_window(tray.app_handle());
                        }
                    });

                if let Some(icon) = app.default_window_icon() {
                    tray_builder = tray_builder.icon(icon.clone());
                }

                let tray = tray_builder.build(app)?;

                let info_room_bg = info_room.clone();
                let info_ping_bg = info_ping.clone();
                let info_players_bg = info_players.clone();

                tauri::async_runtime::spawn(async move {
                    let mut interval = tokio::time::interval(Duration::from_secs(2));
                    loop {
                        interval.tick().await;
                        if let Some(st) = fetch_local_status().await {
                            if let Some(rid) = st.room_id {
                                let role = match st.mode.as_deref() {
                                    Some("host") => "Host",
                                    Some("guest") => "Guest",
                                    _ => "Aktif",
                                };
                                let ping_text = match st.ping_ms {
                                    Some(ms) => format!("{:.0} ms", ms),
                                    None => "Menghitung...".to_string(),
                                };
                                let players = st.connected_devices.unwrap_or(1).max(1);

                                let _ = info_room_bg.set_text(format!("Room: #{} ({})", rid, role));
                                let _ = info_ping_bg.set_text(format!("Ping: {}", ping_text));
                                let _ = info_players_bg
                                    .set_text(format!("Pemain di Room: {} orang", players));
                                let _ = tray.set_tooltip(Some(format!(
                                    "Stardew Meshnet | Room #{} ({}) | Ping: {} | {} orang",
                                    rid, role, ping_text, players
                                )));
                            } else {
                                let _ = info_room_bg.set_text("Room: Belum masuk room");
                                let _ = info_ping_bg.set_text("Ping: -");
                                let _ = info_players_bg.set_text("Pemain di Room: 0 orang");
                                let _ = tray.set_tooltip(Some(
                                    "Stardew Meshnet - Berjalan di latar belakang",
                                ));
                            }
                        }
                    }
                });
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                {
                    // Sembunyikan ke system tray agar tetap berjalan di latar belakang tanpa memutus room
                    api.prevent_close();
                    let _ = window.hide();
                }
                #[cfg(any(target_os = "android", target_os = "ios"))]
                {
                    let _ = (window, api);
                    send_local_quit_signal();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("Gagal menjalankan aplikasi Stardew Meshnet Tauri");
}
