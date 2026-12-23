# M1-00: Freeze M1 Wire Protocol, Auth Handshake, Storage & Channel Traits

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-proto`
- **Depends On:** None (**MUST land first before M1 Wave 1 fans out**)
- **Unblocks:** `M1-01`, `M1-02`, `M1-03`, `M1-04`, `M1-06`, `M1-07`
- **Branch Name:** `feat/m1-00-proto-contract`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-proto/**`
- `docs/CRATE_NOTES.md` (optional)
- Note: If updating `ServerFrame::Authenticated` or `ClientFrame::Authenticate` breaks an existing test in `crates/kestrel-transport/src/lib.rs`, update ONLY that minimal test fixture and note it in the PR summary.
- Do NOT edit `docs/TASKS.md` in feature branches; the merger updates `docs/TASKS.md` on `main` after merge.

## Goal
Freeze the complete Milestone 1 contract inside `crates/kestrel-proto` so all parallel agents (`kestrel-crypto`, `kestrel-server`, `kestrel-transport`, `kestrel-client-core`, `kestrel-ui`) can implement M1 concurrently against identical Rust types with zero merge conflicts or mid-wave protocol drift.

## Requirements

1. **Ed25519 Challenge-Response Auth Frames & Server Gate (`src/wire.rs`):**
   - Support a clean two-step handshake with optional server join-code gating:
     - `ClientFrame::Hello { username: String, display_name: String, ed25519_pubkey_hex: String, join_code: Option<String> }`
     - `ServerFrame::AuthChallenge { nonce_b64: String, server_name: String, protocol_version: u16 }`
     - Update `ClientFrame::Authenticate` to `{ ed25519_pubkey_hex: String, signature_hex: String }` (drop `user_id` because first-time users do not have a server-assigned `UserId` until `upsert_user_by_pubkey` runs; the Ed25519 public key uniquely identifies the user).
     - Add `pub const AUTH_DOMAIN_SEPARATOR: &[u8] = b"kestrel-auth-v1:";` and a deterministic `pub fn auth_challenge_signing_bytes(server_name: &str, pubkey_hex: &str, nonce_b64: &str) -> Vec<u8>` helper in `kestrel-proto` so client and server sign/verify byte-for-byte identical payloads bound to server + pubkey + nonce.
     - Extend `ServerFrame::Authenticated` to include `server_name: String`, `protocol_version: u16`, `user: UserProfile`, `channels: Vec<Channel>`, and `users: Vec<UserProfile>` (user directory so clients can render author display names and avatars immediately on connect).
     - Add `ServerFrame::UserUpdated { user: UserProfile }` so connected clients learn about newly registered or updated users in real time.
2. **RBAC & Thread Metadata on Models (`src/messages.rs`):**
   - Add `pub permissions: PermissionFlags` (with `#[serde(default = "PermissionFlags::member_default")]`) to `UserProfile` so server and client agree on admin/member privileges.
   - Add optional `thread_title: Option<String>` to `ClientFrame::SendMessage` (for parent messages or first thread reply; if `None`, `SqliteStore` derives `ThreadSummary.title` from the first 60 chars of the parent message body).
3. **M1 Chat, Thread, Search, Pin & Channel Frames (`src/wire.rs`):**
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
4. **Blob Upload / Download Protocol Types & `BlobTransport` Trait (`src/wire.rs`, `src/traits.rs`):**
   - Add request/response structs `BlobUploadHeader`, `BlobUploadResponse`, and `BlobDownloadRequest` used on dedicated QUIC bidirectional blob streams so large images never block JSON control frames.
   - Add an async `BlobTransport: Send + Sync` trait to `src/traits.rs`:
     - `async fn upload_blob(&self, header: BlobUploadHeader, data: Bytes) -> Result<AttachmentMeta>;`
     - `async fn download_blob(&self, hash: &Blake3Hash) -> Result<Bytes>;`
     - This lets `QuicClientTransport` (`M1-04`), `ClientController` (`M1-06`), `kestrel-ui` (`M1-08`), and the E2E exit gate (`M1-09`) plug together cleanly and stay unit-testable with an in-memory stub.
5. **Extended Storage & Auth Traits (`src/traits.rs`):**
   - Keep `BlobStore` and `ControlTransport` backwards-compatible.
   - Extend `MessageStore` with M1 methods needed by `kestrel-server`:
     - `list_channels`, `create_channel`
     - `list_channel_messages` (with optional `before: Option<MessageId>` cursor)
     - `list_thread_replies`
     - `get_message` (for author/admin authorization checks on edit/delete/pin)
     - `edit_message`, `soft_delete_message`, `set_message_pinned`
     - `toggle_reaction` -> returns `bool` (added vs removed)
     - `search_messages` (FTS5 query)
   - Add `AuthStore` trait (`upsert_user_by_pubkey`, `get_user_by_id`, `get_user_by_pubkey`, `list_users`).
6. **SQLite Schema Extensions & FTS5 Sync Triggers (`src/storage.rs`):**
   - Add `permissions INTEGER NOT NULL DEFAULT 15` to `users` in `SERVER_SCHEMA_SQL` (first registered user gets `PermissionFlags::ADMINISTRATOR`, subsequent users get `member_default()`).
   - Add nullable `thread_title TEXT` column to `messages` in `SERVER_SCHEMA_SQL`.
   - Add SQLite triggers (`messages_ai`, `messages_ad`, `messages_au`) keeping external-content `messages_fts` (`content='messages', content_rowid='rowid'`) synchronized on insert, edit, hard delete, AND soft delete (`WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL` must issue the FTS5 `'delete'` command so soft-deleted messages never leak into search results or corrupt FTS5).
   - Add `cached_messages` and `local_friends` (`pubkey_hex TEXT PRIMARY KEY, display_name TEXT NOT NULL, note TEXT NOT NULL DEFAULT '', added_at TEXT NOT NULL`) tables to `CLIENT_SCHEMA_SQL` so `M1-06`/`M1-08` support 0 ms cold-start rendering and the local Add Friend contact book cleanly.

## Done Check & Empirical Proof
- [ ] JSON round-trip unit tests for every new/updated `ClientFrame`, `ServerFrame`, and blob header struct.
- [ ] Canonical auth challenge bytes builder unit test (verifies server name, pubkey, and nonce all change output deterministically).
- [ ] Permission & ID unit tests continue passing.
- [ ] All 7 workspace crates compile and pass `cargo test --workspace`.

## Stop Rules
- Zero runtime I/O crates (`tokio`, `rusqlite`, `quinn`, `gpui`) in `crates/kestrel-proto/Cargo.toml`.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
