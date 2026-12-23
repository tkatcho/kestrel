# /kestrel-work — Autonomous Task Runner for Claude Code

Target argument (optional): `$ARGUMENTS` (a Task ID like `M1-02`, a crate name like `kestrel-server`, or empty to pick the next `READY` task).

Follow this exact procedure:

1. **Read `AGENTS.md` and `docs/TASKS.md`.**
   - If `$ARGUMENTS` is a Task ID (e.g., `M1-02`), verify every task in its `Depends On` column is `DONE`. If blocked, stop immediately and tell the user which blocker must land first.
   - If `$ARGUMENTS` is a crate name or empty, select the highest-priority `READY` task matching it.
2. **Load full context before editing anything:**
   - Read `crates/<crate>/AGENTS.md`.
   - Read `docs/specs/<TASK-ID>-*.md` (if missing for M2–M4, stop and suggest running `/kestrel-spec <TASK-ID>` first).
   - Read `docs/CRATE_NOTES.md` for known API quirks.
   - If working in `crates/kestrel-ui`, also read `crates/kestrel-ui/src/theme.rs` and `docs/design-reference/kestrel-native-ui.html`.
3. **Check git branch isolation:**
   - Run `git branch --show-current` and `git status -s`.
   - NEVER commit on `main`. If on `main`, create the branch specified in the spec (`git checkout -b feat/...`) before making edits.
4. **Inspect real crate APIs before coding:**
   - Verify exact dependency signatures in `Cargo.toml`, `cargo doc --no-deps`, or `~/.cargo/registry/src/` instead of guessing.
5. **Implement strictly inside the spec's `Allowed Paths`:**
   - Obey all hard rules: zero `.unwrap()` in non-test code, zero `unsafe` (except FFI-isolated `kestrel-media` wrappers with `// SAFETY:`), no blocking calls on Tokio workers, no raw bytes in SQLite, keep Linux + Windows CI green.
6. **Write every required test & loop until all 3 gates pass:**
   ```bash
   cargo fmt --all
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
7. **Refinery Rule, memory & PR summary:**
   - Do **NOT** edit `docs/TASKS.md` inside your feature branch (to prevent parallel PR merge conflicts; the merger updates `docs/TASKS.md` on `main` right after merge).
   - Append any newly discovered crate API quirk to the bottom of `docs/CRATE_NOTES.md`.
   - Output a clean PR summary with empirical proof (Task ID, branch, files changed, exact test output, downstream tasks unblocked).
