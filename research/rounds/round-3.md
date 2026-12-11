# R3 — Synthesis (record)

**Executed:** 2026-12-11 (resumed session, review point 8).

- C-003 is a derivation; verified by spike 2 measuring `decided_at − true onset`
  in frames on the fixture set. Spike 2 result: measured decision latencies
  consistent with the §2B.1b formula (recorded in `research/spikes/RESULTS.md`,
  example `gtcore --example spike_verifier`). Status: **verified**.
- Verifier octave/harmonic handling: covered by C-002 + fixtures T-025, T-026,
  T-032; real-guitar behaviour is deferred to G-001 (unchanged).
- Godot's audio subsystem is off the timing path; Rev 1 "Godot audio latency"
  question is replaced by C-012/C-013 (unchanged).
