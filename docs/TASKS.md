# Kestrel Executable Task Board & Agent Roadmap

This is the **live work queue** for both **Antigravity** and **Claude Code** agents.

## Status Legend
- `READY` — All dependencies are `DONE`. Any human can throw an agent at this right now in its own worktree/branch.
- `BLOCKED` — Wait until every task in `Depends On` is `DONE` and merged into `main`.
- `IN PROGRESS` — Claimed by an agent/human on a branch. Do not duplicate.
- `IN REVIEW` — PR open and passing CI, awaiting cross-model review (Antigravity <-> Claude).
- `DONE` — Merged into `main` with CI green.

## Parallelization & Refinery Rules
1. Land the `*-00` **Contract PR** (`kestrel-proto`) FIRST for each milestone.
2. Once `*-00` is `DONE`, fan out in parallel across non-overlapping crates!
3. Never assign two agents to the same crate on overlapping files at the same time (`M1-02` and `M1-03` both add 1 dep to `crates/kestrel-server/Cargo.toml` and 1 `pub mod` to `lib.rs` — prefer running `M1-02` before `M1-03` in Lane A, or let the coordinator resolve that 2-line merge).
4. **Refinery Rule (Zero Board Conflicts):** Feature branches NEVER edit `docs/TASKS.md`. Use GitHub PRs (`gh pr list`) for `IN REVIEW` tracking, and let the coordinator/merger flip tasks to `DONE` (and newly unblocked tasks to `READY`) directly on `main` right after merge.
5. See [`docs/PLAYBOOK.md`](PLAYBOOK.md) for the complete prompting, RPI context-management, and swarming runbook.

---

## Milestone 1 — Usable Native Self-Hosted Chat (Weeks 1–2)
**Goal:** 4 friends chatting daily over self-hosted `kestrel-server` in the native Windows GPUI app with image uploads, dual-UX threads, and reactions.

| ID | Task | Crate(s) | Status | Depends On | Spec | Suggested Lane |
|---|---|---|---|---|---|---|
| `M1-00` | Freeze M1 wire frames (auth challenge + join-code, user directory, history, channels, blobs, search, pins) & `MessageStore`/`AuthStore`/`BlobTransport` traits | `kestrel-proto` | `READY` | — | [M1-00](specs/M1-00-proto-contract.md) | **Do FIRST (anyone)** |
| `M1-01` | Ed25519 identity keypair, challenge sign/verify, ChaCha20-Poly1305 E2EE attachment envelope | `kestrel-crypto` | `BLOCKED` | `M1-00` | [M1-01](specs/M1-01-crypto-ed25519-e2ee.md) | Lane A (Server/Crypto) |
| `M1-02` | SQLite WAL + FTS5 `SqliteMessageStore` & `SqliteAuthStore` (users + RBAC, channels, messages, threads, reactions, pins, search) | `kestrel-server` | `BLOCKED` | `M1-00` | [M1-02](specs/M1-02-server-sqlite-store.md) | Lane A (Server/Crypto) |
| `M1-03` | Image/file attachment pipeline on `FsBlobStore` (MIME validation, WebP thumbnails, blurhash, dimensions) | `kestrel-server` | `BLOCKED` | `M1-00` | [M1-03](specs/M1-03-server-blob-thumbnails.md) | Lane A (after M1-02, or coordinator-merged) |
| `M1-04` | Real `quinn` QUIC control server/client transport + `BlobTransport` (length-prefixed frames, self-signed dev TLS, reconnect) | `kestrel-transport` | `BLOCKED` | `M1-00` | [M1-04](specs/M1-04-transport-quinn-quic.md) | Lane B (Transport/Client) |
| `M1-05` | Single-binary `kestrel-server` daemon (CLI + optional `--join-code`, QUIC accept loop, Ed25519 auth, RBAC, room broadcast, blob streams) | `kestrel-server` | `BLOCKED` | `M1-01, M1-02, M1-03, M1-04` | [M1-05](specs/M1-05-server-daemon.md) | Lane A (Server/Crypto) |
| `M1-06` | Headless `ClientController` + local `client.sqlite` + LRU media cache (users, unreads, favorites, drafts, local friends, stream prefs) | `kestrel-client-core` | `BLOCKED` | `M1-00, M1-01, M1-04` | [M1-06](specs/M1-06-client-core-sync-cache.md) | Lane B (Transport/Client) |
| `M1-07` | Native Windows `gpui` (`0.3.x`) shell & locked Host Sync + Copper + Sharp + Cozy layout (`212px` rail, `34px` icons, sidebar) | `kestrel-ui` | `BLOCKED` | `M1-00` | [M1-07](specs/M1-07-ui-gpui-shell.md) | Lane C (UI — Antigravity) |
| `M1-08` | GPUI chat feed, image attachments, top quick-react bar, dual-thread UX (Drawer + inline Reddit rail), Connect/Friend modal | `kestrel-ui` | `BLOCKED` | `M1-06, M1-07` | [M1-08](specs/M1-08-ui-chat-threads-modals.md) | Lane C (UI — Antigravity) |
| `M1-09` | **M1 Exit Gate:** Headless E2E integration test (real server + join-code + 2 clients over loopback QUIC + restart persistence) | `kestrel-server` | `BLOCKED` | `M1-05, M1-06` | [M1-09](specs/M1-09-m1-e2e-exit-gate.md) | Integration / Verifier |

**Parallel Wave Map for M1:**
```text
Wave 0:  M1-00 (kestrel-proto)  <-- Land this tiny PR first!
           │
           ├── Wave 1 (4 zero-conflict lanes in parallel; M1-03 follows M1-02 or coordinator merges 2 lines):
           │     ├── M1-01 (kestrel-crypto)
           │     ├── M1-02 (kestrel-server: sqlite_store.rs) -> M1-03 (kestrel-server: media_ingest.rs)
           │     ├── M1-04 (kestrel-transport)
           │     └── M1-07 (kestrel-ui: GPUI 0.3 shell + rail + sidebar)
           │
           ├── Wave 2 (parallel):
           │     ├── M1-05 (kestrel-server: daemon + QUIC handlers + RBAC)
           │     └── M1-06 (kestrel-client-core: controller + client.sqlite + LRU cache)
           │
           └── Wave 3 (parallel):
                 ├── M1-08 (kestrel-ui: chat feed, threads, modals wired to controller)
                 └── M1-09 (M1 E2E exit gate test)
```

---

## Milestone 2 — Encrypted QUIC Voice Calls (Weeks 3–6)
**Goal:** 4+ friends in a mandatory DAVE/MLS E2EE voice call for 60 minutes with 5% simulated packet loss, zero echo, and verified safety numbers.

> Before coding any M2 task, run `/kestrel-spec <TASK-ID>` (Claude) or ask Antigravity to generate `docs/specs/<TASK-ID>-*.md` from `docs/specs/TEMPLATE.md`.

| ID | Task | Crate(s) | Status | Depends On | Summary |
|---|---|---|---|---|---|
| `M2-00` | Freeze M2 voice datagram framing, DAVE/MLS external-sender + key-package/commit/welcome frames, speaking state | `kestrel-proto` | `BLOCKED` | `M1-09` | Wire frames + `VoiceRelay` traits |
| `M2-01` | Wire `davey` (client) + `openmls` server-side External Sender / MLS Delivery Service coordinator + safety numbers | `kestrel-crypto`, `kestrel-server` | `BLOCKED` | `M2-00` | Replaces `StubDaveSession`; epoch ratchet tests |
| `M2-02` | QUIC unreliable datagrams for encrypted voice + room fan-out SFU relay | `kestrel-transport`, `kestrel-server` | `BLOCKED` | `M2-00` | Opaque E2EE audio datagram relay + presence |
| `M2-03` | Windows WASAPI mic/playback + Opus (FEC/PLC) + AEC + denoise + jitter buffer | `kestrel-media` | `BLOCKED` | `M2-00` | Probe-first via `examples/`; synthetic CI tests |
| `M2-04` | VC UI (circular avatars, `2px` green speaking rings, centered call bar, safety numbers, per-user volume) + 5%-loss E2E gate | `kestrel-client-core`, `kestrel-ui` | `BLOCKED` | `M2-01, M2-02, M2-03` | Persisted volume/mute in `client.sqlite` |

---

## Milestone 3 — Multi-Stream Hardware Screen Sharing (Weeks 7–11)
**Goal:** 3 simultaneous 1080p60/1440p60 streams with <50 ms LAN latency, smooth GPU playback, and automatic software fallback.

| ID | Task | Crate(s) | Status | Depends On | Summary |
|---|---|---|---|---|---|
| `M3-00` | Freeze M3 MoQ stream track descriptors, viewer codec negotiation & telemetry frames + run GPUI video-surface throughput probe | `kestrel-proto`, `kestrel-media` | `BLOCKED` | `M2-04` | Track metadata + probe GPUI `RenderImage` vs D3D11/child-HWND surface |
| `M3-01` | Windows DXGI/WGC capture + per-app WASAPI audio loopback + Windows Media Foundation (`IMFTransform` for NVENC/AMF/QSV) + OpenH264 SW fallback | `kestrel-media` | `BLOCKED` | `M3-00` | Probe-first via `examples/`; synthetic frame CI tests |
| `M3-02` | `moq-net` / `moq-transport` isolated per-stream QUIC tracks + SFU fan-out without degrading voice | `kestrel-transport`, `kestrel-server` | `BLOCKED` | `M3-00` | Independent track pub/sub + backpressure |
| `M3-03` | Multi-stream `Split`/`Theater`/`Chat` (+ PiP) UI, click-to-focus spotlight, right-click audio menu, telemetry inspector, 3-stream E2E gate | `kestrel-client-core`, `kestrel-ui` | `BLOCKED` | `M3-01, M3-02` | Full multi-stream UX parity with reference HTML |

---

## Milestone 4 — Guest Voice Links, Optional P2P DMs & Packaging (Weeks 12+)

| ID | Task | Crate(s) | Status | Depends On | Summary |
|---|---|---|---|---|---|
| `M4-01` | Signed short-lived `GuestVoiceToken` + WebTransport HTTP/3 minimal browser guest voice client | `kestrel-server`, `kestrel-transport` | `BLOCKED` | `M3-03` | Accountless browser guest calls |
| `M4-02` | Optional `iroh` direct P2P 1-on-1 DMs with automatic relay fallback & IP-privacy toggle | `kestrel-transport`, `kestrel-client-core` | `BLOCKED` | `M3-03` | Zero-server-bandwidth trusted calls |
| `M4-03` | Native multi-window GPUI stream pop-out | `kestrel-ui` | `BLOCKED` | `M3-03` | Detach any stream to separate Windows window |
| `M4-04` | `cargo-dist` signed Windows installer & GitHub Releases auto-update workflow | `.github`, workspace | `BLOCKED` | `M3-03` | One-click install for friends |
