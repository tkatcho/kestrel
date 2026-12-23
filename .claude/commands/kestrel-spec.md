# /kestrel-spec — Expand a Roadmap Task into a Full Executable Spec

Target Task ID: `$ARGUMENTS` (e.g., `M2-00`, `M2-01`, `M3-01`).

1. Read `docs/TASKS.md`, `docs/ARCHITECTURE.md`, `docs/MILESTONES.md`, `docs/CRATE_NOTES.md`, and `docs/specs/TEMPLATE.md`.
2. Inspect the current code in `crates/kestrel-proto/src/` and the target crate(s) so the spec references real existing types and files.
3. Create `docs/specs/<TASK-ID>-<slug>.md` following `docs/specs/TEMPLATE.md` with:
   - Tight `Allowed Paths` guaranteeing zero overlap with sibling tasks in the same wave
   - Concrete Rust types/traits/modules to build
   - Exact negative/error cases and non-blocking / E2EE / cross-platform invariants
   - Concrete unit and headless integration test checklist
4. Link the new spec file in `docs/TASKS.md`.
5. Do NOT implement the code yet—present the spec summary so the team can approve it and throw an agent at `/kestrel-work <TASK-ID>`.
