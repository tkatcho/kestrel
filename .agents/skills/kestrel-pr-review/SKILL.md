---
name: kestrel-pr-review
description: >-
  Runs Kestrel's adversarial cross-model PR review checklist on a branch, git diff, or
  GitHub pull request (ideal for reviewing Claude Code PRs from Antigravity). Use when
  the user asks to review a PR, branch, or teammate's changes in Kestrel.
---

# Kestrel Cross-Model Adversarial PR Review

Use this skill to aggressively audit a teammate's PR or branch before merging into `main`.

## Steps

1. **Gather the diff & spec:**
   - Inspect the branch diff against `main` (`git diff main...<branch>` or `gh pr diff <num>`).
   - Identify the Task ID from the PR/branch and read its spec in `docs/specs/` plus `AGENTS.md` and the crate's `AGENTS.md`.
2. **Audit against Kestrel's 7 Critical Failure Modes:**
   - **Scope & Contract Drift:** Did the PR touch files outside `Allowed Paths`, edit `docs/TASKS.md` inside a feature branch (Refinery violation), or silently modify `crates/kestrel-proto` without a `*-00` contract task?
   - **Tokio Starvation:** Are any `rusqlite` queries, `blake3` hashes of large payloads, image decode/resize calls, capture loops, or codec calls running directly on async Tokio workers instead of `spawn_blocking` / dedicated OS threads?
   - **Storage Violations:** Are any raw image/attachment bytes stored inside SQLite instead of `BlobStore`? Are `SERVER_PRAGMAS_SQL` (`WAL`, `foreign_keys = ON`) applied?
   - **Security & Auth:** Can unauthenticated clients send chat/blob/voice frames? Are secret keys leaked in `Debug`/`tracing`? Are frame lengths capped before allocation? Is there any unencrypted E2EE fallback?
   - **Rust Safety & Lints:** Any `.unwrap()` in non-test code, undocumented `unsafe`, swallowed `Result` errors, or Linux-breaking Windows imports outside `#[cfg(target_os = "windows")]`?
   - **Test Honesty:** Do tests actually exercise real behavior and negative error paths, or did the agent mock away the thing being tested?
   - **UI Design Parity (`kestrel-ui` only):** Any hardcoded hex colors instead of `ThemeTokens`, gradients/glows (AI slop), red dots in DMs, or broken dual-thread (`>` inline vs title drawer) behavior?
3. **Run local verification if checked out:**
   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
4. **Deliver a concise verdict:**
   - Verdict: `APPROVE`, `REQUEST CHANGES`, or `BLOCKED`.
   - Group findings strictly into **Blocker** (must fix before merge), **Important** (fix or explain), and **Nit** (optional), citing exact `file:line` locations and concrete fixes.
