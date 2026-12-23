---
name: kestrel-swarm-lead
description: >-
  Coordinates a parallel Antigravity swarm (/teamwork) across multiple READY Kestrel
  tasks or non-overlapping modules using isolated share workspaces. Use when the user
  asks to throw multiple agents or a swarm at Kestrel in parallel.
---

# Kestrel Parallel Swarm Coordinator

Use this skill when orchestrating multiple Antigravity workers in parallel on Kestrel.

## Pre-Flight Check

1. Read `docs/TASKS.md` and identify all currently `READY` tasks.
2. **Never parallelize across an unmet `kestrel-proto` contract blocker:**
   - If a milestone's `*-00` contract task (`M1-00`, `M2-00`, `M3-00`) is not `DONE`, finish and merge `*-00` FIRST before spawning Wave 1 workers.
3. **Guarantee zero file overlap between concurrent workers:**
   - Each worker owns ONE task ID (or one disjoint crate/module set).
   - Never assign two editing workers to overlapping files. Note: `M1-02` (`sqlite_store.rs`) and `M1-03` (`media_ingest.rs`) both touch `crates/kestrel-server/Cargo.toml` and `src/lib.rs` — prefer sequencing `M1-02` -> `M1-03` in Lane A, or explicitly instruct workers not to edit each other's modules and let the coordinator merge the 2-line `Cargo.toml`/`lib.rs` diff.
   - **Refinery Rule:** Explicitly forbid workers from editing `docs/TASKS.md`. ONLY the coordinator updates `docs/TASKS.md` on `main` after landing branches.

## Swarm Topology

- Spawn **1 implementer worker per `READY` task** using `workspace: "share"` so each worker gets an isolated working copy and its own branch (`feat/<task-id>-<slug>`).
- In each worker's brief, explicitly include:
  1. Task ID and spec path (`docs/specs/<TASK-ID>-*.md`)
  2. Crate rules path (`AGENTS.md` + `crates/<crate>/AGENTS.md`) and `docs/CRATE_NOTES.md`
  3. Exact `Allowed Paths` (explicitly excluding `docs/TASKS.md`)
  4. Stop Rules + Mandatory exit gate (`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`)
- Optionally spawn 1 **reviewer/verifier worker** (`workspace: "inherit"`) using `kestrel-pr-review` to audit each worker's branch before landing it.

## Landing Order (Refinery Phase)

1. Review each worker's diff against its spec, `Allowed Paths`, and empirical test proof.
2. Merge clean branches one by one (re-running `scripts/check.ps1` / `scripts/check.sh` after each merge, or leaving each on its own PR branch if teammates are reviewing on GitHub).
3. Update `docs/TASKS.md` once on `main` so merged tasks flip to `DONE` and newly unblocked Wave 2/3 tasks flip from `BLOCKED` to `READY`.
