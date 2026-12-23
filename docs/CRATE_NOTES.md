# Kestrel Shared Agent Memory — Crate & API Notes

**Purpose:** Shared institutional memory across **Antigravity** and **Claude Code** agents.
Whenever an agent discovers a non-obvious crate API signature, version constraint, Windows/Linux CI quirk, or GPUI pattern, **append a concise 3–6 line entry at the bottom** in its PR so no teammate's agent wastes tokens rediscovering it.

---

## Workspace Baseline
- **Rust edition:** `2024` (verified on `rustc 1.100.1`).
- **`Cargo.lock` is committed:** Keep `Cargo.lock` tracked in git so Windows, Linux, CI (`Swatinem/rust-cache@v2`), and parallel worktrees resolve identical dependency versions.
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
- **GPUI (`crates/kestrel-ui`):** Standalone `gpui` on crates.io is **`0.3.x`** (`zed-industries/gpui`). When adding `gpui` in `M1-07`, pin an exact version/rev in `crates/kestrel-ui/Cargo.toml` + commit `Cargo.lock`, inspect its actual source in `~/.cargo/registry/src/` before writing views, evaluate whether to pair with a widget kit (e.g. `gpui-component`) for multi-line IME text inputs/modals, and record API notes below!
- **GPUI Video Surfaces on Windows (M3 Risk Note):** Stock `gpui` renders `RenderImage` from CPU-side BGRA buffers and does not yet ship a stable public zero-copy D3D11/NV12 external texture API on Windows. Always run an M3 probe benchmarking `RenderImage` upload throughput vs shared D3D11/12 surface interop (or a native child `HWND` swapchain) before building the M3 stage renderer.
- **DAVE / MLS E2EE (M2 Note):** `davey` (`Snazzah/davey`, built on `openmls`) implements the **client** side of Discord's DAVE protocol. In M2, `kestrel-server` must also implement the voice gateway's **MLS External Sender & Delivery Service** coordinator (generating the external-sender keypair, broadcasting credentials, sequencing commits/welcomes, and driving epoch transitions).
- **Media-over-QUIC (M3 Note):** There is no `moq-rs` crate on crates.io. The Rust MoQ ecosystem lives under **`moq-net`** (renamed from `moq-lite`), **`moq-transport`** (IETF MoQT), and **`moq-native`** (all built on `quinn`).
- **Windows Hardware Video Codecs (M3 Note):** Prefer **Windows Media Foundation (`IMFTransform`)** first so NVENC, AMF, and Intel QSV all work behind one unified Windows API, with `openh264` software fallback, rather than integrating three vendor SDKs separately in M3.

---

## Discovered Quirks (Agents: Append Below)

*(No entries yet — append dated notes as `### YYYY-MM-DD — <crate> (<task-id>)` when you solve a tricky API or compiler issue.)*
