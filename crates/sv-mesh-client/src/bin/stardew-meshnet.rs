#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::io::ErrorKind;
use std::net::SocketAddr;
use std::path::Path;
use sv_mesh_client::ui_server::{open_url_in_browser, run_ui_server_with_listener};
use tokio::net::TcpListener;

fn load_env_file(path: &Path) {
    let Ok(content) = std::fs::read_to_string(path) else {
        return;
    };
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let val = v.trim().trim_matches('"').trim_matches('\'');
            if !key.is_empty() && std::env::var_os(key).is_none() {
                std::env::set_var(key, val);
            }
        }
    }
}

fn load_nearby_config() {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            load_env_file(&dir.join("stardew-meshnet.env"));
            load_env_file(&dir.join(".env"));
        }
    }
}

#[tokio::main]
async fn main() {
    load_nearby_config();

    let bind_str = std::env::var("UI_BIND").unwrap_or_else(|_| "127.0.0.1:25100".to_string());
    let bind_addr: SocketAddr = bind_str
        .parse()
        .unwrap_or_else(|_| SocketAddr::from(([127, 0, 0, 1], 25100)));
    let ui_url = format!("http://{}", bind_addr);

    match TcpListener::bind(bind_addr).await {
        Ok(listener) => {
            let _ = run_ui_server_with_listener(listener, true).await;
        }
        Err(e) if e.kind() == ErrorKind::AddrInUse => {
            // Aplikasi sudah berjalan di latar belakang: langsung buka UI di browser lalu keluar.
            open_url_in_browser(&ui_url);
        }
        Err(_) => {}
    }
}
