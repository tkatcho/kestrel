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
   - Never assign two editing workers to overlapping files (for example, `M1-02` owns `sqlite_store.rs` and `M1-03` owns `media_ingest.rs`—safe to parallelize only if their briefs forbid touching each other's files and `lib.rs` exports are merged cleanly by the coordinator).

## Swarm Topology

- Spawn **1 implementer worker per `READY` task** using `workspace: "share"` so each worker gets an isolated working copy and its own branch (`feat/<task-id>-<slug>`).
- In each worker's brief, explicitly include:
  1. Task ID and spec path (`docs/specs/<TASK-ID>-*.md`)
  2. Crate rules path (`AGENTS.md` + `crates/<crate>/AGENTS.md`) and `docs/CRATE_NOTES.md`
  3. Exact `Allowed Paths`
  4. Mandatory exit gate (`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`)
- Optionally spawn 1 **reviewer/verifier worker** (`workspace: "inherit"`) using `kestrel-pr-review` to audit each worker's branch before landing it.

## Landing Order

1. Review each worker's diff against its spec and `Allowed Paths`.
2. Merge clean branches one by one (or leave each on its own PR branch if teammates are reviewing on GitHub).
3. Update `docs/TASKS.md` statuses so newly unblocked Wave 2/3 tasks flip from `BLOCKED` to `READY`.
