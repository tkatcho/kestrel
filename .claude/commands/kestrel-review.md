# /kestrel-review — Cross-Model Adversarial PR Review for Claude Code

Target argument: `$ARGUMENTS` (a PR number, branch name, or empty to review `git diff main...HEAD`).

Run an adversarial review of this change (especially valuable when reviewing Antigravity-authored PRs):

1. **Inspect the diff & load the spec:**
   - Load the diff (`gh pr diff <num>` or `git diff main...<branch>`).
   - Identify the Task ID and read `docs/specs/<TASK-ID>-*.md`, `AGENTS.md`, and `crates/<crate>/AGENTS.md`.
2. **Audit every failure mode:**
   - **Scope & Contract Drift:** Did it touch files outside `Allowed Paths`, edit `docs/TASKS.md` inside a feature branch (Refinery violation), or modify `kestrel-proto` without a `*-00` contract task?
   - **Tokio Blocking:** Are SQLite queries, BLAKE3 blob hashing, image thumbnailing, capture, or encoding running on Tokio worker threads instead of `spawn_blocking` / OS threads?
   - **Storage Invariants:** Are raw media bytes kept strictly out of SQLite (`BlobStore` only)? Are WAL + `foreign_keys = ON` enabled?
   - **Auth & Security:** Are unauthenticated frames rejected? Are frame sizes capped before allocation? Are secrets redacted from `Debug`/logs? Is there any E2EE bypass?
   - **Rust & CI Discipline:** Any non-test `.unwrap()`, undocumented `unsafe`, swallowed errors, or Linux-breaking Windows imports outside `#[cfg(target_os = "windows")]`?
   - **Real Tests:** Do tests prove real end-to-end and negative-path behavior without faking assertions?
   - **UI Parity (`kestrel-ui`):** Any hardcoded hex colors, gradients/glows (AI slop), red dots in DMs, or broken dual-thread UX?
3. **Run verification gates if checked out locally:**
   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
4. **Output Verdict (`APPROVE` / `REQUEST CHANGES` / `BLOCKED`):**
   - Separate findings into **Blocker**, **Important**, and **Nit**, citing exact `file:line` and concrete fixes.
