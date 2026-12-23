# Kestrel Architecture

Kestrel is an open-source, self-hostable, native Rust (GPUI, non-Electron) Discord/Fluxer alternative built for Windows first (with clean cross-platform abstractions for Linux/macOS), mandatory end-to-end encrypted calls, and ultra-low-latency multi-stream GPU screen sharing.

---

## 1. Storage Architecture: How Messages & Images Are Stored

### Server-Side Messages & Metadata — SQLite (WAL Mode + FTS5)
- Single embedded database file per self-hosted server (`./data/kestrel.sqlite`).
- Configured at startup with:
  - `PRAGMA journal_mode = WAL;` (concurrent reads during writes, zero external Postgres dependency)
  - `PRAGMA synchronous = NORMAL;`
  - `PRAGMA foreign_keys = ON;`
- **Tables** (canonical SQL in `crates/kestrel-proto/src/storage.rs`):
  - `users`, `servers`, `channels`, `roles`, `channel_overrides`
  - `messages` (time-sortable UUIDv7 IDs, `parent_message_id` for threads, `reply_to_id`, `pinned`, `edited_at`, `deleted_at`)
  - `messages_fts` (SQLite FTS5 virtual table for instant channel & server search)
  - `reactions` (`message_id`, `user_id`, `emoji`)
  - `attachments` (lightweight metadata referencing blobs by BLAKE3 hash — **never raw image bytes in SQLite**)
  - `guest_voice_tokens` (short-lived signed invite tokens for accountless voice guests)
  - `mls_key_packages` (DAVE / MLS E2EE group key exchange material)

### Server-Side Images, Videos & Files — Content-Addressed Blob Store
Raw media files are **never** stored as `BLOB` columns inside SQLite. Instead, `kestrel-server` uses a content-addressed blob store implementing `kestrel_proto::traits::BlobStore`:

- **Layout on disk (default `FsBlobStore`):**
  ```text
  ./data/blobs/<blake3[0..2]>/<blake3[2..4]>/<full_blake3_hex>
  ```
- **Why this design works so well:**
  1. **Automatic deduplication:** Posting the same image or sticker twice stores 1 copy on disk.
  2. **Immutable caching & zero-copy streaming:** Every blob hash is immutable (`Cache-Control: public, max-age=31536000, immutable`), streamed over QUIC/HTTP without bloating RAM or locking SQLite.
  3. **Fast previews:** On upload (for unencrypted public channel images), server generates a tiny `blurhash` + WebP thumbnail blob (`thumb_hash`) and stores `width`/`height` in SQLite so the GPUI chat feed never jumps layout while loading images.
  4. **E2EE DM attachments:** For end-to-end encrypted DMs, the client encrypts the file locally with a fresh random `ChaCha20-Poly1305` key before uploading. The server stores only opaque ciphertext under its BLAKE3 hash; the decryption key + nonce + hash travel inside the MLS-encrypted DM message payload.
  5. **S3 / R2 upgrade path:** Because `BlobStore` is a trait in `kestrel-proto`, larger self-hosted communities can swap `FsBlobStore` for an S3-compatible backend without touching chat or UI code.

### Client-Side Local Storage (`./client.sqlite` + LRU Media Cache)
- Local SQLite stores:
  - Recent channel messages for instant 0 ms cold-start rendering
  - **Persisted per-user stream volume (`0–200%`) and mute state** (remembered across streams and sessions)
  - Unread message cursors, pinned rail favorites, and message drafts
  - MLS/DAVE group state (`openmls` storage provider)
- Ed25519 identity private keys are stored in the Windows Credential Manager (OS keychain), never plaintext config.
- Decoded avatars and image thumbnails live in a bounded LRU disk cache (`./cache/media/`, e.g., 512 MB cap).

---

## 2. Transport & Media Topology (Hybrid QUIC Relay + Optional P2P DMs)

| Traffic Type | Protocol & Crates | Why |
|---|---|---|
| **Server chat & signaling** | `quinn` (QUIC bidirectional streams) | 0-RTT reconnects, zero TCP head-of-line blocking, built-in TLS 1.3 |
| **Server voice & multi-stream video** | `quinn` + `moq-net` / `moq-transport` (Media-over-QUIC) | Streamer uploads **once**; server fans out encrypted frames to N viewers on **isolated per-stream QUIC tracks** so 3 simultaneous 1440p60 streams never choke voice or each other |
| **Browser Guest Voice access** | WebTransport over HTTP/3 + WebCodecs | Accountless voice guests join directly from a modern browser without installing the desktop app |
| **1-on-1 DMs / trusted friend calls** | Optional direct P2P via `iroh` (built on `quinn`) | Zero server bandwidth for trusted 1-on-1 calls, with automatic relay fallback and an IP-privacy toggle |

---

## 3. Mandatory End-to-End Encryption (DAVE / MLS)

- Uses **`davey`** (pure-Rust implementation of Discord's open DAVE protocol on top of **`openmls`** / RFC 9420).
- All voice channels, video streams, DMs, and group DMs are E2EE with **no unencrypted fallback**.
- The media relay/SFU forwards opaque encrypted frames and **cannot** decrypt audio or video; users can verify call safety numbers in the UI.

---

## 4. Windows-First Media Pipeline (`crates/kestrel-media`)

### Video Capture & Hardware Codecs
1. **Capture (Windows):** DXGI Desktop Duplication / Windows Graphics Capture (WGC) with per-window or full-display selection.
2. **Hardware Encode/Decode First:** NVENC (NVIDIA), AMF (AMD), QuickSync (Intel) preferring **AV1 -> HEVC -> H.264**.
3. **Automatic Software Fallback & Negotiation:** If sender or viewer lacks hardware support for AV1/HEVC, `CodecNegotiator` automatically negotiates a codec every viewer can decode smoothly (`openh264` / `rav1e` / `dav1d` fallback).
4. **Low-Overhead Display:** Probe GPUI `RenderImage` upload throughput vs shared Direct3D 11/12 GPU surface interop (or native child `HWND` swapchain) in M3 so CPU usage stays minimal even with 3 simultaneous streams.

### Voice & Stream Audio Pipeline
- **Capture / Playback (Windows):** WASAPI low-latency shared/exclusive mode + per-application audio loopback capture (so screen shares capture only the game/app audio, not everyone's voices).
- **DSP:** Acoustic Echo Cancellation (AEC), DeepFilterNet / `nnnoiseless` noise suppression, and per-user gain/mute persisted in `client.sqlite`.
- **Packet Loss Resilience:** Opus with **In-Band FEC + PLC / DRED** + adaptive jitter buffer so dropped packets smoothly reconstruct missing speech.
