# Kestrel Operator Playbook — Prompting, Context Engineering & Multi-Agent Swarming

This playbook codifies **how humans direct AI agents (Antigravity + Claude Code)** to build a large Rust systems project like Kestrel without drowning in AI slop, context rot, or merge chaos.

It synthesizes five battle-tested agentic engineering frameworks and maps every principle directly onto Kestrel's workflow:
- **Lauren Tan (`@poteto`)** — *"All Code Is Slop (Except Mine)"*, the **Trust Pyramid**, `pstack`, **Goal + Done Check + Empirical Proof**, Stop Rules, and **Environment Hardening**.
- **Dex Horthy / HumanLayer** — **RPI (Research -> Plan -> Implement)**, **Frequent Intentional Compaction**, staying out of the **40–60% "Dumb Zone"**, and *12-Factor Agents*.
- **Anthropic** — *Building Effective Agents* (Workflows vs. Agents; Orchestrator-Workers; Evaluator-Optimizer) & *Effective Context Engineering* (Context Rot, Attention Budgets, Progressive Disclosure).
- **Geoffrey Huntley** — **Ralph Wiggum Loops** (fresh contexts + durable external state) & **Backpressure**.
- **Steve Yegge (*Gas Town*)** — **Horizontal Swarming Topology** (Coordinator, isolated worktree Workers, Monitor/Witness, and a serialized **Refinery/Merger**).

---

## 1. The Core Mental Model: Lauren Tan's Trust Pyramid

When an AI agent makes a mistake, the worst reflex is to add another angry paragraph to `AGENTS.md`. Natural-language prose is the **weakest, most fragile** layer of control. Instead, push every constraint as far **down** the Trust Pyramid as possible:

```text
                    /\
                   /  \       4. Prose Rules (AGENTS.md, prompts)
                  /____\         <- THINNEST layer. Keep tiny, atomic, stop-ruled.
                 /      \     3. Empirical Verification & Backpressure
                /________\       <- Real loopback QUIC tests, negative tests, UI proof.
               /          \   2. Static Analysis & Compiler Harness
              /____________\     <- Rust types, edition 2024, clippy -D, unwrap/unsafe deny.
             /              \ 1. Codebase & Architecture Design (STRONGEST)
            /________________\   <- Frozen kestrel-proto, 7 disjoint crates, clean traits.
```

**How Kestrel enforces all 4 layers:**
1. **Architecture Base:** `crates/kestrel-proto` is frozen before each wave; each crate has strict ownership so agents literally cannot corrupt sibling layers.
2. **Compiler Harness:** `Cargo.toml` enforces `unsafe_code = "deny"`, `clippy::all = "deny"`, `unwrap_used = "deny"`, `dbg_macro = "deny"`. CI runs on both Windows and Linux.
3. **Empirical Backpressure:** Agents cannot claim "done" from "it compiles." Every task spec defines negative error tests and real headless/loopback E2E tests (`scripts/check.ps1` / `scripts/check.sh`).
4. **Minimal Prose:** Root `AGENTS.md` + small per-crate `AGENTS.md` + progressive-disclosure skills (`.agents/skills/`) keep the agent's attention budget clean.

> **Environment Hardening Rule (Lauren Tan):** The *first* time an agent makes a mistake, fix it in the PR. The *second* time an agent makes the same mistake, **don't write a longer prompt** — add a compiler lint, a negative test, a trait constraint, or a 3-line quirk entry in `docs/CRATE_NOTES.md` so the mistake becomes mechanically impossible.

---

## 2. Context Engineering: Stay Out of the "Dumb Zone"

Every LLM has a finite **attention budget** (Anthropic / Dex Horthy). As a chat fills with raw compiler logs, massive file dumps, and trial-and-error retries, it enters the **40–60% "Dumb Zone"** where **context rot** sets in: recall degrades, instructions in `AGENTS.md` get ignored, and code quality collapses into slop.

### The RPI Loop (Research -> Plan -> Implement) Across Fresh Contexts
Never research, design, implement, and debug a complex feature in one giant conversation:

| Phase | Context State | Allowed Tools / Output | Human Leverage |
|---|---|---|---|
| **1. Research** | Fresh window (or `research` subagent) | Read-only. Inspect existing code + `~/.cargo/registry/src/` for real crate APIs. Output a compact note in `docs/CRATE_NOTES.md` or a 1–2k token summary. | Low time, prevents hallucinated APIs. |
| **2. Plan / Spec** | Fresh window | Produce or refine `docs/specs/<TASK-ID>-*.md` (using `TEMPLATE.md` or `/kestrel-spec`). Zero code edited. | **HIGHEST LEVERAGE (100x):** Fixing 1 line in a 40-line spec beats rewriting 2,000 lines of wrong Rust. |
| **3. Implement** | Fresh window + isolated git worktree | Execute the approved spec inside `Allowed Paths` until `scripts/check.ps1` passes with empirical proof. | Hands-off — backpressure drives the loop. |
| **4. Cross-Model Review** | Fresh window (opposite AI stack!) | Run `kestrel-pr-review` (Antigravity) or `/kestrel-review` (Claude Code) against the diff + spec. | Catches blind spots the author model missed. |

**When to Compact or Kill a Session:**
- If you're switching from `M1-00` to `M1-01` -> **always start a fresh conversation** (never carry old diffs forward).
- If an agent fails the same fix twice -> **stop**, inspect the real crate source, update `CRATE_NOTES.md`, and reset/compact.
- Use `/compact` only when mid-task and context is bloated with compiler noise; prefer a clean new chat between distinct tasks.

---

## 3. The Ideal Prompt Formula (Goal + Constraints + Done Check + Stop Rules)

Vague prompts (`"implement SQLite for kestrel-server"`) force *you* to act as the verifier and invite scope creep. Every prompt you give an agent should contain **five compact elements** (which Kestrel's specs already hold, so your chat prompt can stay 1–3 lines!):

```text
[1. Pointer]   Read AGENTS.md, crates/<crate>/AGENTS.md, docs/CRATE_NOTES.md, and docs/specs/<TASK-ID>-*.md.
[2. Goal]      Implement <TASK-ID> on branch feat/<id>-<slug>.
[3. Boundary]  Stay strictly inside Allowed Paths. Do NOT edit docs/TASKS.md or crates/kestrel-proto.
[4. DoneCheck] Prove every requirement with real unit + negative + headless integration tests;
               paste exact output of `.\scripts\check.ps1` (fmt + clippy -D + test) as proof.
[5. StopRule]  If blocked by a missing proto type or if the same API error fails twice,
               STOP and report the exact gap instead of hacking around it.
```

### Copy-Paste Prompt Templates by Mode

#### A. Research Spike (Before M1-07 GPUI, M2 DAVE, or M3 Video)
> `Research only — do NOT edit code. Inspect the latest crates.io/local source for <crate> (e.g., gpui 0.3 / davey / moq-net). Return a <=40-line summary of exact Cargo.toml features, key trait signatures, Windows gotchas, and whether we need any helper crate (like gpui-component).`

#### B. Spec Authoring (Before Any M2–M4 Task)
- **Antigravity:** `Read docs/TASKS.md, docs/CRATE_NOTES.md, docs/specs/TEMPLATE.md, and crates/kestrel-proto/src/. Draft docs/specs/M2-00-*.md with exact wire frames, Allowed Paths, Done Check, and Stop Rules. Do NOT write code yet — wait for my approval.`
- **Claude Code:** `/kestrel-spec M2-00`

#### C. Single-Task Execution (Standard Worktree Mode)
- **Antigravity (opened in `kestrel-wt-M1-02/`):** `Build M1-02 using kestrel-autopilot. Do not edit docs/TASKS.md. Stop if blocked by a contract gap.`
- **Claude Code (inside `kestrel-wt-M1-02/`):** `/kestrel-work M1-02`

#### D. Vertical Grind / Ralph Wiggum Loop (Hard Single Task Like `M1-07` or `M1-08`)
- **Antigravity:** `/goal Build M1-07 end-to-end following docs/specs/M1-07-ui-gpui-shell.md and docs/CRATE_NOTES.md. Loop until cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings, and cargo test --workspace all exit 0 with real headless tests passing.`

#### E. Horizontal Swarm (Parallel Wave Execution)
- **Antigravity (opened in `kestrel/`):** `/teamwork Read docs/TASKS.md and use kestrel-swarm-lead to implement all currently READY non-overlapping tasks in parallel using workspace:"share" workers (forbid workers from editing docs/TASKS.md), plus 1 reviewer worker running kestrel-pr-review on each completed branch before landing.`

#### F. Cross-Model Adversarial Review (Evaluator-Optimizer)
- **Antigravity reviewing Claude PR:** `Review PR #<N> using kestrel-pr-review. Be adversarial: verify Allowed Paths, Tokio spawn_blocking, SQLite invariants, auth/DoS bounds, and test honesty.`
- **Claude reviewing Antigravity PR:** `/kestrel-review <N>`

---

## 4. Swarming Ideology: Vertical Persistence vs. Horizontal Scaling

Big AI projects fail when people mix up two different scaling axes:

1. **Vertical Scaling (Geoffrey Huntley's Ralph Loop / Antigravity `/goal`):**
   - **1 agent, 1 hard task, tight deterministic backpressure.**
   - Best for: `M1-00` (contract), `M1-07` / `M1-08` (GPUI), `M1-09` (E2E exit gate), and M2/M3 hardware probes.
2. **Horizontal Scaling (Steve Yegge's Gas Town / Antigravity `/teamwork` + Claude Worktrees):**
   - **N parallel agents in isolated git worktrees**, separated cleanly by **zero-overlap file ownership**.
   - **Mandatory Operational Roles (don't skip #4!):**
     1. **Coordinator (You + `/teamwork` lead):** Picks `READY` tasks, checks dependencies, writes narrow briefs.
     2. **Workers (Isolated worktrees / `workspace: "share"`):** Own 1 task, stay in `Allowed Paths`, prove with backpressure, never touch the shared board.
     3. **Adversarial Reviewer (Opposite model):** Audits diffs against the 7 failure modes in `kestrel-pr-review`.
     4. **Refinery / Merger (Serialized!):** Merges **one green PR at a time** onto `main`, re-runs `scripts/check.ps1` after each merge, resolves any `Cargo.lock` refresh, and **is the ONLY actor that updates `docs/TASKS.md`** (`DONE` -> unblocks next wave to `READY`).

> **Golden Rule of Swarming:** Never parallelize *before* a shared contract (`M*-00`) is merged to `main`, and never let two workers edit the same file (`docs/TASKS.md`, `kestrel-proto`, or the same `Cargo.toml`/`lib.rs`).

---

## 5. Your End-to-End Kestrel Execution Roadmap (Step-by-Step Operator Guide)

Always open **`kestrel/`** (or **`kestrel-wt-<ID>/`**) directly as your workspace root in Antigravity so `.agents/skills/` and `AGENTS.md` auto-load.

### Phase 0: Pre-Flight (Done Once — Right Now)
- [x] `scripts/check.ps1` green on `main` (`fmt`, `clippy -D`, `test`).
- [x] `Cargo.lock` committed in git.
- [x] `M1-00` through `M1-09` specs complete with Refinery rules (no `TASKS.md` edits in feature branches).

### Milestone 1 — Usable Native Self-Hosted Chat (Target: Weeks 1–2)

| Wave | What Runs | How to Run It | Your Role (Human Architect / Refinery) |
|---|---|---|---|
| **Wave 0** | `M1-00` (`kestrel-proto`) | 1 agent on `feat/m1-00-proto-contract` (single task, ~15 min). | **Inspect the diff carefully!** Every wire frame, trait, and SQLite table here is the bedrock for all 9 remaining M1 tasks. Merge to `main`, then flip `M1-00` -> `DONE` and `M1-01, M1-02, M1-03, M1-04, M1-07` -> `READY` in `docs/TASKS.md`. |
| **Wave 1** | **4 parallel lanes:**<br>• Lane A1: `M1-01` (`kestrel-crypto`)<br>• Lane A2: `M1-02` (`kestrel-server` SQLite) -> then `M1-03` (`media_ingest.rs`)<br>• Lane B: `M1-04` (`kestrel-transport` `quinn` + `BlobTransport`)<br>• Lane C: **Research spike first** on `gpui 0.3` + widget lib, then `M1-07` (`kestrel-ui` shell) | Friends run Claude Code in `new-worktree.ps1` worktrees; you run Antigravity on `M1-07` (or `/teamwork` across unclaimed lanes). | Cross-model review each PR (Claude <-> Antigravity). Merge one by one (**Refinery**), run `scripts/check.ps1` after each merge, update `docs/TASKS.md` on `main`. Ensure `M1-07` records exact `gpui` rev & widget choice in `CRATE_NOTES.md`. |
| **Wave 2** | **2 parallel lanes:**<br>• `M1-05` (`kestrel-server` daemon + `--join-code` + RBAC + blob streams)<br>• `M1-06` (`kestrel-client-core` `ClientController` + `client.sqlite` + LRU cache) | 2 isolated worktrees or a 2-worker `/teamwork` swarm. | Cross-model review focusing heavily on **Tokio starvation**, **auth/RBAC enforcement**, and **bounded frame sizes**. Merge sequentially, flip `M1-08` and `M1-09` to `READY`. |
| **Wave 3** | **2 parallel lanes:**<br>• `M1-08` (`kestrel-ui` chat feed, dual-thread UX, lightbox, Connect/Friend modal)<br>• `M1-09` (**M1 Exit Gate:** real 2-client loopback QUIC E2E + restart persistence) | Antigravity `/goal` on `M1-08`; Claude Code on `M1-09`. | **Dogfood Gate:** Boot `kestrel-server --join-code <secret>` on a machine, launch `kestrel-ui` on 2–4 friends' PCs, verify chat + images + inline `>` threads + side Thread Drawer + restart persistence. Tag `v0.1.0-m1`! |

### Milestone 2 — Encrypted QUIC Voice Calls (Target: Weeks 3–6)
1. **Research Spike First (Fresh Window):** Inspect `davey` (`Snazzah/davey`) + `openmls` APIs (specifically the server-side **MLS External Sender & Delivery Service** coordinator!) and Windows WASAPI + Opus + AEC crates (`wasapi`, `audiopus`, `nnnoiseless`, `aec3`/`webrtc-audio-processing`). Append findings to `docs/CRATE_NOTES.md`.
2. **Hardware Probe First (`crates/kestrel-media/examples/`):** Write a `<150`-line mic-to-Opus-to-speaker loopback probe on real Windows hardware *before* wiring into `kestrel-client-core`.
3. **Spec -> Approve -> Wave Execution:** Run `/kestrel-spec` for `M2-00` -> `M2-04`, review every spec yourself (RPI Step 2!), land `M2-00` first, then fan out `M2-01` (crypto + server MLS), `M2-02` (QUIC datagram SFU), `M2-03` (audio DSP) in parallel, finishing with `M2-04` (VC UI + 5%-packet-loss E2E gate).

### Milestone 3 — Multi-Stream Hardware Screen Sharing (Target: Weeks 7–11)
1. **Two Mandatory Probes Before Spec Freeze (`M3-00`):**
   - **GPUI Video Display Probe:** Measure 3x 1080p60/1440p60 frame upload throughput in GPUI (`RenderImage` vs shared D3D11/D3D12 surface interop or child `HWND` swapchain). Decide the exact rendering path from empirical FPS/CPU numbers, not guesses.
   - **Windows Media Foundation (`IMFTransform`) + WGC + Per-App WASAPI Loopback Probe:** Verify HW encode/decode across your team's GPUs behind one unified Windows API (`IMFTransform`) + `openh264` fallback.
2. **Transport Note:** Use real crates (`moq-net` / `moq-transport` / `moq-native`), not the informal name `moq-rs`.
3. **Execute Wave 0 (`M3-00`) -> Wave 1 (`M3-01` media + `M3-02` MoQ SFU) -> Wave 2 (`M3-03` multi-stream UI + 3-stream E2E gate).**

### Milestone 4 — Guest Voice Links, Optional P2P DMs & Packaging (Target: Weeks 12+)
- All four tasks (`M4-01` WebTransport guest voice, `M4-02` `iroh` P2P DMs, `M4-03` GPUI multi-window pop-out, `M4-04` `cargo-dist` signed Windows installer) are largely independent and can run as a clean 4-lane swarm once specs are approved.

---

## 6. Quick Troubleshooting Decision Tree

| Symptom | Root Cause | Immediate Fix |
|---|---|---|
| Agent guesses wrong `gpui` / `quinn` / `rusqlite` method twice | Hallucinating outdated API from pretraining | Trigger **Two-Strike Rule**: force it to read `~/.cargo/registry/src/<crate>/src/`, log exact signature in `docs/CRATE_NOTES.md`, retry. |
| Agent stops following `AGENTS.md` rules mid-session | Entered the **40–60% Dumb Zone** (context rot) | Do NOT keep arguing in that thread. Commit/stash partial progress or discard, open a **fresh window**, re-run from spec. |
| Parallel PRs keep colliding on merge | Shared file touched by multiple workers | Enforce **Refinery Rule** (only merger touches `docs/TASKS.md`; keep `kestrel-proto` frozen mid-wave; serialize merges). |
| Agent claims "Done!" but feature fails at runtime | Weak backpressure (tested mocks, not real behavior) | Add a failing **negative/integration test** reproducing the bug, make the agent pass it, and tighten `kestrel-pr-review` checklist. |
| Antigravity ignores `.agents/skills/` | Opened parent directory instead of `kestrel/` | Re-open `kestrel/` (or `kestrel-wt-<ID>/`) directly as workspace root. |
