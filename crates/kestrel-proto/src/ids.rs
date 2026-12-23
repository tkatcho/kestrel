use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use crate::error::{ProtoError, Result};

macro_rules! define_uuid_id {
    ($name:ident) => {
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            /// Generates a time-sortable UUIDv7 identifier.
            #[must_use]
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

define_uuid_id!(UserId);
define_uuid_id!(ServerId);
define_uuid_id!(ChannelId);
define_uuid_id!(VoiceRoomId);
define_uuid_id!(MessageId);
define_uuid_id!(AttachmentId);
define_uuid_id!(StreamId);

/// Lowercase 64-character hex BLAKE3 digest used as the content-addressed blob key.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Blake3Hash(String);

impl Blake3Hash {
    pub fn from_hex(hex: impl Into<String>) -> Result<Self> {
        let hex = hex.into().to_ascii_lowercase();
        if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ProtoError::InvalidHash(hex));
        }
        Ok(Self(hex))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Two-level directory shard prefix (`ab/cd/<full_hash>`) for `FsBlobStore`.
    #[must_use]
    pub fn shard_segments(&self) -> (&str, &str, &str) {
        (&self.0[0..2], &self.0[2..4], &self.0)
    }
}

impl fmt::Display for Blake3Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blake3_hash_validates_and_shards() {
        let raw = "a".repeat(64);
        let hash = Blake3Hash::from_hex(raw).expect("valid 64-char hex");
        assert_eq!(hash.shard_segments().0, "aa");
        assert_eq!(hash.shard_segments().1, "aa");
        assert!(Blake3Hash::from_hex("short").is_err());
    }
}
