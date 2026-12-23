# M1-06: Headless `ClientController` & Local `client.sqlite` Persistence

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-client-core`
- **Depends On:** `M1-00`, `M1-01`, `M1-04`
- **Unblocks:** `M1-08`, `M1-09`
- **Branch Name:** `feat/m1-06-client-core-sync-cache`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-client-core/**`
- `docs/CRATE_NOTES.md` (optional — append only)
- *(Do NOT edit `docs/TASKS.md` in feature branches; the merger updates `docs/TASKS.md` on `main` after merge.)*

## Goal
Turn `kestrel-client-core` into a complete, 100% GPUI-free headless client engine with local `client.sqlite` persistence, bounded LRU media cache, Ed25519 authentication, real-time server sync, and clean reactive snapshots for `kestrel-ui`.

> **M1 Scope Note:** `ClientController` manages a single active server connection in M1 (multi-server multiplexing arrives after M1), while `local_friends` persists friend Ed25519 keys locally in `client.sqlite` ready for M2/M4 E2EE DMs.

## Requirements
1. **Local SQLite Cache (`src/local_db.rs`) & Bounded LRU Media Cache (`src/media_cache.rs`):**
   - Uses `rusqlite` (`bundled`) executed strictly via `tokio::task::spawn_blocking`.
   - Applies `CLIENT_SCHEMA_SQL` from `kestrel_proto::storage` on startup.
   - Persists & reloads across client restarts:
     - `stream_user_prefs` (per-user stream volume `0..=200` + mute)
     - `channel_read_state` (`last_read_msg`, `unread_count`, `favorited`)
     - `drafts` (per-channel unsent message draft)
     - `cached_messages` (recent channel messages for 0 ms cold start)
     - `local_friends` (locally saved friend Ed25519 public keys + display names)
   - Bounded disk LRU media cache (`./cache/media/`, configurable max bytes, e.g. 512 MiB default) keyed by `Blake3Hash` so avatars and thumbnails load once and evict oldest entries when over budget (using async/off-worker I/O).
2. **Identity & KeyStore Abstraction (`src/keystore.rs`):**
   - Define `KeyStore` trait (`load_or_create_identity() -> Result<IdentityKeypair>`).
   - Provide `InMemoryKeyStore` (for headless tests) and `FileKeyStore` (restricted permissions fallback) + Windows Credential Manager hook behind `#[cfg(target_os = "windows")]` (keep Linux CI green!).
3. **Headless `ClientController` (`src/controller.rs`):**
   - Drives any `T: ControlTransport` plus an optional/injected `B: BlobTransport` (works identically with `InMemoryClientTransport` + `InMemoryBlobTransport` in unit tests and `QuicClientTransport` in real E2E/UI runs).
   - Performs Ed25519 challenge-response auth (`Hello` [with optional `join_code`] -> sign `AuthChallenge` -> `Authenticate`), populating `ClientStore.users: HashMap<UserId, UserProfile>` and channels from `ServerFrame::Authenticated`.
   - Background receive task applies incoming `ServerFrame`s to `ClientStore`:
     - Appends `MessageCreated` to the right channel or thread map, updates unread counter if channel is not active, updates `ThreadSummary` on parent message when a thread reply arrives.
     - Applies `MessageUpdated`, `MessageDeleted`, `ReactionUpdated`, `ChannelList`, `ChannelCreated`, `HistoryBatch`, `ThreadBatch`, `SearchResults`, and `UserUpdated`.
   - Emits state change notifications via `tokio::sync::watch` or `broadcast` so `kestrel-ui` can re-render efficiently without polling.
   - Exposes high-level async commands: `send_message`, `reply_in_thread`, `toggle_reaction`, `fetch_history`, `fetch_thread`, `search_messages`, `upload_attachment`, `fetch_blob_cached` (checks LRU cache first, then `BlobTransport::download_blob`), `add_local_friend`, `mark_channel_read`, `set_user_stream_audio` (persisted immediately to `client.sqlite`).
4. **Preserve Existing `ClientStore` Behavior:** Keep all existing `ClientStore` dual-thread and multi-stream APIs + tests passing.

## Required Tests
- [ ] `local_db` persistence test: per-user stream volume/mute, unread counts, favorites, drafts, local friends, and cached messages survive close + reopen.
- [ ] `media_cache` test: caches blobs by `Blake3Hash`, returns cache hit without hitting transport, and evicts oldest entry when exceeding max byte budget.
- [ ] Headless `ClientController` + `InMemoryClientTransport` + `InMemoryBlobTransport` test: full auth handshake (including `users` directory + `UserUpdated`), sending/receiving messages, thread reply updating parent `ThreadSummary` + inline/drawer views, reactions, blob upload/cached download, unread badge increment & `mark_channel_read` reset.
- [ ] Reconnect/offline tolerance test: transport drop sets connection status cleanly without panicking.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
