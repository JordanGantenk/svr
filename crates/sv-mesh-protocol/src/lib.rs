pub mod crypto;

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

pub const MAGIC: [u8; 2] = [0x53, 0x56]; // "SV"
pub const PROTOCOL_VERSION: u8 = 2;
pub const HEADER_LEN: usize = 14;
pub const MAX_PAYLOAD_LEN: usize = 1360;
pub const MAX_PLAINTEXT_LEN: usize = MAX_PAYLOAD_LEN - crypto::CRYPTO_OVERHEAD;
pub const MAX_PACKET_LEN: usize = HEADER_LEN + MAX_PAYLOAD_LEN;
pub const HOST_PEER_ID: u16 = 0;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsgType {
    RegisterHost = 1,
    JoinRoom = 2,
    GameData = 3,
    Ping = 4,
    Pong = 5,
    RoomInfo = 6,
    Error = 7,
    Leave = 8,
    PeerEndpoint = 9,
    Punch = 10,
    PunchAck = 11,
}

impl MsgType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::RegisterHost),
            2 => Some(Self::JoinRoom),
            3 => Some(Self::GameData),
            4 => Some(Self::Ping),
            5 => Some(Self::Pong),
            6 => Some(Self::RoomInfo),
            7 => Some(Self::Error),
            8 => Some(Self::Leave),
            9 => Some(Self::PeerEndpoint),
            10 => Some(Self::Punch),
            11 => Some(Self::PunchAck),
            _ => None,
        }
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    RoomNotFound = 1,
    RoomFull = 2,
    UnauthorizedPeer = 3,
    RateLimited = 4,
    RegionBlocked = 5,
    MaxRoomsReached = 6,
    InvalidPassword = 7,
}

impl ErrorCode {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::RoomNotFound),
            2 => Some(Self::RoomFull),
            3 => Some(Self::UnauthorizedPeer),
            4 => Some(Self::RateLimited),
            5 => Some(Self::RegionBlocked),
            6 => Some(Self::MaxRoomsReached),
            7 => Some(Self::InvalidPassword),
            _ => None,
        }
    }

    pub fn user_message(self) -> &'static str {
        match self {
            Self::RoomNotFound => "Room tidak ditemukan atau Host sudah menutup sesi.",
            Self::RoomFull => "Room sudah penuh.",
            Self::UnauthorizedPeer => "Sesi tidak valid, silakan hubungkan ulang.",
            Self::RateLimited => "Terlalu banyak permintaan, tunggu beberapa detik lalu coba lagi.",
            Self::RegionBlocked => "Region jaringan kamu tidak diizinkan untuk server ini.",
            Self::MaxRoomsReached => "Server relay sedang mencapai batas maksimum room aktif.",
            Self::InvalidPassword => "Password room salah.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketHeader {
    pub msg_type: MsgType,
    pub room_id: u32,
    pub sender_id: u16,
    pub target_id: u16,
    pub payload_len: u16,
}

impl PacketHeader {
    pub fn decode(buf: &[u8]) -> Option<(Self, &[u8])> {
        if buf.len() < HEADER_LEN {
            return None;
        }
        if buf[0..2] != MAGIC || buf[2] != PROTOCOL_VERSION {
            return None;
        }
        let msg_type = MsgType::from_u8(buf[3])?;
        let room_id = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]);
        let sender_id = u16::from_be_bytes([buf[8], buf[9]]);
        let target_id = u16::from_be_bytes([buf[10], buf[11]]);
        let payload_len = u16::from_be_bytes([buf[12], buf[13]]);

        let payload_len_usize = payload_len as usize;
        if payload_len_usize > MAX_PAYLOAD_LEN || buf.len() < HEADER_LEN + payload_len_usize {
            return None;
        }

        let header = Self {
            msg_type,
            room_id,
            sender_id,
            target_id,
            payload_len,
        };
        Some((header, &buf[HEADER_LEN..HEADER_LEN + payload_len_usize]))
    }

    pub fn encode_into(&self, payload: &[u8], out: &mut [u8]) -> Option<usize> {
        if payload.len() > MAX_PAYLOAD_LEN || out.len() < HEADER_LEN + payload.len() {
            return None;
        }
        out[0..2].copy_from_slice(&MAGIC);
        out[2] = PROTOCOL_VERSION;
        out[3] = self.msg_type as u8;
        out[4..8].copy_from_slice(&self.room_id.to_be_bytes());
        out[8..10].copy_from_slice(&self.sender_id.to_be_bytes());
        out[10..12].copy_from_slice(&self.target_id.to_be_bytes());
        out[12..14].copy_from_slice(&(payload.len() as u16).to_be_bytes());
        out[HEADER_LEN..HEADER_LEN + payload.len()].copy_from_slice(payload);
        Some(HEADER_LEN + payload.len())
    }
}

/// Encode SocketAddr (IPv4 = 7 byte, IPv6 = 19 byte) untuk signaling NAT Hole Punching.
pub fn encode_socket_addr(addr: SocketAddr) -> Vec<u8> {
    match addr.ip() {
        IpAddr::V4(v4) => {
            let mut out = Vec::with_capacity(7);
            out.push(4);
            out.extend_from_slice(&v4.octets());
            out.extend_from_slice(&addr.port().to_be_bytes());
            out
        }
        IpAddr::V6(v6) => {
            let mut out = Vec::with_capacity(19);
            out.push(6);
            out.extend_from_slice(&v6.octets());
            out.extend_from_slice(&addr.port().to_be_bytes());
            out
        }
    }
}

pub fn decode_socket_addr(buf: &[u8]) -> Option<SocketAddr> {
    if buf.is_empty() {
        return None;
    }
    match buf[0] {
        4 if buf.len() >= 7 => {
            let ip = Ipv4Addr::new(buf[1], buf[2], buf[3], buf[4]);
            let port = u16::from_be_bytes([buf[5], buf[6]]);
            Some(SocketAddr::new(IpAddr::V4(ip), port))
        }
        6 if buf.len() >= 19 => {
            let octets: [u8; 16] = buf[1..17].try_into().ok()?;
            let ip = Ipv6Addr::from(octets);
            let port = u16::from_be_bytes([buf[17], buf[18]]);
            Some(SocketAddr::new(IpAddr::V6(ip), port))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{constant_time_eq_32, hash_room_password, RoomCipher};

    #[test]
    fn roundtrip_encrypted_game_packet() {
        let mut host_cipher = RoomCipher::new(1042, HOST_PEER_ID, "kebun123");
        let guest_cipher = RoomCipher::new(1042, 1, "kebun123");
        let wrong_cipher = RoomCipher::new(1042, 1, "salah");

        let plaintext = b"stardew-udp-payload";
        let encrypted = host_cipher.encrypt(plaintext).expect("encrypt failed");
        assert_eq!(encrypted.len(), plaintext.len() + crypto::CRYPTO_OVERHEAD);

        let decrypted = guest_cipher.decrypt(&encrypted).expect("decrypt failed");
        assert_eq!(decrypted, plaintext);
        assert!(wrong_cipher.decrypt(&encrypted).is_none());
    }

    #[test]
    fn roundtrip_endpoint_v4_and_v6() {
        let v4: SocketAddr = "203.0.113.5:51820".parse().unwrap();
        assert_eq!(decode_socket_addr(&encode_socket_addr(v4)), Some(v4));

        let v6: SocketAddr = "[2001:db8::1]:24642".parse().unwrap();
        assert_eq!(decode_socket_addr(&encode_socket_addr(v6)), Some(v6));
    }

    #[test]
    fn password_hash_matches() {
        let h1 = hash_room_password("rahasia");
        let h2 = hash_room_password("rahasia");
        let h3 = hash_room_password("beda");
        assert!(constant_time_eq_32(&h1, &h2));
        assert!(!constant_time_eq_32(&h1, &h3));
    }
}
