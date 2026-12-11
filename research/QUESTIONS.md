# Open questions (after R2–R6, 2026-12-11)

Items below are unresolved inputs or judgment calls that remain after the
research rounds. All are hardware/environment-gated; none blocks CI-tier work.

1. **Round-trip latency ground truth (T-015/T-019, G-001).** Spike 1 could not
   measure L_rt (digital-silence laptop mic, no reference interface). Requires
   reference hardware with physical or virtual loopback.
2. **Distinct input/output device drift (C-014 empirical, D-010).** Untested on
   real hardware; T-031 covers the estimator with a simulated 50 ppm clock.
   G-001.
3. **gdext bridge (spike 4, T-030).** Blocked: needs Godot 4.3 + display. C-012
   and C-013 are Tier-1 verified only. G-002 software prerequisite.
4. **Real-guitar behaviour of verifier and onset detector (C-002/C-005
   numeric targets, R-101, R-108).** Synthetic fixtures only so far; the G-001
   5-minute recording decides, including whether D-012 triggers.
5. **Verifier θ, θ_k calibration on real input.** Spike 2 kept plan defaults;
   real-guitar calibration is a G-001 output.
6. **macOS notarized-distribution entitlement.** S-013 adds
   `NSMicrophoneUsageDescription`; a notarized (hardened-runtime) build also
   needs `com.apple.security.device.audio-input`. Export/packaging step must be
   added before macOS distribution (post-G-002).
7. **Linux build environment.** cubeb's PulseAudio backend requires
   `libpulse-dev` at build time (runtime is dlopen'd). Add to
   `plan/ENVIRONMENT.md` setup commands when the Linux build lane is exercised.
8. **Hardware test harness for T-016 (≥60 FPS at 1080p).** Requires the Godot
   front end (spike 4) or a Bevy substitute (D-003) on reference GPU hardware.

## Answered this round (closed)

- C-005 Tier 1 source (was unverified Rev 1 citation) → Böck & Widmer 2013,
  see `research/SOURCES.md`.
- Licence compatibility of all pinned dependencies (A-010) →
  `research/LICENSE_REVIEW.md`.
- HW/Human-tier tests vs SC-6; T-014 network need → D-014, `plan/PLAN.md`.
