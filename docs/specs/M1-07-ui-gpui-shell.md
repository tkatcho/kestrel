# M1-07: Native Windows GPUI App Shell, Rail & Channel Sidebar

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-ui`
- **Depends On:** `M1-00`
- **Unblocks:** `M1-08`
- **Branch Name:** `feat/m1-07-ui-gpui-shell`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-ui/**`
- `docs/TASKS.md` (status update only)
- `docs/CRATE_NOTES.md` (mandatory: record pinned `gpui` version/rev and API notes!)

## Goal
Enable `gpui` in `crates/kestrel-ui` and build the native Windows desktop shell matching the locked Kestrel design system (`docs/design-reference/kestrel-native-ui.html` + `crates/kestrel-ui/src/theme.rs`): the always-open `212px` `All | Chat | Servers` rail, the `232px` channel & VC sidebar, top header bar, and theme/appearance controls.

## Requirements
1. **Pin & Document `gpui` (`Cargo.toml` + `docs/CRATE_NOTES.md`):**
   - Enable `gpui` cleanly in `crates/kestrel-ui/Cargo.toml` (inspect actual `gpui` API in `~/.cargo` before writing components; log exact version/rev & quirks in `docs/CRATE_NOTES.md`).
   - Ensure `cargo test -p kestrel-ui` remains 100% headless-safe on Windows CI (pure view-model / token conversion tests run without requiring a GPU/display).
2. **Token Bridge (`src/theme.rs`):**
   - Add helper conversions from `RgbaHex` to `gpui::Rgba` / `gpui::Hsla` so every widget pulls colors & metrics exclusively from `ThemeTokens` (zero hardcoded hex values in widgets).
   - Default locked baseline: `ThemeId::HostSync`, `AccentId::Copper` (`#E07B47`), `RadiusPreset::Sharp` (`4px`), `Density::Cozy`.
3. **App Shell Layout (`src/views/`):**
   - **Left Rail (`212px` always open):**
     - Segmented filter tabs: `All | Chat | Servers` wired to `ClientStore::rail_tab`.
     - Bigger `34px` pictorial server icons (`6px` radius in Sharp mode).
     - Small mic icon indicator for servers with active voice (NEVER red dot + active count).
     - DMs list with **zero red dots** (clean muted unread indicators only).
     - Bottom `+ Connect Server / Add Friend` trigger button & user status dock.
   - **Channel & VC Sidebar (`232px`):**
     - Server header + collapsible categories (`12px`) vs channel rows (`13.5px`), crisp `1px` hairline borders, unified stroke icons.
     - Voice channel rows with circular `26px` avatars and flush `2px` green speaking rings.
   - **Main Content Frame:** Header bar (channel name, topic, search box placeholder, thread drawer toggle) + empty/placeholder slot for `M1-08` chat feed.
   - **Theme / Appearance Switcher:** Lets user live-switch Theme (`Host Sync / Charcoal / Paper`), Accent (`Copper / Slate / Sage / Rose / Sand`), Radius (`Sharp / Studio / Soft`), and Density (`Cozy / Compact`).
4. **Zero AI Slop:** Strictly obey `crates/kestrel-ui/AGENTS.md` (no gradients, no glow shadows, sentence case copy, crisp 1px borders).

## Required Tests
- [ ] `ThemeTokens` -> GPUI color conversion unit test (verifies Copper `#E07B47`, Host Sync `#1B1C20`, alpha channel accuracy).
- [ ] Headless view-model tests for `RailTab` filtering (`All`, `Chat`, `Servers`) and channel sidebar selection state.
- [ ] `cargo build -p kestrel-ui` succeeds cleanly on Windows with zero warnings.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
