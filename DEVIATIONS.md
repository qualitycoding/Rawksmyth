# DEVIATIONS — v3.9 addendum amendment

**Repository:** `qualitycoding/Rawksmyth` — 2026-11-02.

1. **Source-tip drift (D-901).** Planning source branch tip `d7fce2f2834159130f45bc5d53f0c9b6812654bb` is the
   rollout phase's addendum publication commit, a direct child of audited
   `9d43955e82cccb0cece7162b193dfddd0ab32284`. The implementation branch descends from the tip; nothing newer
   was overwritten.
2. **Git transport unavailable (D-905).** `github.com:443` git transport is
   blocked from this sandbox; all reads used `codeload` tarballs and all
   commits/pushes used the authenticated GitHub Git database API. Remote SHAs
   were verified after every push via the refs API. The addendum's
   push-and-verify cadence is preserved in substance.
3. **No local build/test/mutation execution (D-905).** Estimates in
   `reviews/MUTATION.md` and the CI matrix are marked as estimates pending the
   first CI run; no unrun check is reported as passed.
4. **No fresh-context reviewer (D-906).** Cold read and adversarial review
   recorded as same-author substitutions with High risk, per S-ADD-090.
5. **Learning-store push deferred.** G-003 destinations requested; pushes
   await sign-off (do-not-push until then).

# DEVIATIONS — 2026-12-11 resume pass (recorded input + calibration mode)

6. **`ScorerConfig.hit_window_ms` (calibration mode, R-104).** The plan
   (§2B.1a/D-008) fixes the Good/Miss boundary at ±50 ms as a gameplay
   constant. Calibration mode widens only the *hit/miss boundary* to the
   ±150 ms calibration window; the Perfect/Great bands (15/30 ms) and the
   default 50 ms boundary are unchanged, so all frozen SC-4 tests (T-008,
   T-009, T-028) pass unmodified. Calibration-mode judgments are for
   offset estimation, not scoring.

# DEVIATIONS — 2026-12-11 research pass (review points 7 and 8)

7. **SC-6 amendment via D-014.** The plan's success criterion SC-6 said "all
   CI-tier tests pass deterministically with no network". T-014 (`cargo audit`)
   necessarily consults the current RustSec advisory database over the network,
   which is a real conflict, not a wording nit. Resolved by amending SC-6 (T-014
   as the single explicit network exception with distinct failure reporting)
   rather than vendoring the database (a stale DB defeats the security purpose).
   No test behaviour changed.
8. **Cold-read gate executed in-session.** Plan §3.6 prescribes a fresh-context
   agent for the question-listing pass. Per D-906 (still in force), this was
   executed by the implementing agent in-session and recorded as a substitution
   in `COLD_READ.md`; not claimed as an independent review.
9. **Research-round scope honesty.** R6 could not be fully executed: spike 1
   remainder and spike 4 require reference hardware / a Godot environment that
   does not exist in any available execution environment. These are recorded as
   partial/blocked in `research/rounds/round-6.md` and `research/QUESTIONS.md`
   rather than closed. C-005's numeric target is verified on synthetic fixtures
   only; the Tier 1 source (Böck & Widmer 2013) substantiates the method, not
   the millisecond tolerances on real guitar.
