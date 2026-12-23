# AGENTS.md — Kestrel Multi-Agent Autopilot Rules

Kestrel is built purely with AI agents orchestrated by humans using **Antigravity** and **Claude Code** working in parallel. Every agent MUST follow this file before modifying any code.

## 1. Autopilot Workflow ("Just Go Work")

When a user tells you to work on Kestrel (e.g., `"build M1-02"`, `"pick the next ready task"`, `"work on kestrel-server"`):

1. **Read the board:** Open `docs/TASKS.md`.
   - If the user named a Task ID (e.g., `M1-02`), verify its dependencies are `DONE`. If a dependency is not `DONE`, stop and report which task blocks it (or ask if they want you to build the blocker first).
   - If the user asked for the next task (optionally filtered by crate), pick the highest-priority `READY` task with zero unmet dependencies.
2. **Read the spec & memory:**
   - Open `docs/specs/<TASK-ID>-*.md` (if it does not exist yet for an M2–M4 task, generate it first from `docs/specs/TEMPLATE.md` and confirm scope).
   - Open `docs/CRATE_NOTES.md` to avoid already-solved crate/API quirks.
   - Open the crate-local `crates/<crate>/AGENTS.md` for your assigned crate.
3. **Verify branch / worktree isolation:**
   - Check `git branch --show-current`. Never commit directly to `main`.
   - One agent = one branch/worktree = one task. If you are on `main`, create a feature branch `feat/<task-id-lowercase>-<slug>` before editing files.
4. **Stay strictly inside your task's Allowed Paths:**
   - Never edit files outside the task spec's `Allowed Paths` unless strictly required by a workspace `Cargo.toml` dependency declared in the spec.
   - Never silently modify `crates/kestrel-proto`. Contract changes happen in dedicated `*-00` contract tasks first.
5. **Inspect real crate APIs before coding:**
   - Never guess APIs for fast-moving crates (`gpui`, `quinn`, `moq-net`, `moq-transport`, `davey`, `openmls`, `rusqlite`, `ed25519-dalek`, `iroh`). Check `Cargo.toml`, `cargo doc --no-deps`, or `~/.cargo/registry/src/` first.
   - If you hit and solve a non-obvious API/version quirk, append a 3–5 line note to `docs/CRATE_NOTES.md`.
6. **Prove it with tests & mandatory gates (Empirical Proof, not "it compiles"):**
   - Write every unit, negative-error, and headless integration test required by the spec. Never settle for "it compiles".
   - Run all 3 quality gates and fix every warning/error before finishing:
     ```bash
     cargo fmt --all -- --check
     cargo clippy --workspace --all-targets -- -D warnings
     cargo test --workspace
     ```
7. **Refinery Rule (Never edit `docs/TASKS.md` in feature branches) & PR Summary:**
   - Do **NOT** edit `docs/TASKS.md` inside your feature branch — that creates merge conflicts across parallel PRs. The coordinator/merger flips `docs/TASKS.md` on `main` right after merge.
   - Output a concise PR summary: Task ID, branch, files changed, empirical test proof (exact test output), any `CRATE_NOTES.md` additions, and which downstream tasks this unblocks.

### Stop Rules (Prevent Context Rot & Slop)
- **Workspace root check:** Always open `kestrel/` (or `kestrel-wt-<ID>/`) directly as the workspace root so Antigravity discovers `.agents/skills/` and `AGENTS.md`.
- **No silent contract workarounds:** If blocked by a missing type/trait in `crates/kestrel-proto`, STOP and report the exact gap rather than hacking around it or secretly editing `kestrel-proto`.
- **Two-strike rule:** If the same crate API / compiler error fails twice, stop guessing and inspect the actual crate source in `~/.cargo/registry/src/` (then log the fix in `docs/CRATE_NOTES.md`).
- **Keep sessions lean:** Follow Research -> Spec/Plan -> Implement (RPI) in fresh contexts rather than grinding in a saturated session; see `docs/PLAYBOOK.md`.

---

## 2. Crate Ownership & Zero-Conflict Boundaries

| Crate | Owns | Do NOT Put Here |
|---|---|---|
| `crates/kestrel-proto` | **Frozen contract**: IDs, wire frames, SQLite schema, storage/media/transport traits, RBAC permissions | Runtime I/O, networking, SQLite drivers, UI code |
| `crates/kestrel-crypto` | Ed25519 identity & challenge-response, DAVE/MLS E2EE (`davey` + `openmls`), BLAKE3 hashing, ChaCha20-Poly1305 E2EE attachment envelopes | Network sockets, SQLite queries, UI code |
| `crates/kestrel-transport` | `quinn` QUIC transport, `moq-net`/`moq-transport` per-stream media relay, WebTransport gateway, optional `iroh` P2P DMs, `InMemoryClientTransport` | Video encoding, SQLite queries, UI widgets |
| `crates/kestrel-media` | Windows-first capture (DXGI/WGC), GPU/SW video codecs (NVENC/AMF/QSV + SW fallback), Opus FEC/PLC + AEC + denoise, WASAPI | Network sockets, SQLite, UI layout |
| `crates/kestrel-server` | Single-binary self-hosted server: SQLite WAL + FTS5, content-addressed `FsBlobStore`, thumbnails/blurhash, rooms, guest voice tokens | Desktop GUI, client caching |
| `crates/kestrel-client-core` | Headless client state (`ClientStore`), controller, local `client.sqlite` cache, dual-thread state, persisted per-user stream volume/mute | `gpui` rendering code |
| `crates/kestrel-ui` | Native Windows `gpui` UI + `theme.rs` rendering `kestrel-client-core` | Business logic, SQLite, direct networking |

---

## 3. Hard Rust & Architecture Invariants

- **Workspace edition & lints:** Rust `edition = "2024"`, `unsafe_code = "deny"`, `clippy::all = "deny"`, `clippy::unwrap_used = "deny"`, `clippy::dbg_macro = "deny"`.
- **No `.unwrap()` in non-test code:** Return typed `ProtoError` / `thiserror` errors or handle explicitly. `.expect("reason")` is fine inside `#[cfg(test)]`.
- **No `unsafe` unless FFI-isolated:** Only permitted in dedicated FFI wrapper modules inside `crates/kestrel-media` with `#[allow(unsafe_code)]` and a `// SAFETY:` comment above every block.
- **Never block Tokio worker threads:** All synchronous SQLite queries, BLAKE3 hashing of blobs, image decoding/thumbnailing, screen capture, and codec work MUST run on dedicated threads or `tokio::task::spawn_blocking`.
- **No raw media bytes in SQLite:** Images, videos, avatars, thumbnails, and attachments live ONLY in `BlobStore` (`./data/blobs/<h[0..2]>/<h[2..4]>/<hash>`). SQLite stores metadata + hashes only.
- **Mandatory E2EE for voice/video/DMs:** Never introduce an unencrypted fallback path for M2+ DAVE/MLS media or DMs.
- **Keep Windows + Linux CI green:** `kestrel-proto`, `kestrel-crypto`, `kestrel-transport`, `kestrel-server`, and `kestrel-client-core` MUST compile and pass tests on both Windows and Linux. Put Windows-only APIs behind `#[cfg(target_os = "windows")]` with clean cross-platform fallbacks/stubs.

---

## 4. UI & Design System Source of Truth (`crates/kestrel-ui`)

- Reference files: `docs/design-reference/kestrel-native-ui.html` and `crates/kestrel-ui/src/theme.rs`.
- Locked defaults: **Host Sync** dark theme, **Copper** accent (`#e07b47`), **Sharp** (`4px`) radii, **Cozy** density, always-open `212px` `All | Chat | Servers` rail, `34px` pictorial server icons, small mic icon for active server voice (never red dot + count), no red dots in DMs, `12px` categories vs `13.5px` channels, `42px` circular avatars, flush `2px` green speaking rings.
- **Dual Thread UX:** Clicking a thread title opens the right-side Thread Drawer; clicking the `>` arrow expands replies inline in chat under a collapsible Reddit-style vertical tree rail.
- **Multi-Stream UX:** `Split`, `Theater`, and `Chat` (+ PiP) modes supporting 1–3+ simultaneous streams, click-to-focus spotlight, symmetric centered call control bar, right-click per-stream audio menu (`0–200%` volume, mute, audio route) persisted per user.
- **Zero AI slop:** No purple/blue neon gradients, no glow shadows, crisp 1px hairline borders, unified stroke icons, sentence case copy, tabular numerals for telemetry/timers.

---

## 5. Cross-Model Review Rule (Antigravity <-> Claude Code)

- PRs authored by **Claude Code** should be reviewed by **Antigravity** (and vice versa) using the adversarial checklist in `.agents/skills/kestrel-pr-review/SKILL.md` / `.claude/commands/kestrel-review.md`.
- Every PR must pass CI and include headless tests proving the behavior before merging into `main`.
