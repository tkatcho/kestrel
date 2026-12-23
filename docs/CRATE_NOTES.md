# Kestrel Shared Agent Memory — Crate & API Notes

**Purpose:** Shared institutional memory across **Antigravity** and **Claude Code** agents.
Whenever an agent discovers a non-obvious crate API signature, version constraint, Windows/Linux CI quirk, or GPUI pattern, **append a concise 3–6 line entry here** in its PR so no teammate's agent wastes tokens rediscovering it.

---

## Workspace Baseline
- **Rust edition:** `2024` (verified on `rustc 1.100+`).
- **Workspace lints (`Cargo.toml`):**
  - `unsafe_code = "deny"`
  - `clippy::all = "deny"`
  - `clippy::unwrap_used = "deny"` (never `.unwrap()` outside `#[cfg(test)]`; even in tests, prefer `.expect("reason")` to keep lints quiet)
  - `clippy::dbg_macro = "deny"`
- **CI targets (`.github/workflows/ci.yml`):**
  - `windows-latest`: full `--workspace` (`fmt`, `clippy`, `test`)
  - `ubuntu-latest`: `kestrel-proto`, `kestrel-crypto`, `kestrel-transport`, `kestrel-server`, `kestrel-client-core` (`clippy`, `test`). Keep those 5 crates 100% Linux-compatible!

## Recommended Crate Stack (Verify Exact Versions on `crates.io` / Local Registry Before Coding)
- **SQLite:** `rusqlite` with `features = ["bundled", "modern_sqlite"]` (bundles SQLite + FTS5 cleanly on Windows without system DLL headaches). Always wrap blocking calls in `tokio::task::spawn_blocking` (or a single-writer thread/pool).
- **Ed25519 + AEAD:** `ed25519-dalek` (`rand_core`) + `chacha20poly1305` + `base64`.
- **QUIC (`quinn`):** `quinn` + `rustls` (`ring` crypto provider—explicitly install default provider via `rustls::crypto::ring::default_provider().install_default()` once at startup/tests if rustls panics on missing provider) + `rcgen` for zero-config self-signed dev certs.
- **Image thumbnails & blurhash:** `image` (default features disabled, enable `png`, `jpeg`, `webp`, `gif`) + `blurhash`. Run decode/resize/encode inside `tokio::task::spawn_blocking`.
- **GPUI (`crates/kestrel-ui`):** Zed's `gpui` API evolves rapidly. When adding `gpui` in `M1-07`, pin an exact git rev or crates.io version in `crates/kestrel-ui/Cargo.toml`, inspect its actual source in `~/.cargo/` before writing views, and record the pinned rev + key API notes below!

---

## Discovered Quirks (Agents: Append Below)

*(No entries yet — append dated notes as `### YYYY-MM-DD — <crate> (<task-id>)` when you solve a tricky API or compiler issue.)*
