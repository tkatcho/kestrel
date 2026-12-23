use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::{ChannelId, MessageId, StreamId, UserId, VoiceRoomId};
use crate::messages::{AttachmentMeta, Message};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CodecKind {
    Av1,
    Hevc,
    H264,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioRoute {
    #[default]
    AppOnly,
    SystemLoopback,
    Muted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamDescriptor {
    pub stream_id: StreamId,
    pub voice_room_id: VoiceRoomId,
    pub owner_id: UserId,
    pub label: String,
    pub app_name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u16,
    pub codec: CodecKind,
    pub hardware_encoded: bool,
    pub audio_route: AudioRoute,
}

/// Short-lived signed token allowing accountless browser guests to join a voice channel
/// over WebTransport + WebCodecs + DAVE E2EE.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestVoiceToken {
    pub voice_room_id: VoiceRoomId,
    pub guest_display_name: String,
    pub expires_at: DateTime<Utc>,
    pub signature_hex: String,
}

/// Persisted per-user stream audio preference (remembered across streams & sessions).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserStreamAudioPref {
    pub target_user_id: UserId,
    /// `0..=200` (100 = unity gain).
    pub volume_percent: u16,
    pub muted: bool,
}

/// Client -> Server QUIC control stream frames.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientFrame {
    Authenticate {
        user_id: UserId,
        ed25519_pubkey_hex: String,
        signature_hex: String,
    },
    SendMessage {
        channel_id: ChannelId,
        parent_message_id: Option<MessageId>,
        reply_to_id: Option<MessageId>,
        body: String,
        attachments: Vec<AttachmentMeta>,
    },
    ToggleReaction {
        message_id: MessageId,
        emoji: String,
    },
    JoinVoice {
        voice_room_id: VoiceRoomId,
        muted: bool,
        deafened: bool,
    },
    LeaveVoice,
    PublishStream {
        descriptor: StreamDescriptor,
    },
    StopStream {
        stream_id: StreamId,
    },
    SubscribeStream {
        stream_id: StreamId,
    },
    UnsubscribeStream {
        stream_id: StreamId,
    },
    /// Opaque MLS / DAVE group E2EE handshake payload.
    DaveEnvelope {
        voice_room_id: VoiceRoomId,
        payload_b64: String,
    },
}

/// Server -> Client QUIC control stream frames.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerFrame {
    Authenticated {
        server_name: String,
        protocol_version: u16,
    },
    MessageCreated {
        message: Message,
    },
    ReactionUpdated {
        message_id: MessageId,
        user_id: UserId,
        emoji: String,
        added: bool,
    },
    VoiceStateUpdated {
        voice_room_id: VoiceRoomId,
        participants: Vec<UserId>,
        active_streams: Vec<StreamDescriptor>,
    },
    DaveEnvelope {
        voice_room_id: VoiceRoomId,
        sender_id: UserId,
        payload_b64: String,
    },
    Error {
        code: String,
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_frame_json_roundtrip() {
        let frame = ClientFrame::SendMessage {
            channel_id: ChannelId::new(),
            parent_message_id: None,
            reply_to_id: None,
            body: "hello kestrel".to_string(),
            attachments: vec![],
        };
        let encoded = serde_json::to_string(&frame).expect("serialize");
        let decoded: ClientFrame = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(frame, decoded);
    }
}
