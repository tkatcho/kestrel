# CLAUDE.md — Claude Code Entrypoint for Kestrel

@AGENTS.md

## Claude Code Quick Commands (Checked into `.claude/commands/`)

This repo ships built-in slash commands for Claude Code so you can throw agents straight at Kestrel:

- `/kestrel-status` — Inspect `docs/TASKS.md` and show which tasks are `READY`, `BLOCKED`, or `IN REVIEW`, plus the exact `git worktree` command to start.
- `/kestrel-work [TASK-ID or crate]` — Pick a task (or the next `READY` task for a crate), read its spec in `docs/specs/` + `docs/CRATE_NOTES.md`, implement strictly inside its allowed crate, run `fmt` + `clippy` + `test`, and prepare the PR summary.
- `/kestrel-review [PR# or branch]` — Run Kestrel's adversarial cross-model PR review checklist (ideal for reviewing Antigravity-authored PRs).
- `/kestrel-spec <TASK-ID>` — Expand a roadmap task from `docs/TASKS.md` into a full spec file under `docs/specs/`.

## Parallel Worktree Rule (Claude Code + Agent Teams)

Always isolate each task in its own git worktree before editing:
```bash
# PowerShell (Windows)
.\scripts\new-worktree.ps1 M1-02 sqlite-store

# Bash (macOS / Linux / Git Bash)
./scripts/new-worktree.sh M1-02 sqlite-store
```

If your Claude client does not automatically expand `@AGENTS.md`, **read `AGENTS.md`, `docs/TASKS.md`, `docs/ARCHITECTURE.md`, and `docs/CRATE_NOTES.md` before modifying any code.**
