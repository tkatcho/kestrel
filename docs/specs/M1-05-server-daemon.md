# M1-05: Single-Binary `kestrel-server` Daemon (Auth, Chat Broadcast & Blob Streams)

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-server`
- **Depends On:** `M1-01`, `M1-02`, `M1-03`, `M1-04`
- **Unblocks:** `M1-09`
- **Branch Name:** `feat/m1-05-server-daemon`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-server/**`
- `docs/TASKS.md` (status update only)
- `docs/CRATE_NOTES.md` (optional)

## Goal
Wire `SqliteStore`, `FsBlobStore` + `MediaIngestService`, `kestrel-crypto` Ed25519 challenge-response auth, and `QuicServer` into a runnable, self-hostable `kestrel-server` library + CLI binary (`kestrel-server --bind 0.0.0.0:7400 --data-dir ./data`).

## Requirements
1. **Reusable Embedded Server Handle (`src/daemon.rs`):**
   - `KestrelServer::start(config: ServerConfig) -> Result<RunningServer>`
   - Exposes `local_addr() -> SocketAddr`, `tls_cert_fingerprint()`, and `shutdown().await` so both `main.rs` and `M1-09` integration tests can boot and cleanly shut down real servers on `127.0.0.1:0`.
   - Automatically creates `data_dir`, persists/loads a generated self-signed TLS cert (`data_dir/server-cert.der` + `server-key.der`), initializes SQLite WAL + FTS5, and boots `FsBlobStore`.
2. **Per-Connection Auth & Session Hub (`src/hub.rs`):**
   - Enforce Ed25519 challenge-response handshake (`Hello` -> `AuthChallenge` -> `Authenticate` -> `Authenticated`) BEFORE accepting any chat, reaction, or blob frame.
   - Reject unauthenticated frames with `ServerFrame::Error { code: "unauthenticated", .. }`.
   - Track active authenticated sessions in a lock-safe `SessionHub` (`tokio::sync::broadcast` or per-session bounded `mpsc` channels so a slow client never stalls other clients).
3. **Control Frame Handlers:**
   - `ListChannels`, `CreateChannel`, `FetchHistory`, `FetchThread`, `SendMessage` (broadcasts `MessageCreated` to all connected sessions), `EditMessage` (author-only check + broadcasts `MessageUpdated`), `DeleteMessage` (author/admin check + broadcasts `MessageDeleted`), `SetMessagePinned`, `ToggleReaction` (broadcasts `ReactionUpdated`), `SearchMessages`.
4. **Blob Upload / Download Streams:**
   - Accept auxiliary bidirectional QUIC streams on authenticated connections to handle `BlobUploadHeader` (delegates to `MediaIngestService`) and `BlobDownloadRequest` (streams bytes from `FsBlobStore`).
5. **CLI (`src/main.rs`):**
   - Parse `--bind`, `--data-dir`, `--server-name` (via `clap` or lightweight arg parser) and handle Ctrl+C graceful shutdown cleanly.

## Required Tests
- [ ] Unauthenticated client sending `SendMessage` receives `ServerFrame::Error` and message is NOT persisted.
- [ ] Invalid Ed25519 signature is rejected; valid signature returns `ServerFrame::Authenticated` with default channels.
- [ ] Two connected clients: Client A sends a message -> Client B receives `MessageCreated`; Client B reacts -> Client A receives `ReactionUpdated`.
- [ ] Graceful shutdown flushes cleanly and does not hang.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
