# M1-03: Media Ingest Pipeline (WebP Thumbnails, Blurhash & Dimensions)

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-server`
- **Depends On:** `M1-00`
- **Unblocks:** `M1-05`
- **Branch Name:** `feat/m1-03-server-media-ingest`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-server/Cargo.toml`
- `crates/kestrel-server/src/media_ingest.rs` (new module)
- `crates/kestrel-server/src/lib.rs` (only add `pub mod media_ingest;`)
- `docs/CRATE_NOTES.md` (optional — append only)
- *(Do NOT edit `docs/TASKS.md` in feature branches; the merger updates `docs/TASKS.md` on `main` after merge.)*

> Note: Do NOT modify `sqlite_store.rs` or `main.rs`. Because `M1-02` and `M1-03` both touch `crates/kestrel-server/{Cargo.toml,src/lib.rs}`, run sequentially in Lane A or let the coordinator merge the 2-line export cleanly.

## Goal
Build the attachment ingestion service on top of `BlobStore` (`FsBlobStore`) that deduplicates uploaded files by BLAKE3 hash and—for unencrypted images—extracts `width`/`height`, generates a compact `blurhash`, and stores a downscaled WebP/PNG thumbnail blob off the Tokio worker threads.

## Requirements
1. **Service Struct (`MediaIngestService<B: BlobStore>`):**
   - `pub async fn ingest_upload(&self, filename: String, mime_type: String, data: Bytes, e2ee: Option<EncryptedBlobMeta>) -> Result<AttachmentMeta>`
2. **Storage & Deduplication:**
   - Always stores raw `data` via `self.blobs.put(data.clone()).await?` to obtain `blob_hash` (enforcing `FsBlobStore`'s max size cap).
   - If `e2ee.is_some()`, **DO NOT attempt to decode or thumbnail the bytes** (they are opaque ciphertext). Return `AttachmentMeta` with `thumb_hash: None, width: None, height: None, blurhash: None`.
3. **Unencrypted Image Processing (Off Tokio Workers):**
   - For `image/png`, `image/jpeg`, `image/webp`, `image/gif`:
     - Run image decoding, dimension extraction, aspect-preserving thumbnail resize (max 480px on longest edge), thumbnail encoding, and `blurhash` (4x3 components) inside `tokio::task::spawn_blocking`.
     - Guard against decompression bombs (reject dimensions exceeding a sane limit, e.g. `16384 x 16384`, returning `ProtoError::PayloadTooLarge` or `ProtoError::Media`).
     - Store the generated thumbnail in `self.blobs.put(...)` to obtain `thumb_hash`.
   - For non-image files (PDFs, text, archives) or corrupted image bytes: still succeed safely as a generic file attachment (`thumb_hash: None`, `blurhash: None`) or return a clear typed error if declared image is malformed (document choice in tests).
4. **Filename Sanitization:** Strip path traversal characters (`/`, `\`, `..`) from `filename` before returning `AttachmentMeta`.

## Required Tests
- [ ] Ingesting a valid programmatic PNG generates `blob_hash`, `thumb_hash`, exact `width`/`height`, and non-empty `blurhash`, and both blobs exist in `FsBlobStore`.
- [ ] Re-uploading identical image deduplicates to the exact same `blob_hash` and `thumb_hash`.
- [ ] Ingesting an E2EE attachment (`e2ee: Some(...)`) with random non-image bytes succeeds and leaves `thumb_hash`, `width`, `height`, `blurhash` as `None`.
- [ ] Filename path traversal (`../../evil.png`) is sanitized to `evil.png`.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
