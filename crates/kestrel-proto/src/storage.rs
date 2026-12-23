//! Canonical SQLite (WAL + FTS5) schemas for `kestrel-server` and `kestrel-client-core`.
//!
//! Raw image/video bytes NEVER go in SQLite; `attachments.blob_hash` points to the
//! content-addressed `BlobStore` (`./data/blobs/<h[0..2]>/<h[2..4]>/<hash>`).

pub const SERVER_PRAGMAS_SQL: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA foreign_keys = ON;
PRAGMA busy_timeout = 5000;
"#;

pub const SERVER_SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS users (
    id                 TEXT PRIMARY KEY,
    username           TEXT NOT NULL UNIQUE,
    display_name       TEXT NOT NULL,
    ed25519_pubkey_hex TEXT NOT NULL UNIQUE,
    avatar_hash        TEXT,
    created_at         TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS channels (
    id          TEXT PRIMARY KEY,
    category    TEXT NOT NULL,
    name        TEXT NOT NULL,
    topic       TEXT NOT NULL DEFAULT '',
    kind        TEXT NOT NULL, -- 'text' | 'voice_stage' | 'direct_message'
    position    INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS messages (
    id                TEXT PRIMARY KEY, -- UUIDv7 (time-sortable)
    channel_id        TEXT NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
    author_id         TEXT NOT NULL REFERENCES users(id),
    parent_message_id TEXT REFERENCES messages(id) ON DELETE CASCADE,
    reply_to_id       TEXT REFERENCES messages(id) ON DELETE SET NULL,
    body              TEXT NOT NULL,
    pinned            INTEGER NOT NULL DEFAULT 0,
    created_at        TEXT NOT NULL,
    edited_at         TEXT,
    deleted_at        TEXT
);

CREATE INDEX IF NOT EXISTS idx_messages_channel_time
    ON messages(channel_id, id DESC);
CREATE INDEX IF NOT EXISTS idx_messages_parent
    ON messages(parent_message_id, id ASC);

CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
    body,
    content='messages',
    content_rowid='rowid'
);

CREATE TABLE IF NOT EXISTS attachments (
    id          TEXT PRIMARY KEY,
    message_id  TEXT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    filename    TEXT NOT NULL,
    mime_type   TEXT NOT NULL,
    size_bytes  INTEGER NOT NULL,
    blob_hash   TEXT NOT NULL,
    thumb_hash  TEXT,
    width       INTEGER,
    height      INTEGER,
    blurhash    TEXT,
    e2ee_json   TEXT
);

CREATE INDEX IF NOT EXISTS idx_attachments_message
    ON attachments(message_id);
CREATE INDEX IF NOT EXISTS idx_attachments_blob
    ON attachments(blob_hash);

CREATE TABLE IF NOT EXISTS reactions (
    message_id TEXT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    emoji      TEXT NOT NULL,
    PRIMARY KEY (message_id, user_id, emoji)
);

CREATE TABLE IF NOT EXISTS guest_voice_tokens (
    token_hash    TEXT PRIMARY KEY,
    voice_room_id TEXT NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
    created_by    TEXT NOT NULL REFERENCES users(id),
    expires_at    TEXT NOT NULL,
    revoked       INTEGER NOT NULL DEFAULT 0
);
"#;

pub const CLIENT_SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS stream_user_prefs (
    target_user_id TEXT PRIMARY KEY,
    volume_percent INTEGER NOT NULL DEFAULT 100, -- 0..=200
    muted          INTEGER NOT NULL DEFAULT 0,
    updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS channel_read_state (
    channel_id      TEXT PRIMARY KEY,
    last_read_msg   TEXT,
    unread_count    INTEGER NOT NULL DEFAULT 0,
    favorited       INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS drafts (
    channel_id TEXT PRIMARY KEY,
    body       TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
"#;
