use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::{AttachmentId, Blake3Hash, ChannelId, MessageId, ServerId, UserId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserPresence {
    Online,
    Idle,
    Dnd,
    Invisible,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: UserId,
    pub username: String,
    pub display_name: String,
    pub ed25519_pubkey_hex: String,
    pub avatar_hash: Option<Blake3Hash>,
    pub presence: UserPresence,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelKind {
    Text,
    VoiceStage,
    DirectMessage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
    pub id: ChannelId,
    pub server_id: Option<ServerId>,
    pub category: String,
    pub name: String,
    pub topic: String,
    pub kind: ChannelKind,
}

/// Optional encryption metadata for E2EE DM attachments.
/// The server stores opaque ciphertext bytes; this metadata travels inside
/// the MLS-encrypted message payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedBlobMeta {
    pub algorithm: String,
    pub key_b64: String,
    pub nonce_b64: String,
    pub plaintext_hash: Blake3Hash,
}

/// Lightweight attachment metadata stored in SQLite; raw bytes live in `BlobStore`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentMeta {
    pub id: AttachmentId,
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: u64,
    pub blob_hash: Blake3Hash,
    pub thumb_hash: Option<Blake3Hash>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub blurhash: Option<String>,
    pub e2ee: Option<EncryptedBlobMeta>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReactionGroup {
    pub emoji: String,
    pub users: Vec<UserId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadSummary {
    pub title: String,
    pub reply_count: u32,
    pub last_reply_at: Option<DateTime<Utc>>,
    pub last_reply_author: Option<UserId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub channel_id: ChannelId,
    pub author_id: UserId,
    /// When set, this message is a reply inside the parent message's thread.
    pub parent_message_id: Option<MessageId>,
    pub reply_to_id: Option<MessageId>,
    pub body: String,
    pub attachments: Vec<AttachmentMeta>,
    pub reactions: Vec<ReactionGroup>,
    pub pinned: bool,
    pub created_at: DateTime<Utc>,
    pub edited_at: Option<DateTime<Utc>>,
    pub thread: Option<ThreadSummary>,
}

/// Server role permission bitflags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PermissionFlags(pub u64);

impl PermissionFlags {
    pub const SEND_MESSAGES: u64 = 1 << 0;
    pub const UPLOAD_ATTACHMENTS: u64 = 1 << 1;
    pub const JOIN_VOICE: u64 = 1 << 2;
    pub const SHARE_SCREEN: u64 = 1 << 3;
    pub const CREATE_GUEST_VOICE_LINK: u64 = 1 << 4;
    pub const MANAGE_MESSAGES: u64 = 1 << 5;
    pub const KICK_MEMBERS: u64 = 1 << 6;
    pub const BAN_MEMBERS: u64 = 1 << 7;
    pub const ADMINISTRATOR: u64 = 1 << 63;

    #[must_use]
    pub const fn member_default() -> Self {
        Self(Self::SEND_MESSAGES | Self::UPLOAD_ATTACHMENTS | Self::JOIN_VOICE | Self::SHARE_SCREEN)
    }

    #[must_use]
    pub const fn has(self, flag: u64) -> bool {
        (self.0 & Self::ADMINISTRATOR) != 0 || (self.0 & flag) == flag
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_implies_all_permissions() {
        let admin = PermissionFlags(PermissionFlags::ADMINISTRATOR);
        assert!(admin.has(PermissionFlags::BAN_MEMBERS));
        assert!(admin.has(PermissionFlags::SHARE_SCREEN));

        let member = PermissionFlags::member_default();
        assert!(member.has(PermissionFlags::SEND_MESSAGES));
        assert!(!member.has(PermissionFlags::BAN_MEMBERS));
    }
}
