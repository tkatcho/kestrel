# <TASK-ID>: <Short Title>

- **Milestone:** M<X>
- **Crate(s):** `crates/<crate-name>`
- **Depends On:** `<TASK-IDs or None>`
- **Unblocks:** `<TASK-IDs>`
- **Branch Name:** `feat/<task-id-lowercase>-<slug>`

## Allowed Paths (Hard Scope Boundary)
Only create or modify files matching:
- `crates/<crate-name>/**`
- `docs/CRATE_NOTES.md` (optional quirk notes — append only at bottom)
- *(List `Cargo.toml` ONLY if adding a workspace dependency explicitly listed below)*
- *(Do NOT edit `docs/TASKS.md` in feature branches — the coordinator/merger updates `docs/TASKS.md` on `main` right after merge to prevent parallel PR merge conflicts.)*

## Goal
<2–4 sentences describing the concrete capability and why it exists.>

## Requirements
1. <Specific type, trait, module, or behavior>
2. <Specific edge case / error handling / concurrency invariant>
3. <Specific non-blocking / E2EE / cross-platform rule>

## Done Check & Empirical Proof
- [ ] Unit test: `<what it proves>`
- [ ] Negative/error test: `<what invalid input returns Err(...)>`
- [ ] Headless integration test: `<end-to-end behavior proven in cargo test>`
- [ ] Proof artifact in PR summary: exact test command output + edge cases exercised (never claim done from "it compiles").

## Stop Rules
- If blocked by a missing type/trait in `crates/kestrel-proto`, STOP and report the exact gap instead of editing `kestrel-proto` or hacking around it.
- If a fix attempt fails twice with the same compiler/API error, re-read the crate source in `~/.cargo/registry/src/` instead of guessing.

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
