# Kestrel Roadmap & Milestones (Vertical Slices)

Build in strict vertical slices so the team can dogfood Kestrel with friends as early as Week 2.

---

## Milestone 1 — Usable Native Self-Hosted Chat (Weeks 1–2)
**Goal:** You and your friends can self-host `kestrel-server` and chat daily in the native Windows `gpui` app.

- **Contract (`kestrel-proto`):** Freeze M1 wire types, SQLite WAL + FTS5 schema, RBAC flags, and `BlobStore`/`MessageStore` traits.
- **Server (`kestrel-server`):** Single binary (`kestrel-server --bind 0.0.0.0:7400 --data-dir ./data`), SQLite WAL persistence, `FsBlobStore` image/file upload & download with BLAKE3 dedup + thumbnails, channels, threads, reactions, pins, and Ed25519 challenge-response auth.
- **Client Core (`kestrel-client-core`):** Headless state store, QUIC control connection with auto-reconnect, local SQLite cache, unread counters, persisted favorites.
- **UI (`kestrel-ui` / GPUI):** Exact port of `docs/design-reference/kestrel-native-ui.html`:
  - `Host Sync` + `Sharp (4px)` theme tokens (`theme.rs`)
  - Always-open `212px` `All | Chat | Servers` rail with `34px` pictorial server icons
  - Channel & VC sidebar (`12px` categories, `13.5px` channels)
  - Full-bleed edge-to-edge hover message rows + top quick-react bar + image attachments
  - **Threads:** Thread title -> right-side Thread Drawer; `>` arrow -> inline Reddit-style dropdown branch
  - 2-tab Connect Server + Add Friend modal

**Exit Gate:** 4 friends chatting daily over self-hosted `kestrel-server` with image uploads, threads, and reactions; `cargo test --workspace` green.

---

## Milestone 2 — Encrypted QUIC Voice Calls (Weeks 3–6)
**Goal:** Replace Discord for daily voice calls with mandatory DAVE/MLS E2EE.

- **Crypto & Server MLS Coordinator (`kestrel-crypto`, `kestrel-server`):** Wire `davey` (client) + `openmls` server-side External Sender & Delivery Service coordinator for voice channel and DM group E2EE + safety number verification UI.
- **Transport (`kestrel-transport`):** `quinn` QUIC datagrams/streams for voice + room presence + server mic indicator.
- **Media (`kestrel-media`):** Windows WASAPI mic/playback (with device hot-plug handling) + Opus (In-Band FEC + PLC/DRED) + AEC + noise suppression + adaptive jitter buffer.
- **UI & Client Core:** Discord-style circular VC rows with flush `2px` green speaking rings, dead-center call control bar (`Mute / Deafen / Share / Leave`), and **persisted per-user volume & mute** in `client.sqlite`.

**Exit Gate:** 4+ friends in an E2EE voice call for 60 minutes with 5% simulated packet loss, zero echo, verified safety numbers.

---

## Milestone 3 — Multi-Stream Hardware Screen Sharing (Weeks 7–11)
**Goal:** Beat Discord & Fluxer on 1440p60 multi-stream watching and text clarity.

- **Video Display Probe First (`kestrel-ui` / `kestrel-media`):** Benchmark GPUI `RenderImage` throughput vs external D3D11/D3D12 shared surface interop (or child `HWND` swapchain) before writing the full stage renderer.
- **Media (`kestrel-media`):** Windows DXGI Desktop Duplication / WGC + per-app WASAPI audio loopback + **Windows Media Foundation (`IMFTransform`)** first (unified NVENC/AMF/QSV access) + OpenH264 software fallback & viewer codec negotiation.
- **Transport (`kestrel-transport`):** `moq-net` / `moq-transport` isolated per-stream QUIC tracks so 1–3+ simultaneous streams scale cleanly without degrading voice.
- **UI (`kestrel-ui`):** `Split`, `Theater`, and `Chat` (+ draggable Multi-Stream PiP) layouts, click-to-focus spotlight switching, right-click stream context menu (persisted `0–200%` per-stream volume, mute, audio route), and live transport telemetry inspector.

**Exit Gate:** 3 friends streaming simultaneously at 1080p60/1440p60 with < 50 ms glass-to-glass LAN latency and smooth GPU playback.

---

## Milestone 4 — Guest Voice Links, Optional P2P DMs & Pop-Out Windows (Weeks 12+)
- **Accountless Guest Voice:** Server-signed short-lived guest tokens + WebTransport/WebCodecs minimal web guest client.
- **Optional P2P 1-on-1 DMs:** `iroh` direct QUIC hole-punching for trusted friend calls with automatic relay fallback and IP-privacy toggle.
- **Native Multi-Window Stream Pop-Out:** Detach any watched stream into a separate hardware-accelerated Windows GPUI window.
- **Packaging & Auto-Updates:** Signed Windows installers via GitHub Releases (`cargo-dist`).
