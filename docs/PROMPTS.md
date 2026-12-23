# Throw-Agents-at-Kestrel Prompt Cheat Sheet

Copy-paste one line. The repo's `AGENTS.md`, `CLAUDE.md`, `docs/PLAYBOOK.md`, `docs/TASKS.md`, `docs/specs/`, `.agents/skills/`, and `.claude/commands/` handle everything else automatically.

> **Workspace Root Tip (Antigravity):** Always open `kestrel/` (or `kestrel-wt-M1-XX/`) directly as your workspace root — never a parent folder — so Antigravity auto-loads `.agents/skills/` and `AGENTS.md`.

---

## Step 0 — What Do We Build Right Now?

1. **First PR (1 person, ~10 min):** Land **`M1-00`** (`kestrel-proto` contract) and merge it to `main`.
2. **Immediately after `M1-00` merges (Wave 1 — 4 zero-conflict lanes in parallel!):**
   - Friend A (Claude Code): `M1-01` (`kestrel-crypto`), then `M1-02` (`kestrel-server` SQLite) -> `M1-03` (`kestrel-server` thumbnails)
   - Friend B (Claude Code): `M1-04` (`kestrel-transport` `quinn` QUIC + `BlobTransport`), then `M1-06` (`kestrel-client-core`)
   - You (Antigravity): `M1-07` (`kestrel-ui` GPUI `0.3` shell) — or launch a `/teamwork` swarm across any unclaimed `READY` tasks!

---

## For You (Antigravity)

Open `kestrel/` (or a worktree) in Antigravity and paste any of these:

- **Build a specific task:**
  > `Build M1-00 following AGENTS.md and docs/specs/M1-00-proto-contract.md.`
- **Just go pick the next ready task:**
  > `Check docs/TASKS.md, pick the next READY task for kestrel-ui, and build it end-to-end.`
- **Long autonomous grind (doesn't stop until all tests pass):**
  > `/goal Build M1-07 end-to-end and keep iterating until cargo fmt, clippy -D warnings, and cargo test --workspace all pass.`
- **Throw a parallel swarm at multiple READY tasks at once:**
  > `/teamwork Read docs/TASKS.md and use the kestrel-swarm-lead skill to implement all currently READY tasks in parallel using isolated share workspaces, plus a reviewer worker.`
- **Review a friend's Claude PR (cross-model review):**
  > `Review PR #12 (or branch feat/m1-02-server-sqlite-store) using the kestrel-pr-review skill.`
- **Expand an M2/M3/M4 task into a spec before coding:**
  > `Read docs/TASKS.md and docs/specs/TEMPLATE.md, then write the full spec for M2-00.`

---

## For Your Friends (Claude Code)

### 1. Spin up an isolated worktree (1 command)
```powershell
# Windows PowerShell
.\scripts\new-worktree.ps1 M1-02 sqlite-store
cd ..\kestrel-wt-M1-02
claude
```
```bash
# macOS / Linux / Git Bash
./scripts/new-worktree.sh M1-02 sqlite-store
cd ../kestrel-wt-M1-02
claude
```

### 2. Type one built-in slash command inside Claude Code
- **See what's ready to grab right now:**
  > `/kestrel-status`
- **Build a specific task automatically:**
  > `/kestrel-work M1-02`
- **Or just grab the next ready task for a crate:**
  > `/kestrel-work kestrel-server`
- **Review Tristan's Antigravity PR (cross-model review):**
  > `/kestrel-review 15` *(or `/kestrel-review feat/m1-07-ui-gpui-shell`)*
- **Expand a future M2–M4 task into a spec:**
  > `/kestrel-spec M2-01`

### 3. Open PR & cross-review
- Push the worktree branch (`git push -u origin HEAD`) and open a PR into `main`.
- **Golden rule:** Antigravity reviews Claude's PRs; Claude reviews Antigravity's PRs.
- Once merged, the merger flips the task to `DONE` in `docs/TASKS.md` directly on `main` (never inside feature branches!) and flips newly unblocked tasks to `READY`, then everyone pulls `main` and grabs the next wave!
