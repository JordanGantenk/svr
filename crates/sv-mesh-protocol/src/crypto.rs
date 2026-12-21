use chacha20poly1305::{
    aead::{Aead, KeyInit},
    ChaCha20Poly1305, Nonce,
};
use sha2::{Digest, Sha256};

pub const NONCE_LEN: usize = 12;
pub const TAG_LEN: usize = 16;
pub const CRYPTO_OVERHEAD: usize = NONCE_LEN + TAG_LEN;

/// Hash password untuk validasi room lock di Relay Server.
/// Menggunakan domain terpisah agar Relay tidak pernah mengetahui kunci E2E.
pub fn hash_room_password(password: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"sv-mesh-auth-v2:");
    hasher.update(password.as_bytes());
    hasher.finalize().into()
}

/// Menurunkan kunci E2E 32-byte di sisi klien (Host & Guest).
/// Kunci ini tidak pernah dikirim ke Relay Server.
pub fn derive_room_key(room_id: u32, password: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"sv-mesh-e2e-v2:");
    hasher.update(room_id.to_be_bytes());
    hasher.update(b":");
    hasher.update(password.as_bytes());
    hasher.finalize().into()
}

/// Perbandingan constant-time untuk 32-byte hash.
pub fn constant_time_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff: u8 = 0;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

pub struct RoomCipher {
    cipher: ChaCha20Poly1305,
    room_id: u32,
    sender_id: u16,
    counter: u64,
}

impl RoomCipher {
    pub fn new(room_id: u32, sender_id: u16, password: &str) -> Self {
        let key = derive_room_key(room_id, password);
        Self {
            cipher: ChaCha20Poly1305::new(&key.into()),
            room_id,
            sender_id,
            counter: 1,
        }
    }

    fn build_nonce(&mut self) -> [u8; NONCE_LEN] {
        let seq = self.counter;
        self.counter = self.counter.wrapping_add(1);
        let seq_bytes = seq.to_be_bytes();
        let mut nonce = [0u8; NONCE_LEN];
        nonce[0..4].copy_from_slice(&self.room_id.to_be_bytes());
        nonce[4..6].copy_from_slice(&self.sender_id.to_be_bytes());
        nonce[6..12].copy_from_slice(&seq_bytes[2..8]);
        nonce
    }

    /// Output format: [12-byte nonce][ciphertext + 16-byte Poly1305 tag]
    pub fn encrypt(&mut self, plaintext: &[u8]) -> Option<Vec<u8>> {
        let nonce_bytes = self.build_nonce();
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = self.cipher.encrypt(nonce, plaintext).ok()?;
        let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ciphertext);
        Some(out)
    }

    pub fn decrypt(&self, data: &[u8]) -> Option<Vec<u8>> {
        if data.len() < CRYPTO_OVERHEAD {
            return None;
        }
        let nonce = Nonce::from_slice(&data[0..NONCE_LEN]);
        self.cipher.decrypt(nonce, &data[NONCE_LEN..]).ok()
    }
}
