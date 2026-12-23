# CLAUDE.md — Multi-Agent & Team Orchestration Rules for Kestrel

This repository is built by multiple humans orchestrating parallel AI agents (Claude Code, Agent Teams, Antigravity). **Every agent MUST read this file before modifying any code.**

## 1. Crate Ownership & Isolation (Zero-Conflict Rule)

Kestrel is split into 7 crates so humans and parallel agents can work simultaneously without merge conflicts:

| Crate | Owns | Do NOT Put Here |
|---|---|---|
| `crates/kestrel-proto` | **Frozen contract**: IDs, wire frames, SQLite schema, storage/media/transport traits, RBAC permissions | Runtime I/O, networking, UI code |
| `crates/kestrel-crypto` | Ed25519 identity, DAVE/MLS E2EE (`davey` + `openmls`), BLAKE3 hashing, E2EE attachment envelopes | Network sockets, SQLite queries |
| `crates/kestrel-transport` | `quinn` QUIC transport, `moq-rs` per-stream media relay, WebTransport gateway, optional `iroh` P2P DMs | Video encoding, UI widgets |
| `crates/kestrel-media` | Windows-first capture (DXGI/WGC), GPU/SW video codecs (NVENC/AMF/QSV + fallback), Opus FEC/PLC + AEC + denoise | Network sockets, UI layout |
| `crates/kestrel-server` | Single-binary self-hosted server: SQLite WAL + FTS5, content-addressed `FsBlobStore`, rooms, guest voice tokens | Desktop GUI, client caching |
| `crates/kestrel-client-core` | Headless client state: channels, threads (side drawer + inline branch), voice state, persisted per-user stream volume/mute | `gpui` rendering code |
| `crates/kestrel-ui` | Native Windows `gpui` UI + `theme.rs` rendering `kestrel-client-core` | Business logic, direct networking |

### Hard Boundary Rules
1. **Stay in your assigned crate.** Never modify another crate unless your task explicitly spans it.
2. **`kestrel-proto` is contract-first.** Any change to `kestrel-proto` must be a small, standalone PR reviewed before dependent crates build on it.
3. **One agent = one git worktree = one crate/feature branch.** Never run multiple editing agents in the same working directory.

## 2. Mandatory Quality Gates (Run Before Every Commit / PR)

Every PR must pass all 3 commands cleanly:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Rust Coding Standards
- **No `unsafe`** (`unsafe_code = "deny"` at workspace level). If FFI is genuinely required inside `kestrel-media` (e.g., DXGI/NVENC), isolate it behind a safe wrapper module with `#[allow(unsafe_code)]` + `// SAFETY:` comments on every block.
- **No `.unwrap()` in non-test code** (`unwrap_used = "deny"`). Return typed `thiserror` errors or handle explicitly.
- **Never block Tokio worker threads.** Capture, encode/decode, BLAKE3 hashing of large blobs, and SQLite synchronous ops must run on dedicated threads or `tokio::task::spawn_blocking`.
- **Headless integration tests are required.** Features must be proven end-to-end by booting `kestrel-server` + `kestrel-client-core` instances in `cargo test`—never rely on "it compiles".

## 3. UI & Design System Source of Truth

When building anything in `crates/kestrel-ui`:
- Read `docs/design-reference/kestrel-native-ui.html` and `crates/kestrel-ui/src/theme.rs` first.
- Default baseline: **Host Sync** dark theme, **Copper** accent (`#e07b47`), **Sharp** (`4px`) radii, **Cozy** density, always-open `212px` `All | Chat | Servers` rail, bigger `34px` pictorial server icons, small mic icon for active server voice (never red dot + active count), no red dots in DMs, `12px` categories vs `13.5px` channels, `42px` circular user avatars, flush `2px` green speaking rings.
- **Thread UX:** Clicking a thread title opens the right-side Thread Drawer; clicking the `>` arrow expands replies inline in the chat feed under a collapsible Reddit-style vertical tree rail.
- **Multi-Stream UX:** `Split`, `Theater`, and `Chat` (+ PiP) modes supporting 1–3+ simultaneous streams, click-to-focus spotlight switching, symmetric 3-column centered call control bar, and right-click stream context menu for persisted per-user volume (`0–200%`), mute, and audio route.
- **No AI slop:** Zero neon/purple-blue gradients, zero glow shadows, crisp 1px hairline borders, unified stroke icons, sentence case copy, tabular numerals for telemetry/timers.

## 4. How Friends Orchestrate Parallel Claude Agents

1. Create a feature branch in a dedicated worktree:
   ```bash
   git worktree add ../kestrel-wt-server -b feat/m1-sqlite-server
   ```
2. Point Claude Code at `CLAUDE.md`, `docs/ARCHITECTURE.md`, and `docs/MILESTONES.md`, scoped strictly to that crate.
3. Open a PR into `main`; GitHub Actions runs Windows + Linux `fmt`, `clippy`, and `test`.
4. Never merge directly to `main` with failing CI.
