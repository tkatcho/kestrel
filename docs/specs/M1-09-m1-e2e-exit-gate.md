# M1-09: Milestone 1 End-to-End Exit Gate (Real Server + 2 Clients over QUIC)

- **Milestone:** M1 (Usable Native Self-Hosted Chat) — **EXIT GATE**
- **Crate(s):** `crates/kestrel-server` (integration tests)
- **Depends On:** `M1-05`, `M1-06`
- **Unblocks:** Milestone 2 (`M2-00`)
- **Branch Name:** `feat/m1-09-m1-e2e-exit-gate`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-server/Cargo.toml` (dev-dependencies only, e.g., `kestrel-client-core`)
- `crates/kestrel-server/tests/m1_e2e.rs` (new integration test suite)
- `docs/CRATE_NOTES.md` (optional — append only)
- *(Do NOT edit `docs/TASKS.md` in feature branches; the merger updates `docs/TASKS.md` on `main` after merge.)*

## Goal
Prove Milestone 1 end-to-end in `cargo test --workspace` with zero mocks: boot a real `KestrelServer` on `127.0.0.1:0` with a temp data directory, connect two independent `ClientController` instances (Alice & Bob) over real `quinn` QUIC, exercise every M1 feature, restart the server, and verify full persistence.

## Requirements
Write `crates/kestrel-server/tests/m1_e2e.rs` proving all of the following in deterministic, non-flaky async tests (with timeouts on every recv so a broken handler fails fast instead of hanging CI):

1. **Auth, Join Code & Initial Sync:**
   - Boot `KestrelServer` in a fresh temp dir (`127.0.0.1:0`) with an optional `join_code` configured.
   - Verify a client with the wrong `join_code` is rejected cleanly before registration.
   - Connect Alice (first user -> `ADMINISTRATOR`) and Bob (`member_default()`) with distinct Ed25519 `IdentityKeypair`s and valid `join_code`.
   - Both receive `Authenticated` with the seeded `#general` channel and resolve each other's `UserProfile`s (`ClientStore.users` updated via `Authenticated` + `UserUpdated`).
2. **Real-Time Chat, Edits & Reactions:**
   - Alice sends `"hello kestrel"` in `#general` -> Bob receives it over QUIC in real time.
   - Bob adds a reaction `"🔥"` -> Alice observes the reaction count = 1; Bob toggles it off -> count = 0.
   - Alice edits her message -> Bob receives `MessageUpdated`.
3. **Dual-UX Thread Replies:**
   - Bob replies to Alice's message (`parent_message_id = Some(alice_msg.id)`).
   - Alice fetches thread replies and sees Bob's reply, and channel history shows `ThreadSummary.reply_count == 1` without duplicating the reply as a top-level message.
4. **Content-Addressed Image Upload + Deduplication + Download:**
   - Alice uploads a valid PNG attachment -> server returns `AttachmentMeta` with `blob_hash`, `thumb_hash`, `width`, `height`, `blurhash`.
   - Bob uploads the exact same PNG -> server returns identical `blob_hash` (deduplicated on disk).
   - Bob downloads both `blob_hash` and `thumb_hash` over QUIC and verifies exact BLAKE3 match.
5. **FTS5 Full-Text Search:**
   - Bob searches for the edited word -> returns Alice's edited message.
6. **Server Restart Persistence:**
   - Shut down `KestrelServer`, start a fresh `KestrelServer` pointed at the SAME temp `data_dir`.
   - Reconnect Alice, fetch history for `#general` and the thread, verify messages, attachments, and thread replies survived restart intact.
   - Verify Alice's local `client.sqlite` also persisted per-user stream audio prefs (`0..=200%`) across `ClientController` restart.
7. **Cleanup:** Always remove temp directories at the end of every test.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
