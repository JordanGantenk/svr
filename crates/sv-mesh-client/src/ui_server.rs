use crate::engine::{run_guest_session, run_host_session, SessionSnapshot};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Html,
    routing::{get, post},
    Json, Router,
};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;
use tokio::net::TcpListener;
use tokio::sync::{watch, Mutex, RwLock};
use tokio::time::{sleep, Duration};
use tracing::{info, warn};

const INDEX_HTML: &str = include_str!("../ui/index.html");

struct ActiveSession {
    shutdown_tx: watch::Sender<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthUser {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub provider: String,
}

#[derive(Clone)]
struct UiState {
    snapshot: Arc<RwLock<SessionSnapshot>>,
    active: Arc<Mutex<Option<ActiveSession>>>,
    auth_user: Arc<RwLock<Option<AuthUser>>>,
    app_quit_tx: watch::Sender<bool>,
    http: Client,
    default_apis: Vec<String>,
}

#[derive(Deserialize)]
struct StartHostReq {
    relay_addr: String,
    game_addr: String,
    password: String,
    is_private: bool,
    publish_public: bool,
    control_api: Option<String>,
    world_name: Option<String>,
    host_nickname: Option<String>,
    region_code: Option<String>,
    #[serde(default)]
    game_type: Option<String>,
    #[serde(default)]
    host_device: Option<String>,
    #[serde(default)]
    game_version: Option<String>,
    #[serde(default)]
    season_day: Option<String>,
}

#[derive(Deserialize)]
struct StartGuestReq {
    relay_addr: String,
    room_id: u32,
    listen_addr: String,
    password: String,
}

#[derive(Deserialize)]
struct WorldsQuery {
    api: String,
}

#[derive(Deserialize)]
struct DiscoverQuery {
    custom_api: Option<String>,
}

#[derive(Deserialize)]
struct RelayHealthPayload {
    server_name: Option<String>,
    relay_udp_endpoint: Option<String>,
    active_rooms: Option<usize>,
    total_connected_devices: Option<usize>,
    supabase_url: Option<String>,
    supabase_anon_key: Option<String>,
    latest_client_version: Option<String>,
    client_download_url: Option<String>,
}

#[derive(Clone, Serialize)]
struct DiscoveredServer {
    api_url: String,
    server_name: String,
    relay_udp_endpoint: String,
    online: bool,
    latency_ms: Option<f64>,
    active_rooms: usize,
    total_connected_devices: usize,
    supabase_url: Option<String>,
    supabase_anon_key: Option<String>,
    latest_client_version: Option<String>,
    client_download_url: Option<String>,
}

#[derive(Serialize)]
struct DiscoverResponse {
    selected: Option<DiscoveredServer>,
    servers: Vec<DiscoveredServer>,
}

#[derive(Deserialize)]
struct VerifyAuthReq {
    supabase_url: String,
    supabase_anon_key: String,
    access_token: String,
}

#[derive(Serialize)]
struct AuthStatusResponse {
    logged_in: bool,
    user: Option<AuthUser>,
}

#[derive(Deserialize)]
struct FeedbackReq {
    api: String,
    kind: String,
    message: String,
    nickname: String,
}

#[derive(Serialize, Deserialize)]
struct UiActionResponse {
    ok: bool,
    message: String,
}

fn parse_api_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn load_default_apis() -> Vec<String> {
    if let Ok(raw) = std::env::var("RELAY_SERVERS") {
        let list = parse_api_list(&raw);
        if !list.is_empty() {
            return list;
        }
    }
    if let Some(baked) = option_env!("DEFAULT_RELAY_SERVERS") {
        let list = parse_api_list(baked);
        if !list.is_empty() {
            return list;
        }
    }
    vec!["https://svr.nyvora.my.id".to_string()]
}

pub fn open_url_in_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

pub async fn run_ui_server(bind_addr: SocketAddr) -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(bind_addr).await?;
    run_ui_server_with_listener(listener, false).await
}

pub async fn run_ui_server_with_listener(
    listener: TcpListener,
    auto_open_browser: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let (app_quit_tx, mut app_quit_rx) = watch::channel(false);
    let state = UiState {
        snapshot: Arc::new(RwLock::new(SessionSnapshot::default())),
        active: Arc::new(Mutex::new(None)),
        auth_user: Arc::new(RwLock::new(None)),
        app_quit_tx,
        http: Client::builder().timeout(Duration::from_secs(6)).build()?,
        default_apis: load_default_apis(),
    };

    let app = Router::new()
        .route("/", get(index_handler))
        .route("/local/discover", get(discover_handler))
        .route("/local/status", get(status_handler))
        .route("/local/auth/status", get(auth_status_handler))
        .route("/local/auth/verify", post(verify_auth_handler))
        .route("/local/auth/logout", post(logout_handler))
        .route("/local/host/start", post(start_host_handler))
        .route("/local/guest/start", post(start_guest_handler))
        .route("/local/stop", post(stop_session_handler))
        .route("/local/app/quit", post(quit_app_handler))
        .route("/local/worlds", get(proxy_worlds_handler))
        .route("/local/room/peers", get(proxy_room_peers_handler))
        .route("/local/room/nickname", post(proxy_room_nickname_handler))
        .route("/local/room/links", post(proxy_room_links_handler))
        .route("/local/room/kick", post(proxy_room_kick_handler))
        .route("/local/port-check", get(port_check_handler))
        .route("/local/chat", get(proxy_get_chat_handler).post(proxy_post_chat_handler))
        .route("/local/feedback", post(proxy_feedback_handler))
        .with_state(state.clone());

    let local_addr = listener.local_addr()?;
    let ui_url = format!("http://{}", local_addr);
    info!(
        url = %ui_url,
        "Antarmuka Web UI Meshnet aktif! Buka URL tersebut di browser PC atau HP."
    );

    if auto_open_browser {
        let url_to_open = ui_url.clone();
        tokio::spawn(async move {
            sleep(Duration::from_millis(180)).await;
            open_url_in_browser(&url_to_open);
        });
    }

    tokio::select! {
        res = axum::serve(listener, app) => {
            if let Err(e) = res {
                warn!(%e, "UI server berhenti dengan error");
            }
        }
        _ = tokio::signal::ctrl_c() => {
            info!("Menutup UI server dan sesi meshnet aktif...");
            stop_active_internal(&state).await;
        }
        _ = async {
            while app_quit_rx.changed().await.is_ok() {
                if *app_quit_rx.borrow() {
                    break;
                }
            }
        } => {
            info!("Permintaan tutup aplikasi diterima dari UI...");
            sleep(Duration::from_millis(150)).await;
            stop_active_internal(&state).await;
        }
    }

    Ok(())
}

async fn quit_app_handler(
    State(state): State<UiState>,
) -> (StatusCode, Json<UiActionResponse>) {
    stop_active_internal(&state).await;
    let _ = state.app_quit_tx.send(true);
    (
        StatusCode::OK,
        Json(UiActionResponse {
            ok: true,
            message: "Aplikasi Stardew Meshnet dihentikan. Kamu bisa menutup tab browser ini.".to_string(),
        }),
    )
}

async fn index_handler() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn auth_status_handler(State(state): State<UiState>) -> Json<AuthStatusResponse> {
    let user = state.auth_user.read().await.clone();
    Json(AuthStatusResponse {
        logged_in: user.is_some(),
        user,
    })
}

async fn verify_auth_handler(
    State(state): State<UiState>,
    Json(req): Json<VerifyAuthReq>,
) -> (StatusCode, Json<serde_json::Value>) {
    let base_url = req.supabase_url.trim().trim_end_matches('/');
    let anon_key = req.supabase_anon_key.trim();
    let token = req.access_token.trim();

    if base_url.is_empty() || anon_key.is_empty() || token.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "ok": false,
                "message": "Konfigurasi Supabase atau token login tidak lengkap."
            })),
        );
    }

    let user_url = format!("{}/auth/v1/user", base_url);
    match state
        .http
        .get(&user_url)
        .header("apikey", anon_key)
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => match resp.json::<serde_json::Value>().await {
            Ok(data) => {
                let id = data
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let email = data
                    .get("email")
                    .and_then(|v| v.as_str())
                    .unwrap_or("pengguna")
                    .to_string();
                let meta = data.get("user_metadata");
                let display_name = meta
                    .and_then(|m| {
                        m.get("global_name")
                            .or_else(|| {
                                m.get("custom_claims")
                                    .and_then(|c| c.get("global_name"))
                            })
                            .or_else(|| m.get("full_name"))
                            .or_else(|| m.get("name"))
                            .or_else(|| m.get("preferred_username"))
                    })
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| email.split('@').next().unwrap_or("Pemain").to_string());
                let avatar_url = meta
                    .and_then(|m| m.get("avatar_url").or_else(|| m.get("picture")))
                    .and_then(|v| v.as_str())
                    .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
                    .map(|s| s.to_string());
                let provider = data
                    .get("app_metadata")
                    .and_then(|m| m.get("provider"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("discord")
                    .to_string();

                let user = AuthUser {
                    id,
                    email,
                    display_name: display_name.clone(),
                    avatar_url,
                    provider,
                };
                {
                    let mut guard = state.auth_user.write().await;
                    *guard = Some(user.clone());
                }
                info!(name = %display_name, "Login Discord via Supabase terverifikasi");
                (
                    StatusCode::OK,
                    Json(serde_json::json!({
                        "ok": true,
                        "message": format!("Berhasil masuk sebagai {}.", display_name),
                        "user": user
                    })),
                )
            }
            Err(_) => (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({
                    "ok": false,
                    "message": "Respons akun dari Supabase tidak terbaca."
                })),
            ),
        },
        Ok(resp) => (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "ok": false,
                "message": format!("Sesi Discord tidak valid atau kedaluwarsa (HTTP {}). Silakan masuk ulang.", resp.status())
            })),
        ),
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({
                "ok": false,
                "message": "Gagal menghubungi server Supabase. Periksa koneksi internet kamu."
            })),
        ),
    }
}

async fn logout_handler(State(state): State<UiState>) -> (StatusCode, Json<UiActionResponse>) {
    {
        let mut guard = state.auth_user.write().await;
        *guard = None;
    }
    (
        StatusCode::OK,
        Json(UiActionResponse {
            ok: true,
            message: "Berhasil keluar dari akun Discord.".to_string(),
        }),
    )
}

async fn discover_handler(
    State(state): State<UiState>,
    Query(q): Query<DiscoverQuery>,
) -> Json<DiscoverResponse> {
    let mut candidates = Vec::new();
    if let Some(custom) = q.custom_api {
        let cleaned = custom.trim().trim_end_matches('/').to_string();
        if !cleaned.is_empty() {
            candidates.push(cleaned);
        }
    }
    for api in &state.default_apis {
        if !candidates.contains(api) {
            candidates.push(api.clone());
        }
    }

    let mut handles = Vec::with_capacity(candidates.len());
    for api_url in candidates {
        let http = state.http.clone();
        handles.push(tokio::spawn(async move {
            let health_url = format!("{}/health", api_url);
            let start = Instant::now();
            match http.get(&health_url).send().await {
                Ok(resp) if resp.status().is_success() => {
                    let latency = start.elapsed().as_secs_f64() * 1000.0;
                    if let Ok(payload) = resp.json::<RelayHealthPayload>().await {
                        return DiscoveredServer {
                            api_url,
                            server_name: payload
                                .server_name
                                .unwrap_or_else(|| "Relay Aktif".to_string()),
                            relay_udp_endpoint: payload
                                .relay_udp_endpoint
                                .unwrap_or_else(|| "127.0.0.1:25000".to_string()),
                            online: true,
                            latency_ms: Some(latency),
                            active_rooms: payload.active_rooms.unwrap_or(0),
                            total_connected_devices: payload.total_connected_devices.unwrap_or(0),
                            supabase_url: payload.supabase_url,
                            supabase_anon_key: payload.supabase_anon_key,
                            latest_client_version: payload.latest_client_version,
                            client_download_url: payload.client_download_url,
                        };
                    }
                }
                _ => {}
            }
            DiscoveredServer {
                api_url,
                server_name: "Server Tidak Merespons".to_string(),
                relay_udp_endpoint: String::new(),
                online: false,
                latency_ms: None,
                active_rooms: 0,
                total_connected_devices: 0,
                supabase_url: None,
                supabase_anon_key: None,
                latest_client_version: None,
                client_download_url: None,
            }
        }));
    }

    let mut servers = Vec::with_capacity(handles.len());
    for h in handles {
        if let Ok(s) = h.await {
            servers.push(s);
        }
    }

    servers.sort_by(|a, b| match (a.online, b.online) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        (true, true) => a
            .latency_ms
            .unwrap_or(f64::MAX)
            .partial_cmp(&b.latency_ms.unwrap_or(f64::MAX))
            .unwrap_or(std::cmp::Ordering::Equal),
        (false, false) => std::cmp::Ordering::Equal,
    });

    let selected = servers.iter().find(|s| s.online).cloned();
    Json(DiscoverResponse { selected, servers })
}

async fn status_handler(
    State(state): State<UiState>,
) -> ([(axum::http::HeaderName, &'static str); 1], Json<SessionSnapshot>) {
    let snap = state.snapshot.read().await.clone();
    ([(axum::http::header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")], Json(snap))
}

async fn stop_active_internal(state: &UiState) {
    let mut guard = state.active.lock().await;
    if let Some(active) = guard.take() {
        let _ = active.shutdown_tx.send(true);
    }
    drop(guard);
    sleep(Duration::from_millis(80)).await;
}

async fn start_host_handler(
    State(state): State<UiState>,
    Json(req): Json<StartHostReq>,
) -> (StatusCode, Json<UiActionResponse>) {
    // Wajib login Discord terverifikasi jika membuat Room Private
    let auth_user = state.auth_user.read().await.clone();
    if req.is_private {
        if auth_user.is_none() {
            return (
                StatusCode::UNAUTHORIZED,
                Json(UiActionResponse {
                    ok: false,
                    message: "Room Private membutuhkan Login Discord terlebih dahulu.".to_string(),
                }),
            );
        }
        if req.password.trim().len() < 4 {
            return (
                StatusCode::BAD_REQUEST,
                Json(UiActionResponse {
                    ok: false,
                    message: "Password Room Private minimal 4 karakter.".to_string(),
                }),
            );
        }
    }

    let relay_addr: SocketAddr = match req.relay_addr.trim().parse() {
        Ok(a) => a,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(UiActionResponse {
                    ok: false,
                    message: "Server relay belum terdeteksi. Pastikan server aktif atau atur di Pengaturan Lanjutan.".to_string(),
                }),
            )
        }
    };
    let game_addr: SocketAddr = match req.game_addr.trim().parse() {
        Ok(a) => a,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(UiActionResponse {
                    ok: false,
                    message: "Format alamat Stardew Host tidak valid (contoh: 127.0.0.1:24642).".to_string(),
                }),
            )
        }
    };

    stop_active_internal(&state).await;

    let (tx, rx) = watch::channel(false);
    {
        let mut guard = state.active.lock().await;
        *guard = Some(ActiveSession { shutdown_tx: tx });
    }

    let snap = Arc::clone(&state.snapshot);
    let password = req.password;
    tokio::spawn(async move {
        let _ = run_host_session(relay_addr, game_addr, password, snap, rx).await;
    });

    if req.publish_public && !req.is_private {
        if let (Some(api), Some(world_name)) = (req.control_api, req.world_name) {
            let nick = req
                .host_nickname
                .filter(|s| s.trim().len() >= 2)
                .or_else(|| auth_user.map(|u| u.display_name))
                .unwrap_or_else(|| "Petani".to_string());
            let snap_wait = Arc::clone(&state.snapshot);
            let http = state.http.clone();
            let region = req.region_code.unwrap_or_else(|| "ID".to_string());
            let game_type = req.game_type.unwrap_or_else(|| "VANILLA".to_string());
            let host_device = req.host_device.unwrap_or_else(|| "DESKTOP".to_string());
            let game_version = req.game_version;
            let season_day = req.season_day;
            tokio::spawn(async move {
                for _ in 0..25 {
                    sleep(Duration::from_millis(250)).await;
                    let current = snap_wait.read().await.clone();
                    if let (Some(room_id), Some(host_token)) = (current.room_id, current.host_token) {
                        let url = format!("{}/api/v1/worlds/publish", api.trim_end_matches('/'));
                        let body = serde_json::json!({
                            "room_id": room_id,
                            "host_token": host_token,
                            "world_name": world_name,
                            "host_nickname": nick,
                            "region_code": region,
                            "game_type": game_type,
                            "host_device": host_device,
                            "game_version": game_version,
                            "season_day": season_day,
                        });
                        if let Err(err) = http.post(&url).json(&body).send().await {
                            warn!(%err, "Gagal publish world publik otomatis");
                        }
                        break;
                    }
                    if current.last_error.is_some() {
                        break;
                    }
                }
            });
        }
    }

    let msg = if req.is_private {
        "Membuka Room Private terenkripsi..."
    } else {
        "Membuka Room..."
    };
    (
        StatusCode::OK,
        Json(UiActionResponse {
            ok: true,
            message: msg.to_string(),
        }),
    )
}

async fn start_guest_handler(
    State(state): State<UiState>,
    Json(req): Json<StartGuestReq>,
) -> (StatusCode, Json<UiActionResponse>) {
    let relay_addr: SocketAddr = match req.relay_addr.trim().parse() {
        Ok(a) => a,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(UiActionResponse {
                    ok: false,
                    message: "Server relay belum terdeteksi. Pastikan server aktif atau atur di Pengaturan Lanjutan.".to_string(),
                }),
            )
        }
    };
    let listen_addr: SocketAddr = match req.listen_addr.trim().parse() {
        Ok(a) => a,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(UiActionResponse {
                    ok: false,
                    message: "Format port lokal tidak valid (contoh: 127.0.0.1:24642).".to_string(),
                }),
            )
        }
    };

    stop_active_internal(&state).await;

    let (tx, rx) = watch::channel(false);
    {
        let mut guard = state.active.lock().await;
        *guard = Some(ActiveSession { shutdown_tx: tx });
    }

    let snap = Arc::clone(&state.snapshot);
    tokio::spawn(async move {
        let _ = run_guest_session(relay_addr, req.room_id, listen_addr, req.password, snap, rx).await;
    });

    (
        StatusCode::OK,
        Json(UiActionResponse {
            ok: true,
            message: format!("Menghubungkan ke Room #{}...", req.room_id),
        }),
    )
}

async fn stop_session_handler(
    State(state): State<UiState>,
) -> (StatusCode, Json<UiActionResponse>) {
    stop_active_internal(&state).await;
    (
        StatusCode::OK,
        Json(UiActionResponse {
            ok: true,
            message: "Sesi meshnet dihentikan.".to_string(),
        }),
    )
}

async fn proxy_worlds_handler(
    State(state): State<UiState>,
    Query(q): Query<WorldsQuery>,
) -> (StatusCode, Json<serde_json::Value>) {
    let url = format!("{}/api/v1/worlds", q.api.trim_end_matches('/'));
    match state.http.get(&url).send().await {
        Ok(resp) if resp.status().is_success() => match resp.json::<serde_json::Value>().await {
            Ok(val) => (StatusCode::OK, Json(val)),
            Err(_) => (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({ "error": "Respons daftar world tidak valid." })),
            ),
        },
        Ok(resp) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": format!("Server relay mengembalikan HTTP {}.", resp.status()) })),
        ),
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": "Tidak dapat terhubung ke server relay. Klik Cek Ulang." })),
        ),
    }
}

async fn proxy_feedback_handler(
    State(state): State<UiState>,
    Json(req): Json<FeedbackReq>,
) -> (StatusCode, Json<UiActionResponse>) {
    let url = format!("{}/api/v1/feedback", req.api.trim_end_matches('/'));
    let auth_nick = state
        .auth_user
        .read()
        .await
        .as_ref()
        .map(|u| u.display_name.clone());
    let nickname = if req.nickname.trim().is_empty() {
        auth_nick.unwrap_or_else(|| "Anonim".to_string())
    } else {
        req.nickname.trim().to_string()
    };
    let body = serde_json::json!({
        "kind": req.kind,
        "message": req.message,
        "nickname": nickname,
        "client_version": env!("CARGO_PKG_VERSION"),
    });
    match state.http.post(&url).json(&body).send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            match resp.json::<serde_json::Value>().await {
                Ok(v) => {
                    let ok = v.get("ok").and_then(|b| b.as_bool()).unwrap_or(false);
                    let msg = v
                        .get("message")
                        .and_then(|s| s.as_str())
                        .unwrap_or("Selesai.")
                        .to_string();
                    (status, Json(UiActionResponse { ok, message: msg }))
                }
                Err(_) => (
                    StatusCode::BAD_GATEWAY,
                    Json(UiActionResponse {
                        ok: false,
                        message: "Respons server feedback tidak terbaca.".to_string(),
                    }),
                ),
            }
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(UiActionResponse {
                ok: false,
                message: "Tidak dapat menghubungi server relay.".to_string(),
            }),
        ),
    }
}


#[derive(Deserialize)]
struct RoomPeersQuery {
    api: String,
    room_id: u32,
}

#[derive(Deserialize)]
struct RoomNicknameReq {
    api: String,
    room_id: u32,
    peer_id: u16,
    nickname: String,
    #[serde(default)]
    game_type: Option<String>,
    #[serde(default)]
    device_type: Option<String>,
}

#[derive(Deserialize)]
struct RoomLinksReq {
    api: String,
    room_id: u32,
    #[serde(default)]
    discord_url: Option<String>,
    #[serde(default)]
    mod_url: Option<String>,
    #[serde(default)]
    room_note: Option<String>,
}

#[derive(Deserialize)]
struct RoomKickReq {
    api: String,
    room_id: u32,
    target_peer_id: u16,
    #[serde(default)]
    ban_ip: bool,
}

#[derive(Deserialize)]
struct LocalChatQuery {
    api: String,
    channel: String,
    room_id: Option<u32>,
    after_id: Option<u64>,
}

#[derive(Deserialize)]
struct LocalChatPostReq {
    api: String,
    channel: String,
    room_id: Option<u32>,
    peer_id: Option<u16>,
    sender_name: String,
    text: String,
}

async fn proxy_room_peers_handler(
    State(state): State<UiState>,
    Query(q): Query<RoomPeersQuery>,
) -> (StatusCode, Json<serde_json::Value>) {
    let url = format!(
        "{}/api/v1/rooms/{}/peers",
        q.api.trim_end_matches('/'),
        q.room_id
    );
    match state.http.get(&url).send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            match resp.json::<serde_json::Value>().await {
                Ok(val) => (status, Json(val)),
                Err(_) => (
                    StatusCode::BAD_GATEWAY,
                    Json(serde_json::json!({ "error": "Respons daftar pengguna tidak valid." })),
                ),
            }
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": "Gagal menghubungi server relay." })),
        ),
    }
}

async fn proxy_room_nickname_handler(
    State(state): State<UiState>,
    Json(req): Json<RoomNicknameReq>,
) -> (StatusCode, Json<UiActionResponse>) {
    let url = format!(
        "{}/api/v1/rooms/{}/nickname",
        req.api.trim_end_matches('/'),
        req.room_id
    );
    let body = serde_json::json!({
        "peer_id": req.peer_id,
        "nickname": req.nickname,
        "game_type": req.game_type,
        "device_type": req.device_type,
    });
    match state.http.post(&url).json(&body).send().await {
        Ok(resp) if resp.status().is_success() => (
            StatusCode::OK,
            Json(UiActionResponse {
                ok: true,
                message: "Nickname diperbarui.".to_string(),
            }),
        ),
        _ => (
            StatusCode::BAD_GATEWAY,
            Json(UiActionResponse {
                ok: false,
                message: "Gagal memperbarui nickname.".to_string(),
            }),
        ),
    }
}

async fn proxy_room_links_handler(
    State(state): State<UiState>,
    Json(req): Json<RoomLinksReq>,
) -> (StatusCode, Json<UiActionResponse>) {
    let snap = state.snapshot.read().await.clone();
    let Some(host_token) = snap.host_token else {
        return (
            StatusCode::FORBIDDEN,
            Json(UiActionResponse {
                ok: false,
                message: "Hanya Host room yang bisa menyimpan link.".to_string(),
            }),
        );
    };
    let url = format!(
        "{}/api/v1/rooms/{}/links",
        req.api.trim_end_matches('/'),
        req.room_id
    );
    let body = serde_json::json!({
        "host_token": host_token,
        "discord_url": req.discord_url,
        "mod_url": req.mod_url,
        "room_note": req.room_note,
    });
    match state.http.post(&url).json(&body).send().await {
        Ok(resp) => {
            let status = resp.status();
            let parsed = resp.json::<UiActionResponse>().await.ok();
            if status.is_success() {
                (
                    StatusCode::OK,
                    Json(parsed.unwrap_or(UiActionResponse {
                        ok: true,
                        message: "Link room disimpan.".to_string(),
                    })),
                )
            } else {
                (
                    StatusCode::BAD_REQUEST,
                    Json(parsed.unwrap_or(UiActionResponse {
                        ok: false,
                        message: "Link ditolak oleh server.".to_string(),
                    })),
                )
            }
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(UiActionResponse {
                ok: false,
                message: "Gagal menghubungi server relay.".to_string(),
            }),
        ),
    }
}

async fn proxy_room_kick_handler(
    State(state): State<UiState>,
    Json(req): Json<RoomKickReq>,
) -> (StatusCode, Json<UiActionResponse>) {
    let snap = state.snapshot.read().await.clone();
    let Some(host_token) = snap.host_token else {
        return (
            StatusCode::FORBIDDEN,
            Json(UiActionResponse {
                ok: false,
                message: "Hanya Host room yang bisa mengeluarkan pemain.".to_string(),
            }),
        );
    };
    let url = format!(
        "{}/api/v1/rooms/{}/kick",
        req.api.trim_end_matches('/'),
        req.room_id
    );
    let body = serde_json::json!({
        "host_token": host_token,
        "target_peer_id": req.target_peer_id,
        "ban_ip": req.ban_ip,
    });
    match state.http.post(&url).json(&body).send().await {
        Ok(resp) => {
            let status = resp.status();
            let parsed = resp.json::<UiActionResponse>().await.ok();
            if status.is_success() {
                (
                    StatusCode::OK,
                    Json(parsed.unwrap_or(UiActionResponse {
                        ok: true,
                        message: "Pemain dikeluarkan.".to_string(),
                    })),
                )
            } else {
                (
                    StatusCode::BAD_REQUEST,
                    Json(parsed.unwrap_or(UiActionResponse {
                        ok: false,
                        message: "Gagal mengeluarkan pemain.".to_string(),
                    })),
                )
            }
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(UiActionResponse {
                ok: false,
                message: "Gagal menghubungi server relay.".to_string(),
            }),
        ),
    }
}

#[derive(Deserialize)]
struct PortCheckQuery {
    addr: String,
}

async fn port_check_handler(
    Query(q): Query<PortCheckQuery>,
) -> (StatusCode, Json<serde_json::Value>) {
    let parsed: SocketAddr = match q.addr.trim().parse() {
        Ok(a) => a,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "ok": false,
                    "available": false,
                    "message": "Format alamat tidak valid (contoh: 127.0.0.1:24642)."
                })),
            );
        }
    };
    match std::net::UdpSocket::bind(parsed) {
        Ok(_sock) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "ok": true,
                "available": true,
                "message": format!("Port {} kosong dan siap dipakai.", parsed)
            })),
        ),
        Err(_) => (
            StatusCode::OK,
            Json(serde_json::json!({
                "ok": true,
                "available": false,
                "suggested_addr": format!("{}:{}", parsed.ip(), parsed.port().saturating_add(1)),
                "message": format!(
                    "Port {} sedang dipakai aplikasi lain. Jika tes 2 sesi di 1 PC, gunakan {}:{}.",
                    parsed,
                    parsed.ip(),
                    parsed.port().saturating_add(1)
                )
            })),
        ),
    }
}

async fn proxy_get_chat_handler(
    State(state): State<UiState>,
    Query(q): Query<LocalChatQuery>,
) -> (StatusCode, Json<serde_json::Value>) {
    let base = q.api.trim_end_matches('/');
    let after = q.after_id.unwrap_or(0);
    let url = if q.channel == "room" {
        let Some(rid) = q.room_id else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "room_id diperlukan untuk Chat Room." })),
            );
        };
        format!("{}/api/v1/rooms/{}/chat?after_id={}", base, rid, after)
    } else {
        format!("{}/api/v1/chat/global?after_id={}", base, after)
    };

    match state.http.get(&url).send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            match resp.json::<serde_json::Value>().await {
                Ok(val) => (status, Json(val)),
                Err(_) => (
                    StatusCode::BAD_GATEWAY,
                    Json(serde_json::json!({ "error": "Respons chat tidak valid." })),
                ),
            }
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "error": "Gagal memuat chat dari server relay." })),
        ),
    }
}

async fn proxy_post_chat_handler(
    State(state): State<UiState>,
    Json(req): Json<LocalChatPostReq>,
) -> (StatusCode, Json<serde_json::Value>) {
    let base = req.api.trim_end_matches('/');
    let (url, body) = if req.channel == "room" {
        let Some(rid) = req.room_id else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "message": "room_id diperlukan untuk Chat Room." })),
            );
        };
        (
            format!("{}/api/v1/rooms/{}/chat", base, rid),
            serde_json::json!({
                "peer_id": req.peer_id,
                "sender_name": req.sender_name,
                "text": req.text,
            }),
        )
    } else {
        (
            format!("{}/api/v1/chat/global", base),
            serde_json::json!({
                "sender_name": req.sender_name,
                "text": req.text,
            }),
        )
    };

    match state.http.post(&url).json(&body).send().await {
        Ok(resp) => {
            let status = StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(StatusCode::BAD_GATEWAY);
            match resp.json::<serde_json::Value>().await {
                Ok(val) => (status, Json(val)),
                Err(_) => (
                    StatusCode::BAD_GATEWAY,
                    Json(serde_json::json!({ "ok": false, "message": "Respons kirim chat tidak terbaca." })),
                ),
            }
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({ "ok": false, "message": "Gagal mengirim pesan ke server relay." })),
        ),
    }
}
