# M1-04: Real `quinn` QUIC Control & Blob Transport

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-transport`
- **Depends On:** `M1-00`
- **Unblocks:** `M1-05`, `M1-06`
- **Branch Name:** `feat/m1-04-transport-quinn-quic`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-transport/**`
- `docs/CRATE_NOTES.md` (optional — append only)
- *(Do NOT edit `docs/TASKS.md` in feature branches; the merger updates `docs/TASKS.md` on `main` after merge.)*

## Goal
Implement real `quinn` QUIC server and client transports implementing `ControlTransport` (length-prefixed JSON frames over a bidirectional QUIC control stream) plus dedicated bidirectional blob streams for attachment upload/download, while keeping `InMemoryClientTransport` untouched and working.

## Requirements
1. **Framing Protocol (`src/framing.rs`):**
   - Length-prefixed binary framing: `u32` big-endian length + UTF-8 JSON payload.
   - Strict `MAX_CONTROL_FRAME_BYTES` cap (1 MiB) checked BEFORE allocating the receive buffer; return `ProtoError::PayloadTooLarge` if exceeded.
   - Clean EOF handling mapped to `ProtoError::Transport`.
2. **TLS Config & Dev Certificates (`src/tls.rs`):**
   - Provide `generate_self_signed_cert(sans: &[String])` via `rcgen` so self-hosted servers work out of the box with zero external OpenSSL setup.
   - Provide a client TLS config supporting:
     - Pinned server certificate fingerprint / DER (recommended default for self-hosted servers), AND
     - Explicit `TlsVerification::InsecureSkipVerifyDev` mode for local loopback tests/dev.
   - Ensure `rustls::crypto::ring::default_provider().install_default()` is initialized safely (`let _ = ...`).
3. **QUIC Server Listener (`src/quic_server.rs`):**
   - `QuicServer::bind(config: &QuicTransportConfig, tls: ServerTlsConfig) -> Result<Self>`
   - `local_addr(&self) -> Result<SocketAddr>` (essential for `127.0.0.1:0` ephemeral port tests!).
   - `accept(&self) -> Option<QuicIncomingConnection>` yielding typed control stream (`send_frame` / `recv_frame`) and ability to accept auxiliary bidirectional blob streams on the same QUIC connection.
4. **QUIC Client (`src/quic_client.rs`) & In-Memory Blob Stub:**
   - `QuicClientTransport::connect(addr: SocketAddr, server_name: &str, tls: ClientTlsMode) -> Result<Self>`
   - Implements `kestrel_proto::traits::ControlTransport` (`send(&self, ClientFrame)` / `recv(&self) -> ServerFrame`) cleanly with split send/recv mutexes so concurrent send and recv never deadlock!
   - Implements `kestrel_proto::traits::BlobTransport` (`upload_blob(header, data)` and `download_blob(hash)`) over fresh QUIC bidirectional streams on the same connection.
   - Provide `InMemoryBlobTransport` (simple `RwLock<HashMap<Blake3Hash, Bytes>>`) alongside `InMemoryClientTransport` so `M1-06` can unit-test blob upload/download and LRU caching without sockets.

## Required Tests
- [ ] Framing round-trip test + oversized frame (> 1 MiB) rejected before allocation.
- [ ] Real loopback QUIC test (`127.0.0.1:0`): server accepts client, exchanges `ClientFrame` and `ServerFrame` concurrently in both directions without deadlock.
- [ ] Real loopback QUIC blob stream test: uploads & downloads a 256 KiB binary payload intact alongside active control frames.
- [ ] Existing `in_memory_transport_delivers_frames` test still passes.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
