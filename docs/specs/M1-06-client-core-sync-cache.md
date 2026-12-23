# M1-06: Headless `ClientController` & Local `client.sqlite` Persistence

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-client-core`
- **Depends On:** `M1-00`, `M1-01`, `M1-04`
- **Unblocks:** `M1-08`, `M1-09`
- **Branch Name:** `feat/m1-06-client-core-sync-cache`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-client-core/**`
- `docs/TASKS.md` (status update only)
- `docs/CRATE_NOTES.md` (optional)

## Goal
Turn `kestrel-client-core` into a complete, 100% GPUI-free headless client engine with local `client.sqlite` persistence, Ed25519 authentication, real-time server sync, and clean reactive snapshots for `kestrel-ui`.

## Requirements
1. **Local SQLite Cache (`src/local_db.rs`):**
   - Uses `rusqlite` (`bundled`) executed strictly via `tokio::task::spawn_blocking`.
   - Applies `CLIENT_SCHEMA_SQL` from `kestrel_proto::storage` on startup.
   - Persists & reloads across client restarts:
     - `stream_user_prefs` (per-user stream volume `0..=200` + mute)
     - `channel_read_state` (`last_read_msg`, `unread_count`, `favorited`)
     - `drafts` (per-channel unsent message draft)
     - `cached_messages` (recent channel messages for 0 ms cold start)
2. **Identity & KeyStore Abstraction (`src/keystore.rs`):**
   - Define `KeyStore` trait (`load_or_create_identity() -> Result<IdentityKeypair>`).
   - Provide `InMemoryKeyStore` (for headless tests) and `FileKeyStore` (restricted permissions fallback) + Windows Credential Manager hook behind `#[cfg(target_os = "windows")]` (keep Linux CI green!).
3. **Headless `ClientController` (`src/controller.rs`):**
   - Drives any `T: ControlTransport` (works identically with `InMemoryClientTransport` and `QuicClientTransport`).
   - Performs Ed25519 challenge-response auth (`Hello` -> sign `AuthChallenge` -> `Authenticate`).
   - Background receive task applies incoming `ServerFrame`s to `ClientStore`:
     - Appends `MessageCreated` to the right channel or thread map, updates unread counter if channel is not active, updates `ThreadSummary` on parent message when a thread reply arrives.
     - Applies `MessageUpdated`, `MessageDeleted`, `ReactionUpdated`, `ChannelList`, `HistoryBatch`, `ThreadBatch`, `SearchResults`.
   - Emits state change notifications via `tokio::sync::watch` or `broadcast` so `kestrel-ui` can re-render efficiently without polling.
   - Exposes high-level async commands: `send_message`, `reply_in_thread`, `toggle_reaction`, `fetch_history`, `fetch_thread`, `search_messages`, `mark_channel_read`, `set_user_stream_audio` (persisted immediately to `client.sqlite`).
4. **Preserve Existing `ClientStore` Behavior:** Keep all existing `ClientStore` dual-thread and multi-stream APIs + tests passing.

## Required Tests
- [ ] `local_db` persistence test: per-user stream volume/mute, unread counts, favorites, drafts, and cached messages survive close + reopen.
- [ ] Headless `ClientController` + `InMemoryClientTransport` test: full auth handshake, sending/receiving messages, thread reply updating parent `ThreadSummary` + inline/drawer views, reactions, unread badge increment & `mark_channel_read` reset.
- [ ] Reconnect/offline tolerance test: transport drop sets connection status cleanly without panicking.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
