# Kestrel

An open-source, self-hostable, native Rust desktop voice, chat, and multi-stream application built with **GPUI** (no Electron), **QUIC / Media-over-QUIC**, **mandatory DAVE/MLS E2EE**, and **hardware-accelerated screen sharing**.

## Key Features (Target Architecture)
- **Native Rust GUI (`gpui`):** Fast startup, low RAM, native Windows rendering, `Host Sync` + `Sharp` design system (see `docs/design-reference/kestrel-native-ui.html`).
- **Single-Binary Self-Hosting:** `kestrel-server` uses embedded **SQLite (WAL + FTS5)** for messages and a **BLAKE3 content-addressed blob store** (`./data/blobs/`) for deduplicated images & attachments.
- **Multi-Stream GPU Screen Sharing:** Isolated per-stream QUIC tracks (`quinn` + `moq-net`/`moq-transport`), Windows DXGI/WGC capture, hardware GPU encode/decode (Windows Media Foundation NVENC/AMF/QSV) with automatic software fallback, `Split / Theater / Chat` layouts, click-to-focus spotlight, and right-click per-stream audio settings (persisted per user).
- **Mandatory Verifiable E2EE:** Discord's open DAVE protocol via pure-Rust `davey` + `openmls` for voice, video, and DMs, plus optional `iroh` P2P for 1-on-1 friend calls.
- **Dual Thread UX:** Click a thread title to open the right-side Thread Drawer, or click the `>` arrow to expand replies inline in chat under a collapsible Reddit-style tree rail.

## Workspace Layout
```text
crates/
├── kestrel-proto/        # Frozen contract: IDs, wire frames, SQLite schema, traits
├── kestrel-crypto/       # Ed25519 identity, DAVE/MLS E2EE, BLAKE3 & E2EE blobs
├── kestrel-transport/    # quinn + moq-net/moq-transport media relay, WebTransport, optional iroh P2P
├── kestrel-media/        # Windows capture, GPU/SW video codecs, Opus FEC/AEC
├── kestrel-server/       # Self-hosted single binary (SQLite WAL + FsBlobStore)
├── kestrel-client-core/  # Headless client state & local persistence
└── kestrel-ui/           # Native GPUI desktop client & theme tokens
```

## Throw AI Agents at Kestrel (Antigravity + Claude Code)

This repo is pre-wired for **pure-AI parallel development** across **Antigravity** and **Claude Code**:

- **Rules:** [`AGENTS.md`](AGENTS.md) (Antigravity / universal) + [`CLAUDE.md`](CLAUDE.md) (Claude Code) + per-crate `crates/*/AGENTS.md`.
- **Operator Playbook:** [`docs/PLAYBOOK.md`](docs/PLAYBOOK.md) (prompting formulas, Trust Pyramid, RPI context hygiene, and swarming runbook).
- **Live Task Board & Waves:** [`docs/TASKS.md`](docs/TASKS.md) with executable specs in [`docs/specs/`](docs/specs/).
- **Shared Agent Memory:** [`docs/CRATE_NOTES.md`](docs/CRATE_NOTES.md) (discovered API quirks shared across all teammates' agents).
- **Copy-Paste Prompts:** [`docs/PROMPTS.md`](docs/PROMPTS.md) for 1-line launches, swarms, and cross-model PR reviews.

### 10-Second Start
> **Important for Antigravity:** Always open the `kestrel/` repo (or a `kestrel-wt-<ID>/` worktree) **directly as your workspace root** so `.agents/skills/` and `AGENTS.md` auto-discover!

1. **Spin up an isolated worktree:**
   ```powershell
   # Windows PowerShell
   .\scripts\new-worktree.ps1 M1-00 proto-contract
   ```
   ```bash
   # macOS / Linux / Git Bash
   ./scripts/new-worktree.sh M1-00 proto-contract
   ```
2. **Tell your agent to go:**
   - **Claude Code:** `/kestrel-status` then `/kestrel-work M1-00`
   - **Antigravity:** `"Build M1-00"` (or `/teamwork` once Wave 1 unlocks!)
3. **Cross-model review PRs:** Claude reviews Antigravity PRs (`/kestrel-review`), Antigravity reviews Claude PRs (`kestrel-pr-review` skill).

## Local Quality Gates
```bash
# Run all 3 CI gates in one command (or ./scripts/check.sh / .\scripts\check.ps1)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Run the self-hosted server skeleton
cargo run -p kestrel-server

# Run the desktop UI bootstrap
cargo run -p kestrel-ui
```
