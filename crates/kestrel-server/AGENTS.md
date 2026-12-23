# crates/kestrel-server — Self-Hosted Single-Binary Server Rules

`kestrel-server` is a single self-hosted binary (`SQLite WAL + FTS5` + content-addressed `FsBlobStore` + QUIC control/media server).

## Hard Rules
1. **Never block Tokio worker threads:** All `rusqlite` calls, BLAKE3 hashing, image decoding, WebP thumbnail generation, and blurhash computation MUST run inside `tokio::task::spawn_blocking` (or a dedicated DB worker channel).
2. **Never store raw image/file bytes in SQLite:** Always store bytes via `BlobStore` (`FsBlobStore`) and store only metadata + `Blake3Hash` in SQLite.
3. **Always apply `SERVER_PRAGMAS_SQL` + `SERVER_SCHEMA_SQL`** from `kestrel_proto::storage` on database startup (`journal_mode = WAL`, `foreign_keys = ON`, `busy_timeout = 5000`).
4. **Enforce auth & RBAC on every handler:** Reject unauthenticated sessions before accepting `SendMessage`, `ToggleReaction`, blob upload, or voice join frames; check `PermissionFlags` cleanly.
5. **Single-binary zero-config ergonomics:** Booting `kestrel-server --bind 127.0.0.1:0 --data-dir <tmp>` must automatically create directories, initialize SQLite, generate a self-signed dev TLS cert if none is provided, and seed a default `#general` channel if empty.
6. **Headless tests required:** Test persistence across server restarts using temp directories (`std::env::temp_dir()`) and clean up temp dirs after tests.
