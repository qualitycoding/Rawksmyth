# Verified sources (R4 depth pass, 2026-12-11)

Tier 1 sources verified verbatim against the claims in `plan/PLAN.md` §1.3.

## Audio backend (cubeb)

- mozilla/cubeb repository, `include/cubeb/cubeb.h` (master, fetched 2026-12-11).
  - `cubeb_data_callback`: single `nframes` parameter covers both
    `input_buffer` and `output_buffer` — one running frame index serves both
    (C-011).
  - `cubeb_stream_init` doc: "When input and output stream parameters are
    supplied, their rate has to be the same." (C-011).
  - `cubeb_stream_get_input_latency`: "the number of frames between the time
    the audio input device records the data, and they are available in the data
    callback" (C-014). `cubeb_stream_get_latency`: "current approximate stream
    latency in frames" for output (R-104: reported latency is approximate by
    documentation).
  - `cubeb_stream_init` accepts distinct `input_device` and `output_device`
    `cubeb_devid`s (C-014).
  - `cubeb_init` doc: "COM must be initialized in MTA mode on any thread that
    will call the cubeb API" on Windows (spike 1 finding).
  - Licence: ISC-style (per header; Apache-2.0-compatible).

## Pitch / NSDF

- McLeod, P., Wyvill, G. (2005). "A Smarter Way to Find Pitch." *Proceedings
  of the International Computer Music Conference (ICMC 2005)*, pp. 138–141.
  NSDF definition and normalization used by `gtcore::pitch` (C-002).

## Onset detection

- Böck, S., Widmer, G. (2013). "Maximum Filter Vibrato Suppression for Onset
  Detection." *Proceedings of the 16th International Conference on Digital
  Audio Effects (DAFx-13)*, Maynooth, pp. 55–61. SuperFlux: log-magnitude
  spectral flux with maximum-filter trajectory suppression; causal/online;
  reference implementation github.com/CPJKU/SuperFlux. This is the method
  implemented in the onset detector (C-005 method source, identified in R4).
- Dixon, S. (2006). "Onset Detection Revisited." *Proceedings of the 9th
  International Conference on Digital Audio Effects (DAFx-06)*, pp. 133–137.
  Classic spectral-flux onset-detection reference (supporting C-005).

## Godot / gdext

- Godot Engine documentation, `AudioServer` class
  (docs.godotengine.org): "`--headless` also automatically sets the audio
  driver to `Dummy`" (C-012).
- Godot engine wiki (audio drivers): `AudioDriverDummy`,
  `servers/audio/audio_driver_dummy.cpp`, all platforms, "No-op (headless /
  disabled audio)" (C-012).
- godot-rust book, "Compatibility and stability"
  (godot-rust.github.io/book): latest godot-rust requires at least Godot 4.2;
  extensions compiled against 4.2+ load in any runtime ≥ API version — a 4.2
  extension runs in 4.2.1 and 4.3 (C-013).
- docs.rs `godot` crate: `experimental-threads` documented as "high risk of
  unsoundness at the moment"; binding guidance is Rust threads without Godot
  API access (C-013; validates §2B.1e three-thread model).
- gdext licence: MPL-2.0 (file-level copyleft; Apache-2.0-compatible for
  library use — see `research/LICENSE_REVIEW.md`).

## Rust crates (C-015)

- docs.rs `assert_no_alloc`: custom global allocator (`AllocDisabler`) that
  aborts or warns on (de)allocation inside `assert_no_alloc` scopes;
  thread-local counter; intended for real-time audio callbacks.
- `rtrb` crate: wait-free bounded-capacity SPSC channel (crate docs;
  corroborated by Johnston, M. (2021). "Basedrop: A garbage collector for
  real-time audio in Rust").

## R5 adversarial-pass sources

- WASAPI exclusive-mode failures: miniaudio discussion #1022 (2025, distorted
  exclusive playback); Microsoft Answers "WASAPI exclusive mode issue in
  Snipping tool" (2025–2026); JRiver forum (Realtek driver exclusive-mode
  failure). Supports D-005 fallback design.
- gdext thread-safety: godot-rust multithreading FAQ ("most Godot classes are
  simply not thread-safe"); gdext issue #1131 (cross-thread call analysis).
- macOS microphone permission: Apple Developer documentation,
  `NSMicrophoneUsageDescription` ("This key is required if your app uses APIs
  that access the device's microphone"); hardened-runtime notarized apps also
  need the `com.apple.security.device.audio-input` entitlement.
- Linux build headers: Debian package `libpulse-dev` ("PulseAudio client
  development headers and libraries"); Mozilla bug 837563 (cubeb PulseAudio
  backend build dependency).
