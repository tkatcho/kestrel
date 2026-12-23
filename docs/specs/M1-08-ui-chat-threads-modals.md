# M1-08: GPUI Chat Feed, Dual-Thread UX, Attachments & Connect Modal

- **Milestone:** M1 (Usable Native Self-Hosted Chat)
- **Crate(s):** `crates/kestrel-ui`
- **Depends On:** `M1-06`, `M1-07`
- **Unblocks:** M1 daily dogfooding with friends!
- **Branch Name:** `feat/m1-08-ui-chat-threads-modals`

## Allowed Paths (Hard Scope Boundary)
- `crates/kestrel-ui/**`
- `docs/CRATE_NOTES.md` (optional — append only)
- *(Do NOT edit `docs/TASKS.md` in feature branches; the merger updates `docs/TASKS.md` on `main` after merge.)*

## Goal
Wire `kestrel-ui` to `kestrel-client-core`'s `ClientController` so friends can connect to a self-hosted `kestrel-server`, chat in real time, upload & view image attachments, react, and use Kestrel's signature Dual-Thread UX.

## Requirements
1. **Chat Feed (`src/views/chat_feed.rs`):**
   - Full-bleed edge-to-edge hover message rows with `42px` circular avatars (`28px` in Compact), author display name resolved from `ClientStore.users` (graceful fallback to short ID if unknown), tabular timestamp, and `14.5px` / `21px` body text.
   - Floating top-right quick-react bar on hover (quick emojis, Reply, Open Thread, Pin, Copy).
   - Reaction pills underneath messages wired to `ClientController::toggle_reaction`.
   - Message composer at bottom with Shift+Enter newline, Enter send, draft persistence (`client.sqlite`), and file/image attach button wired to `ClientController::upload_attachment`.
2. **Image Attachments & Blurhash:**
   - Render attachment frames sized from `AttachmentMeta.width`/`height` so chat scroll NEVER jumps while thumbnails download.
   - Show decoded blurhash/placeholder until `thumb_hash` loads via `ClientController::fetch_blob_cached` (LRU disk cache -> QUIC blob stream); click image to open clean lightbox preview.
3. **Signature Dual-Thread UX (`src/views/threads.rs`):**
   - Messages with replies display a compact thread pill (`> N replies · Thread title`).
   - **Clicking the `>` arrow** toggles `ClientStore::toggle_inline_thread(msg_id)`, expanding replies inline directly in the chat feed under a collapsible Reddit-style vertical tree rail.
   - **Clicking the thread title** calls `ClientStore::open_side_thread(msg_id)`, opening the right-side Thread Drawer (`280px+`) with its own reply composer.
4. **2-Tab Connect Server + Add Friend Modal (`src/views/connect_modal.rs`):**
   - Tab 1 (**Connect Server**): host:port address, optional server join code (`join_code`), optional TLS fingerprint / dev mode toggle, username/display name -> connects via `QuicClientTransport` + `ClientController`.
   - Tab 2 (**Add Friend**): displays local Ed25519 public key / copyable invite code and input field to save a friend's Ed25519 identity key into `client.sqlite`'s `local_friends` table via `ClientController::add_local_friend` (M1 local friend book — live E2EE DM transport wires in M2/M4; do NOT invent ad-hoc DM wire frames in M1).
5. **Channel Search Overlay:** Hook header search box to `ClientController::search_messages` (FTS5) and jump to selected message.

## Required Tests
- [ ] Headless view-model test verifying clicking `>` toggles inline branch independently of opening/closing the right-side Thread Drawer.
- [ ] Headless test verifying composer draft load/save and attachment dimension aspect-ratio clamping (zero NaN/overflow for extreme aspect ratios).
- [ ] `cargo build -p kestrel-ui` + `cargo clippy --workspace --all-targets -- -D warnings` pass cleanly.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
