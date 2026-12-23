# M1-00: Freeze M1 Wire Protocol, Auth Handshake, Storage & Channel Traits

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-proto`
- **Depends On:** None (**MUST land first before M1 Wave 1 fans out**)
- **Unblocks:** `M1-01`, `M1-02`, `M1-03`, `M1-04`, `M1-06`, `M1-07`
- **Branch Name:** `feat/m1-00-proto-contract`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-proto/**`
- `docs/TASKS.md` (status update only)
- `docs/CRATE_NOTES.md` (optional)
- Note: If adding any tiny stub method to `InMemoryClientTransport` or existing tests breaks workspace compilation, keep changes strictly minimal and note them in PR summary.

## Goal
Freeze the complete Milestone 1 contract inside `crates/kestrel-proto` so all parallel agents (`kestrel-crypto`, `kestrel-server`, `kestrel-transport`, `kestrel-client-core`, `kestrel-ui`) can implement M1 concurrently against identical Rust types with zero merge conflicts.

## Requirements

1. **Ed25519 Challenge-Response Auth Frames (`src/wire.rs`):**
   - Support a clean two-step handshake:
     - `ClientFrame::Hello { username: String, display_name: String, ed25519_pubkey_hex: String }`
     - `ServerFrame::AuthChallenge { nonce_b64: String, server_name: String, protocol_version: u16 }`
     - Existing `ClientFrame::Authenticate { user_id: UserId, ed25519_pubkey_hex: String, signature_hex: String }` (or sign the challenge nonce + pubkey; document the exact canonical bytes to sign in a `pub const AUTH_DOMAIN_SEPARATOR: &[u8] = b"kestrel-auth-v1:";` helper function in `kestrel-proto` so client & server agree byte-for-byte!).
     - Extend `ServerFrame::Authenticated` to include `user: UserProfile` and `channels: Vec<Channel>` so the client can render immediately on connect.
2. **M1 Chat, Thread, Search, Pin & Channel Frames (`src/wire.rs`):**
   - `ClientFrame`:
     - `ListChannels`
     - `CreateChannel { category: String, name: String, topic: String, kind: ChannelKind }`
     - `FetchHistory { channel_id: ChannelId, before: Option<MessageId>, limit: u16 }`
     - `FetchThread { parent_message_id: MessageId }`
     - `EditMessage { message_id: MessageId, body: String }`
     - `DeleteMessage { message_id: MessageId }`
     - `SetMessagePinned { message_id: MessageId, pinned: bool }`
     - `SearchMessages { channel_id: Option<ChannelId>, query: String, limit: u16 }`
   - `ServerFrame`:
     - `ChannelList { channels: Vec<Channel> }`
     - `ChannelCreated { channel: Channel }`
     - `HistoryBatch { channel_id: ChannelId, messages: Vec<Message>, has_more: bool }`
     - `ThreadBatch { parent_message_id: MessageId, replies: Vec<Message> }`
     - `MessageUpdated { message: Message }`
     - `MessageDeleted { channel_id: ChannelId, message_id: MessageId }`
     - `SearchResults { query: String, messages: Vec<Message> }`
3. **Blob Upload / Download Protocol Types (`src/wire.rs`):**
   - Add lightweight request/response structs (`BlobUploadHeader`, `BlobUploadResponse`, `BlobDownloadRequest`) used on dedicated QUIC bidirectional blob streams so large images never block JSON control frames.
4. **Extended Storage & Auth Traits (`src/traits.rs`):**
   - Keep `BlobStore` and `ControlTransport` backwards-compatible.
   - Extend `MessageStore` with M1 methods needed by `kestrel-server`:
     - `list_channels`, `create_channel`
     - `list_channel_messages` (with optional `before: Option<MessageId>` cursor)
     - `list_thread_replies`
     - `edit_message`, `soft_delete_message`, `set_message_pinned`
     - `toggle_reaction` -> returns `bool` (added vs removed)
     - `search_messages` (FTS5 query)
   - Add `AuthStore` trait (`upsert_user_by_pubkey`, `get_user_by_id`, `get_user_by_pubkey`, `list_users`).
5. **SQLite FTS5 Sync Triggers (`src/storage.rs`):**
   - Verify `SERVER_SCHEMA_SQL` includes SQLite triggers (`messages_ai`, `messages_ad`, `messages_au`) keeping `messages_fts` automatically synchronized with `messages` inserts, edits, and soft deletes.
   - Add `cached_messages` table to `CLIENT_SCHEMA_SQL` so `kestrel-client-core` can provide 0 ms cold-start rendering.

## Required Tests
- [ ] JSON round-trip unit tests for every new `ClientFrame`, `ServerFrame`, and blob header struct.
- [ ] Canonical auth challenge bytes builder unit test (deterministic byte output).
- [ ] Permission & ID unit tests continue passing.
- [ ] All 7 workspace crates compile and pass `cargo test --workspace`.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
