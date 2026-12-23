use async_trait::async_trait;
use bytes::Bytes;

use crate::error::Result;
use crate::ids::{Blake3Hash, ChannelId, MessageId, StreamId, UserId, VoiceRoomId};
use crate::messages::Message;
use crate::wire::{ClientFrame, CodecKind, ServerFrame};

/// Content-addressed immutable blob storage (default: local disk `FsBlobStore`,
/// swappable to S3/R2 for larger self-hosted servers).
#[async_trait]
pub trait BlobStore: Send + Sync {
    async fn put(&self, data: Bytes) -> Result<Blake3Hash>;
    async fn get(&self, hash: &Blake3Hash) -> Result<Bytes>;
    async fn exists(&self, hash: &Blake3Hash) -> Result<bool>;
    async fn delete(&self, hash: &Blake3Hash) -> Result<()>;
}

/// Server-side message and thread persistence (default: SQLite WAL + FTS5).
#[async_trait]
pub trait MessageStore: Send + Sync {
    async fn insert_message(&self, msg: &Message) -> Result<()>;
    async fn list_channel_messages(
        &self,
        channel_id: ChannelId,
        limit: usize,
    ) -> Result<Vec<Message>>;
    async fn list_thread_replies(&self, parent_id: MessageId) -> Result<Vec<Message>>;
}

/// Mandatory DAVE / MLS end-to-end encryption session boundary (`davey` + `openmls`).
pub trait E2eeSession: Send + Sync {
    fn voice_room_id(&self) -> VoiceRoomId;
    /// Safety number fingerprint users compare out-of-band to verify E2EE.
    fn verification_fingerprint(&self) -> String;
    fn encrypt_media_frame(&self, plaintext: &[u8]) -> Result<Vec<u8>>;
    fn decrypt_media_frame(&self, sender: UserId, ciphertext: &[u8]) -> Result<Vec<u8>>;
}

/// Abstract QUIC / MoQ transport boundary so `kestrel-client-core` can be tested
/// headlessly against `InMemoryTransport` without opening OS sockets.
#[async_trait]
pub trait ControlTransport: Send + Sync {
    async fn send(&self, frame: ClientFrame) -> Result<()>;
    async fn recv(&self) -> Result<ServerFrame>;
}

/// Isolated per-stream media track publisher/subscriber (`moq-net`/`moq-transport` over `quinn`).
#[async_trait]
pub trait MediaTrackTransport: Send + Sync {
    async fn publish_frame(&self, stream_id: StreamId, pts_us: u64, payload: Bytes) -> Result<()>;
    async fn subscribe_stream(&self, stream_id: StreamId) -> Result<()>;
    async fn unsubscribe_stream(&self, stream_id: StreamId) -> Result<()>;
}

/// Hardware-first video encoder abstraction (Windows DXGI/NVENC/AMF/QSV + software fallback).
pub trait VideoEncoder: Send {
    fn codec(&self) -> CodecKind;
    fn is_hardware(&self) -> bool;
    fn encode_bgra(&mut self, bgra: &[u8], width: u32, height: u32, pts_us: u64)
    -> Result<Vec<u8>>;
}
