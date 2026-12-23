//! Cryptographic primitives and DAVE / MLS E2EE boundary for Kestrel.
//!
//! Milestone 2 wires `davey` (pure-Rust Discord DAVE protocol on `openmls`) into
//! `DaveSession` so voice, video, and DM payloads are mandatorily end-to-end encrypted.

use kestrel_proto::error::Result;
use kestrel_proto::ids::{Blake3Hash, UserId, VoiceRoomId};
use kestrel_proto::traits::E2eeSession;

/// Computes the canonical lowercase hex BLAKE3 digest for content-addressed blobs.
pub fn blake3_hash(data: &[u8]) -> Result<Blake3Hash> {
    let hex = blake3::hash(data).to_hex().to_string();
    Blake3Hash::from_hex(hex)
}

/// Deterministic placeholder DAVE/MLS session for M1 headless testing.
/// Replaced by real `davey` + `openmls` epoch ratcheting in M2.
#[derive(Debug, Clone)]
pub struct StubDaveSession {
    room_id: VoiceRoomId,
    fingerprint: String,
}

impl StubDaveSession {
    #[must_use]
    pub fn new(room_id: VoiceRoomId) -> Self {
        let digest = blake3::hash(room_id.0.as_bytes()).to_hex();
        let short = &digest[0..12];
        Self {
            room_id,
            fingerprint: format!("dave-stub:{short}"),
        }
    }
}

impl E2eeSession for StubDaveSession {
    fn voice_room_id(&self) -> VoiceRoomId {
        self.room_id
    }

    fn verification_fingerprint(&self) -> String {
        self.fingerprint.clone()
    }

    fn encrypt_media_frame(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        Ok(plaintext.to_vec())
    }

    fn decrypt_media_frame(&self, _sender: UserId, ciphertext: &[u8]) -> Result<Vec<u8>> {
        Ok(ciphertext.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blake3_is_deterministic_and_valid() {
        let h1 = blake3_hash(b"kestrel-image-bytes").expect("hash");
        let h2 = blake3_hash(b"kestrel-image-bytes").expect("hash");
        assert_eq!(h1, h2);
        assert_eq!(h1.as_str().len(), 64);
    }
}
