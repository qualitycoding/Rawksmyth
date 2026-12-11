
# v3.9 addendum execution (2026-11-02)

| Step | Attempt | Result | Commit / evidence |
|---|---|---|---|
| S-ADD-000 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-001 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-010 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-020 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-030 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-040 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-050 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-060 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-070 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-080 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-090 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-100 | 1 | pass | see commits on `impl-v39-addendum-20261102` |
| S-ADD-090 | 1 | pass | verifier exit 0 |
| S-ADD-100 | 1 | pass | remote SHA verified |

# 2026-12-11 resume pass — recorded input + calibration mode

| Item | Result | Evidence |
|---|---|---|
| Baseline suite on Rust 1.83.0 (pre-change) | pass | 90 tests, `sha256sum -c tests/FROZEN_MANIFEST.sha256` all OK |
| Recorded-input loader + `--input` | pass | new tests; WAV round-trip playthrough all-Perfect |
| Calibration mode (R-104 fix) | pass | new test: +120 ms misreport → normal all-Miss/no assist (limitation intact), calibration 33/33 hits, assist median +120 ms, offer |
| Binary smoke | pass | normal 33/33 Perfect on example; `--input` late take: 33 Miss normal vs 33 Good + "suggest δ_a −120.0 ms" calibrated |
| Full suite post-change | pass | 95 tests, freeze manifest unchanged |

# CI retrigger 2026-12-11

PR #1 run 48646051700 failed at the `cargo test (gtcore)` step in 23 s (all 95 tests pass locally on Rust 1.83.0 at the identical tree). Retriggering to check determinism while investigating; no code change in that commit.

| Run | cargo test | cargo audit | Note |
|---|---|---|---|
| 48646051700 (Dec 10) | failure, 23 s | skipped | same tree passes locally; looks transient (cold-build flake) |
| 48747021817 (Dec 11) | pass | failure | RUSTSEC-2026-0649/-0650/-0659 (2026-12-06) flag serde_json 1.0.151 |

Fix: `cargo update -p serde_json` → 1.0.157 (patched). Suite re-run: 95 tests green on Rust 1.83.0; `cargo +stable audit`: 0 vulnerabilities (3 pre-existing allowed yanked warnings on serde 1.0.229).

# 2026-12-11 research pass — review points 7 and 8, R2–R6, cold-read gate

| Item | Result | Evidence |
|---|---|---|
| Point 7 (test tiers vs SC-6; T-014 network) | resolved | D-014 in `plan/PLAN.md` §3.2; SC-6 success-criterion text amended (T-014 single explicit network exception; no vendoring) |
| Point 8 / R4 citation verification | done | `research/rounds/round-4.md`, `research/SOURCES.md`: C-001, C-002, C-005 (Böck & Widmer 2013, DAFx-13 pp. 55–61 + Dixon 2006), C-011, C-012, C-013, C-014, C-015 verified from Tier 1 sources; C-011/C-014 header fetched from mozilla/cubeb master |
| Point 8 / R5 adversarial pass | done | `research/rounds/round-5.md`: 7 hazard topics; all map to existing risks/mitigations; no plan amendments required |
| Point 8 / R6 spikes status | recorded | `research/rounds/round-6.md`: spikes 2/3 done (synthetic), spike 1 partial, spike 4 blocked — honest statuses |
| Licence review (A-010) | pass | `research/LICENSE_REVIEW.md`: all 11 locked crates re-verified at exact locked versions via crates.io API (2026-12-11); all Apache-2.0-compatible; future cubeb (ISC) / gdext (MPL-2.0) pre-cleared |
| Cold-read gate (§3.6) | pass (1 pass, 0 items) | `COLD_READ.md` with D-906 substitution noted; HANDOFF.md amended (stale status, stale next-step 5, `tests/common` → `gtcore/tests/common/mod.rs`, reading order) |
| Plan status header | updated | `plan/PLAN.md` §5.2: research complete, points 7/8 resolved, hardware-gated items listed |
| Full suite post-change | pass | 100 tests green on Rust 1.83.0 (toolchain reinstalled in sandbox this session); `sha256sum -c tests/FROZEN_MANIFEST.sha256` all OK |
