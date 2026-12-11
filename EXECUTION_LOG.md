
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
