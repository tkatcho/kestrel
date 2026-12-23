# M1-02: SQLite WAL + FTS5 MessageStore & AuthStore

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-server`
- **Depends On:** `M1-00`
- **Unblocks:** `M1-05`
- **Branch Name:** `feat/m1-02-server-sqlite-store`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-server/Cargo.toml`
- `crates/kestrel-server/src/sqlite_store.rs` (new module)
- `crates/kestrel-server/src/lib.rs` (only add `pub mod sqlite_store;`)
- `docs/CRATE_NOTES.md` (optional — append only)
- *(Do NOT edit `docs/TASKS.md` in feature branches; the merger updates `docs/TASKS.md` on `main` after merge.)*

> Note: Do NOT touch `blob_store.rs` or `main.rs`. Because `M1-02` and `M1-03` both add one dependency to `crates/kestrel-server/Cargo.toml` and one `pub mod` line to `crates/kestrel-server/src/lib.rs`, prefer running `M1-02` before `M1-03` in Lane A (or let the coordinator/refinery resolve the 2-line merge cleanly).

## Goal
Implement persistent, non-blocking SQLite (WAL + FTS5) storage in `kestrel-server` satisfying `MessageStore` and `AuthStore` from `kestrel-proto`.

## Requirements
1. **Database Initialization (`SqliteStore::open(path: impl AsRef<Path>)`):**
   - Uses `rusqlite` with `bundled` feature so Windows & Linux require zero external DLLs.
   - Executes `SERVER_PRAGMAS_SQL` and `SERVER_SCHEMA_SQL` from `kestrel_proto::storage` on startup.
   - Seeds a default `#general` (`Text`) and `Lounge` (`VoiceStage`) channel if `channels` is empty.
2. **Non-Blocking Tokio Discipline:**
   - Every SQLite operation runs off Tokio worker threads (either via a dedicated single-writer/connection worker thread or `Arc<Mutex<Connection>>` inside `tokio::task::spawn_blocking`).
   - Return `ProtoError::Storage(_)` or `ProtoError::NotFound(_)` — zero `.unwrap()`.
3. **Full `MessageStore` & `AuthStore` Implementation:**
   - Users: `upsert_user_by_pubkey` (grants `PermissionFlags::ADMINISTRATOR` to the first registered user when `users` is empty, and `PermissionFlags::member_default()` to subsequent users; preserves existing permissions on re-login), `get_user_by_id`, `get_user_by_pubkey`, `list_users`.
   - Channels: `list_channels`, `create_channel`.
   - Messages:
     - `insert_message` persists message (including optional `thread_title`) + attachment metadata rows atomically in a SQLite transaction.
     - `get_message(id)` fetches a single non-deleted message for authorization checks.
     - `list_channel_messages` excludes soft-deleted messages (`deleted_at IS NULL`), excludes thread replies (`parent_message_id IS NULL`), hydrates `attachments`, `reactions`, and `ThreadSummary` (`title` from `thread_title` or truncated first 60 chars of parent `body`, `reply_count`, `last_reply_at`, `last_reply_author`), and supports `before: Option<MessageId>` cursor pagination.
     - `list_thread_replies(parent_id)` returns replies ordered chronologically (`id ASC`).
     - `edit_message`, `soft_delete_message`, `set_message_pinned`.
     - `toggle_reaction` inserts or deletes `(message_id, user_id, emoji)` atomically and returns `true` if added, `false` if removed.
     - `search_messages` queries `messages_fts` safely (sanitizing FTS5 query syntax so special characters don't crash SQLite, joining `messages` with `deleted_at IS NULL`) and returns matching non-deleted messages.

## Required Tests
- [ ] Startup applies WAL mode (`PRAGMA journal_mode` returns `"wal"`) and `foreign_keys = 1`.
- [ ] Message insert + attachments metadata + cursor pagination + persistence across closing and reopening the SQLite file.
- [ ] Thread replies update parent `ThreadSummary` (`reply_count`, `last_reply_author`) and are excluded from top-level channel feed.
- [ ] Reaction toggle adds then removes cleanly; edit & soft-delete work and stay synchronized with FTS5 search.
- [ ] FTS5 search with punctuation/quotes does not error and finds edited text while excluding soft-deleted messages.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
