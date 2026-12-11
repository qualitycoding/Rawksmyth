# Cold-Read Gate record (plan §3.6)

**Run:** 2026-12-11, single pass, zero remaining items.
**Substitutions (per D-906):** the fresh-context independent review is
unavailable in this environment; the question-listing pass and the mechanical
verification pass were executed in-session by the implementing agent. This is
recorded as a substitution, not an independent pass.

## Pass 1 — questions, undefined terms, missing inputs, judgment calls

Sources: `HANDOFF.md`, `plan/PLAN.md`.

Items found and amended (all in HANDOFF.md):

1. Stale status sentence: "Phase 1 (research rounds, real-hardware spikes) was
   never run." → corrected: R2–R6 executed 2026-12-11, recorded under
   `research/`; real-hardware spike remainders explicitly listed.
2. Stale next-step 5 ("review points 7 and 8 (still open)") → marked done with
   pointers to D-014 and the research artifacts.
3. Imprecise path `tests/common` (actual: `gtcore/tests/common/mod.rs`) →
   corrected in the Freeze section.
4. Reading order omitted the 2026-12-11 research records → added.

Open judgment calls that are *intentionally* left to gates (not defects; each
is tracked in `research/QUESTIONS.md` or `premortem/RISK_REGISTER.md`):
G-001 real-guitar validation incl. D-012 trigger; G-001/G-002 hardware
measurements; spike 4 (Godot environment); macOS export entitlement
(packaging, post-G-002); `guitar_decay_db_per_s` assumption (flagged in
HANDOFF known limitations).

Result after amendment: **0 remaining items.**

## Pass 2 — mechanical existence verification

All backtick-quoted paths in `HANDOFF.md` and `plan/PLAN.md` checked against
the tree:

- All referenced source files, test files, plan documents, research artifacts
  and workflow file exist.
- `plan/OPERATIONS.md` is absent — **correct** (PLAN.md §5.1 asserts its
  absence because software.deploys = false).
- `qualitycoding/Rawksmyth` is a remote repository reference (A-009), not a
  local path.
- Freeze manifest: `sha256sum -c tests/FROZEN_MANIFEST.sha256` → all entries
  OK (re-run this session after amendments).

Result: **0 missing paths.**

## Verdict

Cold-read gate passes (1 pass, within the 5-pass maximum), with the D-906
independence substitution noted. Remaining uncertainty is confined to the
hardware/environment-gated items listed above.
