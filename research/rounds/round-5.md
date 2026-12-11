# R5 — Adversarial Pass (record)

**Executed:** 2026-12-11 (resumed session, review point 8).
Hazard search per PLAN.md §1.3 R5 topics. Findings feed
`premortem/RISK_REGISTER.md` (already contains R-101–R-111); no new risks were
raised beyond what the Rev 2 pre-mortem already captures.

## Topics and findings

1. **Drivers misreporting latency.** Confirmed as a real hazard class (R-104,
   High/High). OS-level latency figures are approximations; cubeb itself
   documents `cubeb_stream_get_latency` as "current approximate stream
   latency". Mitigations in plan: D-013 offset assist + wide-window calibration
   mode (implemented 2026-12-11), T-015 loopback comparison. Open validation:
   T-015/T-019 on reference hardware (G-001).

2. **WASAPI exclusive-mode failures on Windows 11.** Confirmed: multiple
   reports of exclusive-mode distortion/static with vendor (Realtek) drivers,
   device-handle leaks when apps fail to release exclusive mode (Snipping Tool
   recordings blocked), and advice to fall back to shared mode. Validates D-005
   (default shared; exclusive only via toggle; on failure fall back to shared
   and continue). No plan change needed.

3. **cubeb duplex with distinct devices.** Header supports distinct
   `input_device`/`output_device`; resampling and drift handling are
   backend-specific and under-documented at the API level. Covered by D-010 +
   T-031 (drift estimator, simulated 50 ppm worst corrected error 0.058 ms).
   Hardware validation remains open (spike 1 had one device).

4. **gdext thread-safety pitfalls.** Confirmed and sharper than the plan
   states: godot-rust's own docs mark most Godot classes as not thread-safe and
   `experimental-threads` as "high risk of unsoundness"; the binding authors
   recommend Rust threads that never touch Godot APIs, communicating over
   channels. This is exactly the plan's three-thread model (§2B.1e); no change.
   Spike 4 (T-030) remains blocked on a Godot-capable environment.

5. **Difference-function behaviour on mixtures / weak fundamentals.** Confirmed
   as the top technical risk (R-101 weak fundamental → HarmonicUp false
   rejects; R-108 let-ring mixtures). Spike 2 measured: single ringing note
   tolerated to ≈ −3 dB; C-major scale at 0.30 s spacing rejects 1.6 %; outcome
   sensitive to decay-rate assumption. T-034 passes so D-012 not triggered;
   G-001 real-guitar recording is the deciding evidence. No new finding beyond
   `research/spikes/RESULTS.md`.

6. **macOS microphone permission.** Confirmed: `NSMicrophoneUsageDescription`
   required in Info.plist (Apple docs) and, for notarized/hardened-runtime
   distribution, the `com.apple.security.device.audio-input` entitlement.
   Plan's S-013 plist entry covers the first; the entitlement is an
   export/packaging concern for G-002. Added to QUESTIONS.md.

7. **Linux build headers.** Confirmed: cubeb's PulseAudio backend needs
   `libpulse-dev` (PulseAudio client headers) at build time on Debian/Ubuntu;
   cubeb dlopens libpulse at runtime. Environment note added to
   QUESTIONS.md/ENVIRONMENT follow-up.

## Conclusion

No plan amendments required from R5. All hazards map to existing risks with
mitigations; hardware-dependent validations stay gated at G-001/G-002.
