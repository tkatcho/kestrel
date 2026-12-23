# /kestrel-status — Live Kestrel Task Board & Next Action Recommender

1. Read `docs/TASKS.md` and run `git branch -a` + `git status -s` (and `gh pr list` if `gh` is available).
2. Summarize the current state concisely in a table:
   - **Currently `READY` (can throw agents at immediately)** — list Task ID, crate, spec path, and exact worktree command (`./scripts/new-worktree.sh <ID> <slug>` or `.\scripts\new-worktree.ps1 <ID> <slug>`).
   - **Currently `IN PROGRESS` / `IN REVIEW`** — list branch/PR and whether it needs cross-model review.
   - **Next Wave (`BLOCKED`)** — show which single task(s) will unblock the most parallel work next.
3. Recommend an immediate 1-line assignment for each team member (zero file overlap).
