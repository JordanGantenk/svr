use sv_mesh_client::engine::{run_guest_session, run_host_session, SessionSnapshot};
use sv_mesh_client::ui_server;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::UdpSocket;
use tokio::sync::{watch, RwLock};
use tokio::time;
use tracing::{error, info, warn};

#[derive(Deserialize)]
struct PublicWorldItem {
    room_id: u32,
    world_name: String,
    host_nickname: String,
    region_code: String,
    is_locked: bool,
    connected_devices: u16,
    max_devices: u16,
    relay_endpoint: String,
}

#[derive(Serialize)]
struct PublishPayload {
    room_id: u32,
    host_token: u64,
    world_name: String,
    host_nickname: String,
    region_code: String,
}

#[derive(Serialize)]
struct FeedbackPayload {
    kind: String,
    message: String,
    nickname: String,
    client_version: String,
}

#[derive(Deserialize)]
struct ApiMessage {
    ok: bool,
    message: String,
}

fn print_usage() {
    eprintln!(
        "Penggunaan sv-mesh-client (Fase 4: Embedded Web UI + CLI):
  sv-mesh-client ui [--bind 127.0.0.1:25100]
  sv-mesh-client host --relay <IP:PORT> [--game-addr 127.0.0.1:24642] [--password <PASS>]
  sv-mesh-client guest --relay <IP:PORT> --room <ROOM_ID> [--listen 127.0.0.1:24642] [--password <PASS>]
  sv-mesh-client worlds --api <http://IP:PORT>
  sv-mesh-client publish --api <http://IP:PORT> --room <ID> --token <HOST_TOKEN> --name <WORLD> --nick <NICK> [--region ID]
  sv-mesh-client feedback --api <http://IP:PORT> --kind <bug|suggestion> --message <PESAN> [--nick <NICK>]
  sv-mesh-client echo-server [--bind 127.0.0.1:24642]
  sv-mesh-client echo-client [--target 127.0.0.1:24643] [--count 5]"
    );
}

fn find_flag(args: &[String], flag: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].clone())
}

async fn run_list_worlds(api_base: &str) -> Result<(), Box<dyn std::error::Error>> {
    let url = format!("{}/api/v1/worlds", api_base.trim_end_matches('/'));
    let worlds: Vec<PublicWorldItem> = Client::new().get(&url).send().await?.json().await?;
    if worlds.is_empty() {
        println!("Belum ada world publik aktif saat ini.");
        return Ok(());
    }
    println!("Daftar World Publik Aktif (jumlah perangkat dihitung oleh relay):");
    for w in worlds {
        let lock_label = if w.is_locked { "Terkunci" } else { "Terbuka" };
        println!(
            "- Room #{} | \"{}\" oleh {} | Region: {} | Status: {} | Perangkat: {}/{} | Relay: {}",
            w.room_id,
            w.world_name,
            w.host_nickname,
            w.region_code,
            lock_label,
            w.connected_devices,
            w.max_devices,
            w.relay_endpoint
        );
    }
    Ok(())
}

async fn run_publish_world(
    api_base: &str,
    room_id: u32,
    host_token: u64,
    world_name: String,
    host_nickname: String,
    region_code: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let url = format!("{}/api/v1/worlds/publish", api_base.trim_end_matches('/'));
    let res: ApiMessage = Client::new()
        .post(&url)
        .json(&PublishPayload {
            room_id,
            host_token,
            world_name,
            host_nickname,
            region_code,
        })
        .send()
        .await?
        .json()
        .await?;
    if res.ok {
        info!(message = %res.message, "Sukses");
    } else {
        error!(message = %res.message, "Gagal publish world");
    }
    Ok(())
}

async fn run_send_feedback(
    api_base: &str,
    kind: String,
    message: String,
    nickname: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let url = format!("{}/api/v1/feedback", api_base.trim_end_matches('/'));
    let res: ApiMessage = Client::new()
        .post(&url)
        .json(&FeedbackPayload {
            kind,
            message,
            nickname,
            client_version: env!("CARGO_PKG_VERSION").to_string(),
        })
        .send()
        .await?
        .json()
        .await?;
    if res.ok {
        info!(message = %res.message, "Feedback terkirim");
    } else {
        error!(message = %res.message, "Gagal mengirim feedback");
    }
    Ok(())
}

async fn run_echo_server(bind_addr: SocketAddr) -> Result<(), Box<dyn std::error::Error>> {
    let sock = UdpSocket::bind(bind_addr).await?;
    info!(%bind_addr, "Mock Stardew Echo Server aktif");
    let mut buf = [0u8; 2048];
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => break,
            res = sock.recv_from(&mut buf) => {
                let (n, src) = match res {
                    Ok(v) => v,
                    Err(e) if e.kind() == ErrorKind::ConnectionReset => continue,
                    Err(e) => return Err(Box::new(e)),
                };
                let text = String::from_utf8_lossy(&buf[..n]);
                info!(%src, payload = %text, "Echo server menerima paket");
                let reply = format!("ECHO:{}", text);
                sock.send_to(reply.as_bytes(), src).await?;
            }
        }
    }
    Ok(())
}

async fn run_echo_client(
    target_addr: SocketAddr,
    count: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let sock = UdpSocket::bind("127.0.0.1:0").await?;
    let mut buf = [0u8; 2048];
    for i in 1..=count {
        let msg = format!("stardew-e2e-test-{}", i);
        let start = Instant::now();
        sock.send_to(msg.as_bytes(), target_addr).await?;
        match time::timeout(Duration::from_secs(3), sock.recv_from(&mut buf)).await {
            Ok(Ok((n, from))) => {
                let rtt = start.elapsed().as_secs_f64() * 1000.0;
                let resp = String::from_utf8_lossy(&buf[..n]);
                info!(seq = i, %from, rtt_ms = %format!("{:.2}", rtt), response = %resp, "Balasan terdekripsi diterima");
            }
            Ok(Err(e)) => error!(seq = i, %e, "Error socket"),
            Err(_) => warn!(seq = i, "Timeout menunggu balasan"),
        }
        time::sleep(Duration::from_millis(400)).await;
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        print_usage();
        return Ok(());
    }

    match args[1].as_str() {
        "ui" => {
            let bind_str = find_flag(&args[2..], "--bind")
                .unwrap_or_else(|| "127.0.0.1:25100".to_string());
            ui_server::run_ui_server(bind_str.parse()?).await?;
        }
        "host" => {
            let relay_str =
                find_flag(&args[2..], "--relay").ok_or("Argumen --relay <IP:PORT> wajib diisi")?;
            let game_str = find_flag(&args[2..], "--game-addr")
                .unwrap_or_else(|| "127.0.0.1:24642".to_string());
            let password = find_flag(&args[2..], "--password").unwrap_or_default();
            let snapshot = Arc::new(RwLock::new(SessionSnapshot::default()));
            let (tx, rx) = watch::channel(false);
            tokio::spawn(async move {
                let _ = tokio::signal::ctrl_c().await;
                let _ = tx.send(true);
            });
            run_host_session(relay_str.parse()?, game_str.parse()?, password, snapshot, rx)
                .await
                .map_err(|e| std::io::Error::new(ErrorKind::Other, e))?;
        }
        "guest" => {
            let relay_str =
                find_flag(&args[2..], "--relay").ok_or("Argumen --relay <IP:PORT> wajib diisi")?;
            let room_id: u32 = find_flag(&args[2..], "--room")
                .ok_or("Argumen --room <ROOM_ID> wajib diisi")?
                .parse()?;
            let listen_str = find_flag(&args[2..], "--listen")
                .unwrap_or_else(|| "127.0.0.1:24642".to_string());
            let password = find_flag(&args[2..], "--password").unwrap_or_default();
            let snapshot = Arc::new(RwLock::new(SessionSnapshot::default()));
            let (tx, rx) = watch::channel(false);
            tokio::spawn(async move {
                let _ = tokio::signal::ctrl_c().await;
                let _ = tx.send(true);
            });
            run_guest_session(
                relay_str.parse()?,
                room_id,
                listen_str.parse()?,
                password,
                snapshot,
                rx,
            )
            .await
            .map_err(|e| std::io::Error::new(ErrorKind::Other, e))?;
        }
        "worlds" => {
            let api = find_flag(&args[2..], "--api")
                .unwrap_or_else(|| "https://svr.nyvora.my.id".to_string());
            run_list_worlds(&api).await?;
        }
        "publish" => {
            let api = find_flag(&args[2..], "--api")
                .unwrap_or_else(|| "https://svr.nyvora.my.id".to_string());
            let room_id: u32 = find_flag(&args[2..], "--room")
                .ok_or("Argumen --room <ID> wajib diisi")?
                .parse()?;
            let host_token: u64 = find_flag(&args[2..], "--token")
                .ok_or("Argumen --token <HOST_TOKEN> wajib diisi")?
                .parse()?;
            let name = find_flag(&args[2..], "--name")
                .ok_or("Argumen --name <WORLD_NAME> wajib diisi")?;
            let nick = find_flag(&args[2..], "--nick")
                .ok_or("Argumen --nick <NICKNAME> wajib diisi")?;
            let region = find_flag(&args[2..], "--region").unwrap_or_else(|| "ID".to_string());
            run_publish_world(&api, room_id, host_token, name, nick, region).await?;
        }
        "feedback" => {
            let api = find_flag(&args[2..], "--api")
                .unwrap_or_else(|| "https://svr.nyvora.my.id".to_string());
            let kind = find_flag(&args[2..], "--kind").unwrap_or_else(|| "bug".to_string());
            let message = find_flag(&args[2..], "--message")
                .ok_or("Argumen --message <PESAN> wajib diisi")?;
            let nick = find_flag(&args[2..], "--nick").unwrap_or_else(|| "Anonim".to_string());
            run_send_feedback(&api, kind, message, nick).await?;
        }
        "echo-server" => {
            let bind_str = find_flag(&args[2..], "--bind")
                .unwrap_or_else(|| "127.0.0.1:24642".to_string());
            run_echo_server(bind_str.parse()?).await?;
        }
        "echo-client" => {
            let target_str = find_flag(&args[2..], "--target")
                .unwrap_or_else(|| "127.0.0.1:24643".to_string());
            let count: usize = find_flag(&args[2..], "--count")
                .unwrap_or_else(|| "5".to_string())
                .parse()?;
            run_echo_client(target_str.parse()?, count).await?;
        }
        _ => print_usage(),
    }

    Ok(())
}
