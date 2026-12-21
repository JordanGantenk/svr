use serde::Serialize;
use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use sv_mesh_protocol::{
    crypto::{hash_room_password, RoomCipher},
    decode_socket_addr, ErrorCode, MsgType, PacketHeader, HOST_PEER_ID, MAX_PACKET_LEN,
    MAX_PLAINTEXT_LEN,
};
use tokio::net::UdpSocket;
use tokio::sync::{watch, Mutex, RwLock};
use tokio::time;
use tracing::{error, info, warn};

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(2);
const HANDSHAKE_RETRIES: usize = 5;
const PING_INTERVAL: Duration = Duration::from_secs(2);
const RECONNECT_THRESHOLD: Duration = Duration::from_secs(6);
const DIRECT_P2P_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionMode {
    Idle,
    Host,
    Guest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionState {
    Idle,
    Handshaking,
    DirectP2p,
    Relayed,
    Degraded,
    Reconnecting,
    Error,
}

impl ConnectionState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "Belum Terhubung",
            Self::Handshaking => "Menghubungkan ke Relay...",
            Self::DirectP2p => "Direct P2P (Terhubung Langsung)",
            Self::Relayed => "Terhubung via Relay (Fallback)",
            Self::Degraded => "Koneksi Kurang Stabil",
            Self::Reconnecting => "Menyambung Ulang...",
            Self::Error => "Gagal Terhubung",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionSnapshot {
    pub mode: SessionMode,
    pub connection_state: ConnectionState,
    pub status_label: String,
    pub room_id: Option<u32>,
    pub peer_id: Option<u16>,
    pub host_token: Option<u64>,
    pub is_locked: bool,
    pub ping_ms: Option<f64>,
    pub jitter_ms: f64,
    pub connected_devices: u16,
    pub relay_addr: Option<String>,
    pub local_lan_addr: Option<String>,
    pub last_error: Option<String>,
}

impl Default for SessionSnapshot {
    fn default() -> Self {
        Self {
            mode: SessionMode::Idle,
            connection_state: ConnectionState::Idle,
            status_label: ConnectionState::Idle.label().to_string(),
            room_id: None,
            peer_id: None,
            host_token: None,
            is_locked: false,
            ping_ms: None,
            jitter_ms: 0.0,
            connected_devices: 0,
            relay_addr: None,
            local_lan_addr: None,
            last_error: None,
        }
    }
}

struct DirectRoute {
    addr: SocketAddr,
    last_direct_rx: Instant,
}

struct NetMetrics {
    last_pong: Instant,
    last_rtt_ms: Option<f64>,
    jitter_ms: f64,
    connected_peers: u16,
    has_direct_p2p: bool,
    state: ConnectionState,
}

impl NetMetrics {
    fn new(initial_peers: u16) -> Self {
        Self {
            last_pong: Instant::now(),
            last_rtt_ms: None,
            jitter_ms: 0.0,
            connected_peers: initial_peers,
            has_direct_p2p: false,
            state: ConnectionState::Relayed,
        }
    }

    fn record_pong(&mut self, rtt_ms: f64, connected_peers: u16) {
        if let Some(prev) = self.last_rtt_ms {
            let diff = (rtt_ms - prev).abs();
            self.jitter_ms += (diff - self.jitter_ms) / 16.0;
        }
        self.last_rtt_ms = Some(rtt_ms);
        self.last_pong = Instant::now();
        self.connected_peers = connected_peers;
        self.recompute_state();
    }

    fn set_direct_p2p(&mut self, active: bool) {
        self.has_direct_p2p = active;
        self.recompute_state();
    }

    fn recompute_state(&mut self) -> ConnectionState {
        if self.last_pong.elapsed() >= RECONNECT_THRESHOLD {
            self.state = ConnectionState::Reconnecting;
        } else if self.last_rtt_ms.unwrap_or(0.0) > 250.0 || self.jitter_ms > 50.0 {
            self.state = ConnectionState::Degraded;
        } else if self.has_direct_p2p {
            self.state = ConnectionState::DirectP2p;
        } else {
            self.state = ConnectionState::Relayed;
        }
        self.state
    }
}

async fn perform_handshake(
    relay_sock: &UdpSocket,
    relay_addr: SocketAddr,
    req_header: PacketHeader,
    password_hash: &[u8; 32],
) -> Result<(u32, u16, u16, u64), String> {
    let mut out = [0u8; MAX_PACKET_LEN];
    let len = req_header
        .encode_into(password_hash, &mut out)
        .ok_or_else(|| "Gagal encode paket handshake".to_string())?;
    let mut in_buf = [0u8; 2048];

    for attempt in 1..=HANDSHAKE_RETRIES {
        relay_sock
            .send_to(&out[..len], relay_addr)
            .await
            .map_err(|e| format!("Gagal kirim handshake ke relay: {}", e))?;

        let deadline = Instant::now() + HANDSHAKE_TIMEOUT;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                warn!(attempt, max = HANDSHAKE_RETRIES, "Handshake timeout, mencoba ulang...");
                break;
            }
            match time::timeout(remaining, relay_sock.recv_from(&mut in_buf)).await {
                Ok(Ok((n, from))) if from == relay_addr => {
                    if let Some((hdr, payload)) = PacketHeader::decode(&in_buf[..n]) {
                        match hdr.msg_type {
                            MsgType::RoomInfo if payload.len() >= 10 => {
                                let count = u16::from_be_bytes([payload[0], payload[1]]);
                                let token =
                                    u64::from_be_bytes(payload[2..10].try_into().unwrap());
                                return Ok((hdr.room_id, hdr.target_id, count, token));
                            }
                            MsgType::Error if !payload.is_empty() => {
                                let msg = ErrorCode::from_u8(payload[0])
                                    .map(|c| c.user_message())
                                    .unwrap_or("Error tidak dikenal dari server relay.");
                                return Err(msg.to_string());
                            }
                            _ => {}
                        }
                    }
                }
                Ok(Ok(_)) => {}
                Ok(Err(e)) if e.kind() == ErrorKind::ConnectionReset => {
                    warn!(attempt, max = HANDSHAKE_RETRIES, "Port relay belum merespons (WSAECONNRESET), menunggu retry...");
                    time::sleep(Duration::from_millis(500)).await;
                    break;
                }
                Ok(Err(e)) => return Err(format!("Error socket saat handshake: {}", e)),
                Err(_) => {
                    warn!(attempt, max = HANDSHAKE_RETRIES, "Handshake timeout, mencoba ulang...");
                    break;
                }
            }
        }
    }

    Err("Tidak ada respons dari server relay. Pastikan server aktif dan port UDP terbuka.".to_string())
}

async fn send_leave(
    relay_sock: &UdpSocket,
    relay_addr: SocketAddr,
    room_id: u32,
    peer_id: u16,
    token: u64,
) {
    let mut out = [0u8; MAX_PACKET_LEN];
    let hdr = PacketHeader {
        msg_type: MsgType::Leave,
        room_id,
        sender_id: peer_id,
        target_id: HOST_PEER_ID,
        payload_len: 8,
    };
    if let Some(len) = hdr.encode_into(&token.to_be_bytes(), &mut out) {
        let _ = relay_sock.send_to(&out[..len], relay_addr).await;
    }
}

fn spawn_hole_punch_burst(
    sock: Arc<UdpSocket>,
    peer_addr: SocketAddr,
    room_id: u32,
    sender_id: u16,
    target_id: u16,
) {
    tokio::spawn(async move {
        let mut out = [0u8; MAX_PACKET_LEN];
        let hdr = PacketHeader {
            msg_type: MsgType::Punch,
            room_id,
            sender_id,
            target_id,
            payload_len: 0,
        };
        if let Some(len) = hdr.encode_into(&[], &mut out) {
            for _ in 0..5 {
                let _ = sock.send_to(&out[..len], peer_addr).await;
                time::sleep(Duration::from_millis(120)).await;
            }
        }
    });
}

fn spawn_ping_loop(
    relay_sock: Arc<UdpSocket>,
    relay_addr: SocketAddr,
    room_id: u32,
    my_peer_id: u16,
    token: u64,
    epoch: Instant,
    metrics: Arc<Mutex<NetMetrics>>,
    direct_routes: Arc<Mutex<HashMap<u16, DirectRoute>>>,
    snapshot: Arc<RwLock<SessionSnapshot>>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = time::interval(PING_INTERVAL);
        let mut out = [0u8; MAX_PACKET_LEN];
        let mut tick_count: u64 = 0;

        loop {
            interval.tick().await;
            tick_count += 1;

            let ts_us = epoch.elapsed().as_micros() as u64;
            let mut ping_payload = [0u8; 16];
            ping_payload[0..8].copy_from_slice(&ts_us.to_be_bytes());
            ping_payload[8..16].copy_from_slice(&token.to_be_bytes());
            let hdr = PacketHeader {
                msg_type: MsgType::Ping,
                room_id,
                sender_id: my_peer_id,
                target_id: HOST_PEER_ID,
                payload_len: 16,
            };
            if let Some(len) = hdr.encode_into(&ping_payload, &mut out) {
                let _ = relay_sock.send_to(&out[..len], relay_addr).await;
            }

            let active_p2p = {
                let mut routes = direct_routes.lock().await;
                routes.retain(|peer_id, route| {
                    let alive = route.last_direct_rx.elapsed() <= DIRECT_P2P_TIMEOUT;
                    if !alive {
                        warn!(peer_id, addr = %route.addr, "Jalur Direct P2P timeout, otomatis fallback ke Relay");
                    }
                    alive
                });
                let targets: Vec<(u16, SocketAddr)> =
                    routes.iter().map(|(&id, r)| (id, r.addr)).collect();
                drop(routes);

                for (peer_id, addr) in &targets {
                    let p_hdr = PacketHeader {
                        msg_type: MsgType::Punch,
                        room_id,
                        sender_id: my_peer_id,
                        target_id: *peer_id,
                        payload_len: 0,
                    };
                    if let Some(len) = p_hdr.encode_into(&[], &mut out) {
                        let _ = relay_sock.send_to(&out[..len], *addr).await;
                    }
                }
                !targets.is_empty()
            };

            let (state, rtt_ms, jitter_ms, connected_peers) = {
                let mut m = metrics.lock().await;
                m.set_direct_p2p(active_p2p);
                let st = m.recompute_state();
                (st, m.last_rtt_ms, m.jitter_ms, m.connected_peers)
            };

            {
                let mut snap = snapshot.write().await;
                snap.connection_state = state;
                snap.status_label = state.label().to_string();
                snap.ping_ms = rtt_ms;
                snap.jitter_ms = jitter_ms;
                snap.connected_devices = connected_peers;
            }

            if tick_count % 5 == 0 {
                let rtt_str = rtt_ms
                    .map(|v| format!("{:.1} ms", v))
                    .unwrap_or_else(|| "-".to_string());
                info!(
                    status = state.label(),
                    ping_relay = %rtt_str,
                    jitter = %format!("{:.1} ms", jitter_ms),
                    connected_devices = connected_peers,
                    "Status Meshnet"
                );
            }
        }
    })
}

pub async fn run_host_session(
    relay_addr: SocketAddr,
    game_addr: SocketAddr,
    password: String,
    snapshot: Arc<RwLock<SessionSnapshot>>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(u32, u64), String> {
    {
        let mut snap = snapshot.write().await;
        *snap = SessionSnapshot {
            mode: SessionMode::Host,
            connection_state: ConnectionState::Handshaking,
            status_label: ConnectionState::Handshaking.label().to_string(),
            is_locked: !password.is_empty(),
            relay_addr: Some(relay_addr.to_string()),
            local_lan_addr: Some(game_addr.to_string()),
            ..Default::default()
        };
    }

    let relay_sock = Arc::new(
        UdpSocket::bind("0.0.0.0:0")
            .await
            .map_err(|e| format!("Gagal membuka socket UDP: {}", e))?,
    );
    let epoch = Instant::now();
    let pwd_hash = hash_room_password(&password);

    let (room_id, my_peer_id, initial_peers, token) = match perform_handshake(
        &relay_sock,
        relay_addr,
        PacketHeader {
            msg_type: MsgType::RegisterHost,
            room_id: 0,
            sender_id: HOST_PEER_ID,
            target_id: HOST_PEER_ID,
            payload_len: 32,
        },
        &pwd_hash,
    )
    .await
    {
        Ok(v) => v,
        Err(err) => {
            let mut snap = snapshot.write().await;
            snap.connection_state = ConnectionState::Error;
            snap.status_label = ConnectionState::Error.label().to_string();
            snap.last_error = Some(err.clone());
            return Err(err);
        }
    };

    {
        let mut snap = snapshot.write().await;
        snap.connection_state = ConnectionState::Relayed;
        snap.status_label = ConnectionState::Relayed.label().to_string();
        snap.room_id = Some(room_id);
        snap.peer_id = Some(my_peer_id);
        snap.host_token = Some(token);
        snap.connected_devices = initial_peers;
        snap.last_error = None;
    }

    info!(
        room_id,
        host_token = token,
        %relay_addr,
        %game_addr,
        locked = !password.is_empty(),
        connected_devices = initial_peers,
        "HOST SIAP (E2E ChaCha20-Poly1305 aktif)"
    );

    let cipher = Arc::new(Mutex::new(RoomCipher::new(room_id, my_peer_id, &password)));
    let direct_routes: Arc<Mutex<HashMap<u16, DirectRoute>>> = Arc::new(Mutex::new(HashMap::new()));
    let metrics = Arc::new(Mutex::new(NetMetrics::new(initial_peers)));

    let ping_handle = spawn_ping_loop(
        Arc::clone(&relay_sock),
        relay_addr,
        room_id,
        my_peer_id,
        token,
        epoch,
        Arc::clone(&metrics),
        Arc::clone(&direct_routes),
        Arc::clone(&snapshot),
    );

    let mut guest_sockets: HashMap<u16, Arc<UdpSocket>> = HashMap::new();
    let mut recv_buf = [0u8; 2048];
    let mut ctrl_out = [0u8; MAX_PACKET_LEN];

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    info!(room_id, "Menutup sesi Host...");
                    break;
                }
            }
            res = relay_sock.recv_from(&mut recv_buf) => {
                let (n, from) = match res {
                    Ok(v) => v,
                    Err(e) if e.kind() == ErrorKind::ConnectionReset => continue,
                    Err(e) => {
                        warn!(%e, "Error recv UDP");
                        continue;
                    }
                };
                let (hdr, payload) = match PacketHeader::decode(&recv_buf[..n]) {
                    Some(p) => p,
                    None => continue,
                };
                if hdr.room_id != room_id {
                    continue;
                }

                match hdr.msg_type {
                    MsgType::Pong if from == relay_addr && payload.len() >= 10 => {
                        let sent_us = u64::from_be_bytes(payload[0..8].try_into().unwrap());
                        let peers = u16::from_be_bytes([payload[8], payload[9]]);
                        let now_us = epoch.elapsed().as_micros() as u64;
                        let rtt_ms = now_us.saturating_sub(sent_us) as f64 / 1000.0;
                        let mut m = metrics.lock().await;
                        m.record_pong(rtt_ms, peers);
                    }
                    MsgType::PeerEndpoint if from == relay_addr => {
                        if let Some(guest_pub_addr) = decode_socket_addr(payload) {
                            info!(guest_id = hdr.sender_id, %guest_pub_addr, "Memulai NAT Hole Punching ke Guest...");
                            spawn_hole_punch_burst(
                                Arc::clone(&relay_sock),
                                guest_pub_addr,
                                room_id,
                                HOST_PEER_ID,
                                hdr.sender_id,
                            );
                        }
                    }
                    MsgType::Punch if from != relay_addr => {
                        let guest_id = hdr.sender_id;
                        if guest_id == HOST_PEER_ID {
                            continue;
                        }
                        {
                            let mut routes = direct_routes.lock().await;
                            let is_new = !routes.contains_key(&guest_id);
                            routes.insert(guest_id, DirectRoute { addr: from, last_direct_rx: Instant::now() });
                            if is_new {
                                info!(guest_id, %from, "Direct P2P berhasil terbentuk dengan Guest!");
                            }
                        }
                        let ack = PacketHeader {
                            msg_type: MsgType::PunchAck,
                            room_id,
                            sender_id: HOST_PEER_ID,
                            target_id: guest_id,
                            payload_len: 0,
                        };
                        if let Some(len) = ack.encode_into(&[], &mut ctrl_out) {
                            let _ = relay_sock.send_to(&ctrl_out[..len], from).await;
                        }
                    }
                    MsgType::PunchAck if from != relay_addr => {
                        let guest_id = hdr.sender_id;
                        if guest_id != HOST_PEER_ID {
                            let mut routes = direct_routes.lock().await;
                            let is_new = !routes.contains_key(&guest_id);
                            routes.insert(guest_id, DirectRoute { addr: from, last_direct_rx: Instant::now() });
                            if is_new {
                                info!(guest_id, %from, "Direct P2P terkonfirmasi dengan Guest!");
                            }
                        }
                    }
                    MsgType::GameData => {
                        let guest_id = hdr.sender_id;
                        if guest_id == HOST_PEER_ID {
                            continue;
                        }
                        if from != relay_addr {
                            let mut routes = direct_routes.lock().await;
                            routes.insert(guest_id, DirectRoute { addr: from, last_direct_rx: Instant::now() });
                        }

                        let plaintext = {
                            let guard = cipher.lock().await;
                            match guard.decrypt(payload) {
                                Some(pt) => pt,
                                None => continue,
                            }
                        };

                        let local_sock = if let Some(existing) = guest_sockets.get(&guest_id) {
                            Arc::clone(existing)
                        } else {
                            let new_sock = match UdpSocket::bind("127.0.0.1:0").await {
                                Ok(s) => Arc::new(s),
                                Err(e) => {
                                    warn!(%e, "Gagal membuka socket lokal untuk Guest");
                                    continue;
                                }
                            };
                            let reader_sock = Arc::clone(&new_sock);
                            let relay_tx = Arc::clone(&relay_sock);
                            let cipher_tx = Arc::clone(&cipher);
                            let routes_tx = Arc::clone(&direct_routes);
                            tokio::spawn(async move {
                                let mut local_buf = [0u8; 2048];
                                let mut out_buf = [0u8; MAX_PACKET_LEN];
                                loop {
                                    match reader_sock.recv_from(&mut local_buf).await {
                                        Ok((gn, gfrom)) if gfrom == game_addr => {
                                            if gn > MAX_PLAINTEXT_LEN {
                                                continue;
                                            }
                                            let encrypted = {
                                                let mut c = cipher_tx.lock().await;
                                                match c.encrypt(&local_buf[..gn]) {
                                                    Some(ct) => ct,
                                                    None => continue,
                                                }
                                            };
                                            let out_hdr = PacketHeader {
                                                msg_type: MsgType::GameData,
                                                room_id,
                                                sender_id: HOST_PEER_ID,
                                                target_id: guest_id,
                                                payload_len: encrypted.len() as u16,
                                            };
                                            if let Some(total) = out_hdr.encode_into(&encrypted, &mut out_buf) {
                                                let dest = {
                                                    let routes = routes_tx.lock().await;
                                                    routes
                                                        .get(&guest_id)
                                                        .filter(|r| r.last_direct_rx.elapsed() <= DIRECT_P2P_TIMEOUT)
                                                        .map(|r| r.addr)
                                                        .unwrap_or(relay_addr)
                                                };
                                                let _ = relay_tx.send_to(&out_buf[..total], dest).await;
                                            }
                                        }
                                        Ok(_) => {}
                                        Err(err) if err.kind() == ErrorKind::ConnectionReset => continue,
                                        Err(_) => break,
                                    }
                                }
                            });

                            guest_sockets.insert(guest_id, Arc::clone(&new_sock));
                            new_sock
                        };

                        let _ = local_sock.send_to(&plaintext, game_addr).await;
                    }
                    MsgType::Error if from == relay_addr && !payload.is_empty() => {
                        if let Some(code) = ErrorCode::from_u8(payload[0]) {
                            error!(message = code.user_message(), "Error dari server relay");
                            let mut snap = snapshot.write().await;
                            snap.last_error = Some(code.user_message().to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    ping_handle.abort();
    send_leave(&relay_sock, relay_addr, room_id, my_peer_id, token).await;
    {
        let mut snap = snapshot.write().await;
        *snap = SessionSnapshot::default();
    }
    Ok((room_id, token))
}

pub async fn run_guest_session(
    relay_addr: SocketAddr,
    room_id: u32,
    listen_addr: SocketAddr,
    password: String,
    snapshot: Arc<RwLock<SessionSnapshot>>,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(), String> {
    {
        let mut snap = snapshot.write().await;
        *snap = SessionSnapshot {
            mode: SessionMode::Guest,
            connection_state: ConnectionState::Handshaking,
            status_label: ConnectionState::Handshaking.label().to_string(),
            room_id: Some(room_id),
            is_locked: !password.is_empty(),
            relay_addr: Some(relay_addr.to_string()),
            local_lan_addr: Some(listen_addr.to_string()),
            ..Default::default()
        };
    }

    let relay_sock = Arc::new(
        UdpSocket::bind("0.0.0.0:0")
            .await
            .map_err(|e| format!("Gagal membuka socket UDP: {}", e))?,
    );
    let local_sock = match UdpSocket::bind(listen_addr).await {
        Ok(s) => Arc::new(s),
        Err(e) => {
            let msg = format!("Port lokal {} sedang dipakai aplikasi lain ({}).", listen_addr, e);
            let mut snap = snapshot.write().await;
            snap.connection_state = ConnectionState::Error;
            snap.status_label = ConnectionState::Error.label().to_string();
            snap.last_error = Some(msg.clone());
            return Err(msg);
        }
    };
    let epoch = Instant::now();
    let pwd_hash = hash_room_password(&password);

    let (joined_room, my_peer_id, initial_peers, token) = match perform_handshake(
        &relay_sock,
        relay_addr,
        PacketHeader {
            msg_type: MsgType::JoinRoom,
            room_id,
            sender_id: 0,
            target_id: HOST_PEER_ID,
            payload_len: 32,
        },
        &pwd_hash,
    )
    .await
    {
        Ok(v) => v,
        Err(err) => {
            let mut snap = snapshot.write().await;
            snap.connection_state = ConnectionState::Error;
            snap.status_label = ConnectionState::Error.label().to_string();
            snap.last_error = Some(err.clone());
            return Err(err);
        }
    };

    {
        let mut snap = snapshot.write().await;
        snap.connection_state = ConnectionState::Relayed;
        snap.status_label = ConnectionState::Relayed.label().to_string();
        snap.room_id = Some(joined_room);
        snap.peer_id = Some(my_peer_id);
        snap.connected_devices = initial_peers;
        snap.last_error = None;
    }

    info!(
        room_id = joined_room,
        my_peer_id,
        %listen_addr,
        connected_devices = initial_peers,
        "GUEST TERHUBUNG! Di Stardew Valley pilih Co-op -> Join LAN Game -> masukkan 127.0.0.1"
    );

    let cipher = Arc::new(Mutex::new(RoomCipher::new(joined_room, my_peer_id, &password)));
    let direct_routes: Arc<Mutex<HashMap<u16, DirectRoute>>> = Arc::new(Mutex::new(HashMap::new()));
    let metrics = Arc::new(Mutex::new(NetMetrics::new(initial_peers)));

    let ping_handle = spawn_ping_loop(
        Arc::clone(&relay_sock),
        relay_addr,
        joined_room,
        my_peer_id,
        token,
        epoch,
        Arc::clone(&metrics),
        Arc::clone(&direct_routes),
        Arc::clone(&snapshot),
    );

    let mut local_game_addr: Option<SocketAddr> = None;
    let mut relay_buf = [0u8; 2048];
    let mut local_buf = [0u8; 2048];
    let mut out_buf = [0u8; MAX_PACKET_LEN];
    let mut ctrl_out = [0u8; MAX_PACKET_LEN];

    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    info!(room_id = joined_room, "Menutup sesi Guest...");
                    break;
                }
            }
            res = local_sock.recv_from(&mut local_buf) => {
                let (n, src) = match res {
                    Ok(v) => v,
                    Err(e) if e.kind() == ErrorKind::ConnectionReset => continue,
                    Err(_) => continue,
                };
                if local_game_addr != Some(src) {
                    local_game_addr = Some(src);
                }
                if n > MAX_PLAINTEXT_LEN {
                    continue;
                }
                let encrypted = {
                    let mut c = cipher.lock().await;
                    match c.encrypt(&local_buf[..n]) {
                        Some(ct) => ct,
                        None => continue,
                    }
                };
                let hdr = PacketHeader {
                    msg_type: MsgType::GameData,
                    room_id: joined_room,
                    sender_id: my_peer_id,
                    target_id: HOST_PEER_ID,
                    payload_len: encrypted.len() as u16,
                };
                if let Some(total) = hdr.encode_into(&encrypted, &mut out_buf) {
                    let dest = {
                        let routes = direct_routes.lock().await;
                        routes
                            .get(&HOST_PEER_ID)
                            .filter(|r| r.last_direct_rx.elapsed() <= DIRECT_P2P_TIMEOUT)
                            .map(|r| r.addr)
                            .unwrap_or(relay_addr)
                    };
                    let _ = relay_sock.send_to(&out_buf[..total], dest).await;
                }
            }
            res = relay_sock.recv_from(&mut relay_buf) => {
                let (n, from) = match res {
                    Ok(v) => v,
                    Err(e) if e.kind() == ErrorKind::ConnectionReset => continue,
                    Err(_) => continue,
                };
                let (hdr, payload) = match PacketHeader::decode(&relay_buf[..n]) {
                    Some(p) => p,
                    None => continue,
                };
                if hdr.room_id != joined_room {
                    continue;
                }

                match hdr.msg_type {
                    MsgType::Pong if from == relay_addr && payload.len() >= 10 => {
                        let sent_us = u64::from_be_bytes(payload[0..8].try_into().unwrap());
                        let peers = u16::from_be_bytes([payload[8], payload[9]]);
                        let now_us = epoch.elapsed().as_micros() as u64;
                        let rtt_ms = now_us.saturating_sub(sent_us) as f64 / 1000.0;
                        let mut m = metrics.lock().await;
                        m.record_pong(rtt_ms, peers);
                    }
                    MsgType::PeerEndpoint if from == relay_addr => {
                        if let Some(host_pub_addr) = decode_socket_addr(payload) {
                            spawn_hole_punch_burst(
                                Arc::clone(&relay_sock),
                                host_pub_addr,
                                joined_room,
                                my_peer_id,
                                HOST_PEER_ID,
                            );
                        }
                    }
                    MsgType::Punch if from != relay_addr && hdr.sender_id == HOST_PEER_ID => {
                        {
                            let mut routes = direct_routes.lock().await;
                            routes.insert(HOST_PEER_ID, DirectRoute { addr: from, last_direct_rx: Instant::now() });
                        }
                        let ack = PacketHeader {
                            msg_type: MsgType::PunchAck,
                            room_id: joined_room,
                            sender_id: my_peer_id,
                            target_id: HOST_PEER_ID,
                            payload_len: 0,
                        };
                        if let Some(len) = ack.encode_into(&[], &mut ctrl_out) {
                            let _ = relay_sock.send_to(&ctrl_out[..len], from).await;
                        }
                    }
                    MsgType::PunchAck if from != relay_addr && hdr.sender_id == HOST_PEER_ID => {
                        let mut routes = direct_routes.lock().await;
                        routes.insert(HOST_PEER_ID, DirectRoute { addr: from, last_direct_rx: Instant::now() });
                    }
                    MsgType::GameData => {
                        if from != relay_addr {
                            let mut routes = direct_routes.lock().await;
                            routes.insert(HOST_PEER_ID, DirectRoute { addr: from, last_direct_rx: Instant::now() });
                        }
                        let plaintext = {
                            let guard = cipher.lock().await;
                            match guard.decrypt(payload) {
                                Some(pt) => pt,
                                None => continue,
                            }
                        };
                        if let Some(dest) = local_game_addr {
                            let _ = local_sock.send_to(&plaintext, dest).await;
                        }
                    }
                    MsgType::Error if from == relay_addr && !payload.is_empty() => {
                        if let Some(code) = ErrorCode::from_u8(payload[0]) {
                            let mut snap = snapshot.write().await;
                            snap.last_error = Some(code.user_message().to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    ping_handle.abort();
    send_leave(&relay_sock, relay_addr, joined_room, my_peer_id, token).await;
    {
        let mut snap = snapshot.write().await;
        *snap = SessionSnapshot::default();
    }
    Ok(())
}
