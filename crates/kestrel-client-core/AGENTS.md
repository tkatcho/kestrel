# crates/kestrel-client-core — Headless Client State & Cache Rules

`kestrel-client-core` owns all client state (`ClientStore`), async server sync (`ClientController`), and local persistence (`client.sqlite` + bounded LRU media cache).

## Hard Rules
1. **Zero `gpui` dependencies:** `kestrel-client-core` MUST stay 100% headless and compile/test cleanly on both Windows and Linux CI.
2. **All UI logic lives here, not in `kestrel-ui`:** Dual-thread UX (`side_thread_root` + `inline_expanded_threads`), multi-stream layout/focus state, unread counters, persisted per-user stream volume (`0..=200%`) & mute state, drafts, and optimistic message sending belong in `kestrel-client-core`.
3. **Never block Tokio worker threads:** Local `client.sqlite` and LRU media cache I/O must use `tokio::task::spawn_blocking` or async file I/O.
4. **Drive through `ControlTransport`:** Client networking must be testable against both `InMemoryClientTransport` (instant deterministic unit tests) and real `quinn` QUIC transport (M1 E2E tests).
5. **No plaintext private keys on disk:** Keep Ed25519 key storage behind a `KeyStore` trait (OS keychain / Windows Credential Manager in production, in-memory/temp file implementation for headless tests).
