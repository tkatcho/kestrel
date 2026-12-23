# crates/kestrel-proto — Contract-First Rules

`kestrel-proto` is the **frozen shared contract** for the entire Kestrel workspace. Every other crate compiles against it.

## Hard Rules
1. **Zero runtime I/O:** Never add `tokio` runtime I/O, `rusqlite`, `quinn`, `gpui`, or filesystem access here. Keep dependencies minimal (`serde`, `serde_json`, `bytes`, `chrono`, `uuid`, `thiserror`, `async-trait`).
2. **Small, standalone PRs only:** Never bundle `kestrel-proto` edits inside a server, transport, or UI feature PR. Land contract changes in dedicated `M*-00` PRs first so all parallel agents compile against the same types.
3. **Wire & schema tests are mandatory:**
   - Every new `ClientFrame` / `ServerFrame` variant must have a `serde_json` round-trip unit test.
   - Any SQLite schema change in `src/storage.rs` must remain valid SQLite (WAL + FTS5 + `FOREIGN KEY` constraints) and keep raw media bytes out of SQLite.
4. **Preserve existing trait ergonomics:** All async traits must stay `Send + Sync` so both `quinn` and `InMemoryClientTransport` implementations remain drop-in compatible.
