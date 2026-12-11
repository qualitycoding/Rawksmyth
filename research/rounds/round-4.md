# R4 — Depth Pass (record)

**Executed:** 2026-12-11 (resumed session, review point 8).
Sources checked verbatim; full citations in `research/SOURCES.md`.

## Verdicts

| Claim | Verdict | Evidence |
|---|---|---|
| C-001 | **Verified** (Tier 1) + partial empirical | mozilla/cubeb repo: cross-platform full-duplex (WASAPI/CoreAudio/PulseAudio) C API usable via cubeb-rs. Spike 1 (partial): duplex stream opened on WASAPI shared; ~1180 callbacks, 0 mismatched input/output frame counts. |
| C-002 | **Verified** | McLeod & Wyvill, "A Smarter Way to Find Pitch" (ICMC 2005, pp. 138–141): NSDF definition/normalization confirmed. Accuracy verified by spike 2 on fixtures. |
| C-003 | **Verified** (by spike 2) | Decision latency measured: worst 49.0 ms for E2–G#3 (limit 55), 29.4 ms for A3–E5 (limit 35); matches §2B.1b derivation. |
| C-005 | **Verified** (Tier 1 source identified + spike 3) | Tier 1 source: Böck & Widmer, "Maximum Filter Vibrato Suppression for Onset Detection" (DAFx-13, pp. 55–61) — the SuperFlux method the detector implements (log-magnitude spectral flux + max-filter trajectory suppression + first-difference backtracking). Supporting classic: Dixon, "Onset Detection Revisited" (DAFx-06, pp. 133–137). Spike 3 on 2000 held-out plucks: median 0.00 ms, p95 0.02 ms, 1 missed, 0 spurious. Note: the numeric localization target is verified by spike 3 on synthetic fixtures only; real-guitar onset localization remains a G-001 item (R-108/R-101 family). |
| C-011 | **Verified** | `cubeb.h` (master): `cubeb_data_callback` takes a single `nframes` covering both `input_buffer` and `output_buffer`; `cubeb_stream_init` doc: "When input and output stream parameters are supplied, their rate has to be the same." One running frame index serves both. |
| C-012 | **Verified** | Godot AudioServer docs: `--headless` automatically sets the audio driver to `Dummy`; engine wiki: `AudioDriverDummy` (servers/audio/audio_driver_dummy.cpp), all platforms, no-op. |
| C-013 | **Verified** (Tier 1) | godot-rust book (compatibility): extensions compiled against Godot 4.2+ load in any runtime ≥ API version (4.2 extension runs in 4.3); `experimental-threads` feature exists and documented as high-risk/unsound — which confirms the plan's rule that extension-owned OS threads must never call Godot APIs (three-thread model §2B.1e). gdext is MPL-2.0 (file-level copyleft; Apache-2.0-compatible for use as a library — see LICENSE_REVIEW.md). |
| C-014 | **Verified** (Tier 1) + partial empirical | `cubeb.h`: `cubeb_stream_get_input_latency` documented ("frames between the time the audio input device records the data, and they are available in the data callback"); `cubeb_stream_get_latency` for output; `cubeb_stream_init` accepts distinct `input_device`/`output_device` devids. Resampling/drift behaviour across distinct devices is backend-specific and only partially specified in the header; spike 1 could not test distinct devices (no second device) — T-031's simulated drift (50 ppm, 300 s, worst corrected error 0.058 ms) covers the estimator. |
| C-015 | **Verified** | docs.rs `assert_no_alloc`: custom allocator that aborts/warns on (de)allocation in a forbidden scope, TLS-based. `rtrb`: wait-free bounded-capacity SPSC channel (corroborated by Basedrop article, Micah Johnston 2021, and crate docs). |

## Note on C-005 scope

The claim's numerical part (median ≤5 ms, p95 ≤10 ms) is a *specification target*
verified by spike 3 on Karplus–Strong fixtures. The Tier 1 sources substantiate
the *method* (spectral flux with vibrato suppression and envelope backtracking
as a localization technique); they do not publish plucked-string localization
accuracy at the claimed tolerances. This distinction is preserved in
`research/claims.json` (`verification: "spike-3-synthetic"` vs
`evidence: "method-source"`).
