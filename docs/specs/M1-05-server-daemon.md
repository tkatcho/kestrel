# M1-05: Single-Binary `kestrel-server` Daemon (Auth, Chat Broadcast & Blob Streams)

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-server`
- **Depends On:** `M1-01`, `M1-02`, `M1-03`, `M1-04`
- **Unblocks:** `M1-09`
- **Branch Name:** `feat/m1-05-server-daemon`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-server/**`
- `docs/CRATE_NOTES.md` (optional — append only)
- *(Do NOT edit `docs/TASKS.md` in feature branches; the merger updates `docs/TASKS.md` on `main` after merge.)*

## Goal
Wire `SqliteStore`, `FsBlobStore` + `MediaIngestService`, `kestrel-crypto` Ed25519 challenge-response auth, and `QuicServer` into a runnable, self-hostable `kestrel-server` library + CLI binary (`kestrel-server --bind 0.0.0.0:7400 --data-dir ./data [--join-code <secret>]`).

## Requirements
1. **Reusable Embedded Server Handle (`src/daemon.rs`):**
   - `KestrelServer::start(config: ServerConfig) -> Result<RunningServer>`
   - Support optional `join_code: Option<String>` in `ServerConfig` so self-hosted friend servers can reject unknown Internet scanners at `Hello` before issuing a challenge or registering a user.
   - Exposes `local_addr() -> SocketAddr`, `tls_cert_fingerprint()`, and `shutdown().await` so both `main.rs` and `M1-09` integration tests can boot and cleanly shut down real servers on `127.0.0.1:0`.
   - Automatically creates `data_dir`, persists/loads a generated self-signed TLS cert (`data_dir/server-cert.der` + `server-key.der`), initializes SQLite WAL + FTS5, and boots `FsBlobStore`.
2. **Per-Connection Auth & Session Hub (`src/hub.rs`):**
   - Enforce Ed25519 challenge-response handshake (`Hello` [checking `join_code` if configured] -> `AuthChallenge` [single-use connection-bound nonce] -> `Authenticate` -> `Authenticated { server_name, protocol_version, user, channels, users }`) BEFORE accepting any chat, reaction, or blob frame.
   - Broadcast `ServerFrame::UserUpdated { user }` to all other connected sessions when a new user registers or updates their profile.
   - Reject unauthenticated frames with `ServerFrame::Error { code: "unauthenticated", .. }` and invalid join codes with `ServerFrame::Error { code: "invalid_join_code", .. }`.
   - Track active authenticated sessions in a lock-safe `SessionHub` (`tokio::sync::broadcast` or per-session bounded `mpsc` channels so a slow client never stalls other clients).
3. **Control Frame Handlers & RBAC:**
   - `ListChannels`, `CreateChannel` (requires `PermissionFlags::ADMINISTRATOR`), `FetchHistory`, `FetchThread`, `SendMessage` (requires `SEND_MESSAGES`; broadcasts `MessageCreated` to all connected sessions), `EditMessage` (author-only check + broadcasts `MessageUpdated`), `DeleteMessage` (author OR `MANAGE_MESSAGES`/`ADMINISTRATOR` check + broadcasts `MessageDeleted`), `SetMessagePinned` (requires `MANAGE_MESSAGES` or `ADMINISTRATOR`), `ToggleReaction` (broadcasts `ReactionUpdated`), `SearchMessages`.
4. **Blob Upload / Download Streams:**
   - Accept auxiliary bidirectional QUIC streams on authenticated connections to handle `BlobUploadHeader` (requires `UPLOAD_ATTACHMENTS`; delegates to `MediaIngestService`) and `BlobDownloadRequest` (streams bytes from `FsBlobStore`).
5. **CLI (`src/main.rs`):**
   - Parse `--bind`, `--data-dir`, `--server-name`, `--join-code` (via `clap` or lightweight arg parser) and handle Ctrl+C graceful shutdown cleanly.

## Required Tests
- [ ] Unauthenticated client sending `SendMessage` receives `ServerFrame::Error` and message is NOT persisted.
- [ ] Configured `--join-code`: wrong/missing `join_code` is rejected; matching `join_code` proceeds to `AuthChallenge`.
- [ ] Invalid Ed25519 signature is rejected; valid signature returns `ServerFrame::Authenticated` with default channels and `users` list (first user gets `ADMINISTRATOR`).
- [ ] Two connected clients: Client A sends a message -> Client B receives `MessageCreated`; Client B reacts -> Client A receives `ReactionUpdated`; non-admin Client B cannot delete Client A's message.
- [ ] Graceful shutdown flushes cleanly and does not hang.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
