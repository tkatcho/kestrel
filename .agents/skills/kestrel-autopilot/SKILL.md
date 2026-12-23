---
name: kestrel-autopilot
description: >-
  Autonomously selects, implements, tests, and prepares a PR for a Kestrel roadmap task
  from docs/TASKS.md. Use when the user asks to work on Kestrel, build a task ID (like
  M1-00 or M1-07), pick the next ready task, or implement a crate feature.
---

# Kestrel Autopilot

Follow this exact procedure whenever told to work on a Kestrel task or pick the next ready task.

## Steps

1. **Resolve the target task:**
   - Read `docs/TASKS.md`.
   - If the user gave a Task ID (e.g., `M1-02`), check its `Depends On` column. If any dependency is not `DONE`, stop and tell the user which blocker task must merge first (and offer to build the blocker instead).
   - If the user asked to "pick the next task" (optionally for a specific crate), pick the highest-priority `READY` task matching their crate.
2. **Load all context before editing:**
   - Read `AGENTS.md` and `crates/<assigned-crate>/AGENTS.md`.
   - Read the task spec in `docs/specs/<TASK-ID>-*.md`. If no spec file exists yet (for M2–M4 tasks), generate one from `docs/specs/TEMPLATE.md`, write it to `docs/specs/`, and confirm scope if ambiguous.
   - Read `docs/CRATE_NOTES.md` for pinned dependency versions and known API quirks.
   - If touching `crates/kestrel-ui`, also inspect `crates/kestrel-ui/src/theme.rs` and `docs/design-reference/kestrel-native-ui.html`.
3. **Ensure branch isolation:**
   - Run `git status -s` and `git branch --show-current`.
   - Never commit on `main`. If currently on `main`, create and switch to the spec's branch name (`git checkout -b <branch-name>`).
4. **Inspect real dependencies first:**
   - Before writing code against external crates (`gpui`, `quinn`, `rusqlite`, `ed25519-dalek`, `moq-net`, `moq-transport`, `davey`, `openmls`), verify their real APIs in `Cargo.toml`, `cargo doc --no-deps`, or `~/.cargo/registry/src/`.
5. **Implement strictly inside Allowed Paths:**
   - Do not modify files outside the spec's `Allowed Paths`.
   - Respect all Rust invariants: zero `.unwrap()` in non-test code, zero `unsafe` (unless FFI-isolated in `kestrel-media` with `// SAFETY:`), no blocking I/O on Tokio worker threads, no raw bytes in SQLite.
6. **Write every required test & run mandatory gates:**
   - Implement all unit, negative, and headless integration tests listed in the spec.
   - Run:
     ```bash
     cargo fmt --all
     cargo fmt --all -- --check
     cargo clippy --workspace --all-targets -- -D warnings
     cargo test --workspace
     ```
   - Loop until all 3 commands exit 0 cleanly.
7. **Respect the Refinery Rule & update agent memory:**
   - Do **NOT** edit `docs/TASKS.md` inside a feature branch (parallel branches editing `TASKS.md` cause merge conflicts; the coordinator/merger updates `docs/TASKS.md` on `main` after merge).
   - If you hit and resolved any tricky dependency API quirk, append a concise note to the bottom of `docs/CRATE_NOTES.md`.
   - If blocked by a missing `kestrel-proto` contract type or repeating the same error twice, STOP and report the blocker cleanly instead of hacking around it.
8. **Report PR-ready summary with empirical proof:**
   - Summarize: Task ID, branch, files changed, tests added/passing (with exact command output, never just "it compiles"), any `CRATE_NOTES.md` additions, and which downstream tasks this unblocks.
