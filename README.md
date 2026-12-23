# Kestrel

An open-source, self-hostable, native Rust desktop voice, chat, and multi-stream application built with **GPUI** (no Electron), **QUIC / Media-over-QUIC**, **mandatory DAVE/MLS E2EE**, and **hardware-accelerated screen sharing**.

## Key Features (Target Architecture)
- **Native Rust GUI (`gpui`):** Fast startup, low RAM, native Windows rendering, `Host Sync` + `Sharp` design system (see `docs/design-reference/kestrel-native-ui.html`).
- **Single-Binary Self-Hosting:** `kestrel-server` uses embedded **SQLite (WAL + FTS5)** for messages and a **BLAKE3 content-addressed blob store** (`./data/blobs/`) for deduplicated images & attachments.
- **Multi-Stream GPU Screen Sharing:** Isolated per-stream QUIC tracks (`quinn` + `moq-rs`), Windows DXGI/WGC capture, hardware GPU encode/decode (NVENC/AMF/QSV) with automatic software fallback, `Split / Theater / Chat` layouts, click-to-focus spotlight, and right-click per-stream audio settings (persisted per user).
- **Mandatory Verifiable E2EE:** Discord's open DAVE protocol via pure-Rust `davey` + `openmls` for voice, video, and DMs, plus optional `iroh` P2P for 1-on-1 friend calls.
- **Dual Thread UX:** Click a thread title to open the right-side Thread Drawer, or click the `>` arrow to expand replies inline in chat under a collapsible Reddit-style tree rail.

## Workspace Layout
```text
crates/
├── kestrel-proto/        # Frozen contract: IDs, wire frames, SQLite schema, traits
├── kestrel-crypto/       # Ed25519 identity, DAVE/MLS E2EE, BLAKE3 & E2EE blobs
├── kestrel-transport/    # quinn + moq-rs media relay, WebTransport, optional iroh P2P
├── kestrel-media/        # Windows capture, GPU/SW video codecs, Opus FEC/AEC
├── kestrel-server/       # Self-hosted single binary (SQLite WAL + FsBlobStore)
├── kestrel-client-core/  # Headless client state & local persistence
└── kestrel-ui/           # Native GPUI desktop client & theme tokens
```

## Quickstart
```bash
# Check formatting, lints, and run all unit + integration tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Run the self-hosted server skeleton
cargo run -p kestrel-server

# Run the desktop UI bootstrap
cargo run -p kestrel-ui
```

## Team & Claude Agent Onboarding
Read **`CLAUDE.md`**, **`docs/ARCHITECTURE.md`**, and **`docs/MILESTONES.md`** before opening a branch. Use isolated `git worktree`s scoped to your assigned crate.
