# R6 — Empirical Verification (record)

**Executed/recorded:** 2026-12-11 (resumed session, review point 8).
Raw spike outputs: `research/spikes/RESULTS.md` and
`research/spikes/spike-cubeb-duplex/RESULTS.md`.

| Spike | Plan requirement | Status | Notes |
|---|---|---|---|
| 1 `spike-cubeb-duplex` | C-011 (equal frame counts), L_rt loopback vs reported, callback sizes/jitter, distinct devices (C-014) | **Partial** | C-011 held on WASAPI shared (0 mismatched callbacks in ~1180). Callbacks arrived at 441 frames, not the requested 256. COM initialization required. Device-changed callback registration fails `NotSupported`. **No round-trip latency obtained** (laptop mic returned digital silence; no reference interface/loopback cable). Distinct devices untested (one device). Remaining work is hardware-gated: G-001. |
| 2 `spike-verifier` | C-003 verification, accuracy, false accept/reject, latency; calibrate θ, θ_k | **Done (synthetic)** | 120/120 Present across clean/quiet/−20 dB H1/−30 dB H1/glide variants; 0 false Present after f_max widening; decision latency 49.0 ms / 29.4 ms within limits. See `research/spikes/RESULTS.md`. Real-guitar calibration deferred to G-001. |
| 3 `spike-onset` | C-005 error distribution on 50-pluck set | **Done (synthetic)** | 2000 held-out plucks: 1 missed, 0 spurious, median 0.00 ms / p95 0.02 ms. Real-guitar onset behaviour deferred to G-001. |
| 4 `spike-gdext-bridge` | C-012, C-013 | **Blocked** | Needs a Godot 4.3 runtime + display; unavailable in any execution environment so far. Honest status: unverified empirically; Tier 1 sources only (R4). G-002 hardware/software gate. |

## Claim terminations after R2–R6

- Verified: C-001 (Tier 1 + partial empirical), C-002, C-003, C-005 (method
  source + synthetic spike), C-011 (Tier 1 + partial empirical), C-012 (Tier 1),
  C-013 (Tier 1), C-014 (Tier 1; distinct-device empirical open), C-015.
- Corroborated/not load-bearing: C-004, C-007, C-009, C-010.
- Retired: C-006, C-008.
- Unresolved empirical items (all hardware/environment-gated, tracked in
  RISK_REGISTER and QUESTIONS.md): spike 1 remainder, spike 4, real-guitar
  validation of C-002/C-005 (R-101, R-108).
