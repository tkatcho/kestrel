# <TASK-ID>: <Short Title>

- **Milestone:** M<X>
- **Crate(s):** `crates/<crate-name>`
- **Depends On:** `<TASK-IDs or None>`
- **Unblocks:** `<TASK-IDs>`
- **Branch Name:** `feat/<task-id-lowercase>-<slug>`

## Allowed Paths (Hard Scope Boundary)
Only create or modify files matching:
- `crates/<crate-name>/**`
- `docs/TASKS.md` (status update only)
- `docs/CRATE_NOTES.md` (optional quirk notes)
- *(List `Cargo.toml` ONLY if adding a workspace dependency explicitly listed below)*

## Goal
<2–4 sentences describing the concrete capability and why it exists.>

## Requirements
1. <Specific type, trait, module, or behavior>
2. <Specific edge case / error handling / concurrency invariant>
3. <Specific non-blocking / E2EE / cross-platform rule>

## Required Tests
- [ ] Unit test: `<what it proves>`
- [ ] Negative/error test: `<what invalid input returns Err(...)>`
- [ ] Headless integration test: `<end-to-end behavior proven in cargo test>`

## Verification Gates
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
