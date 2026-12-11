//! Recorded-input sessions and wide-window calibration mode —
//! HANDOFF.md "Suggested next steps" items 2 and 4:
//!
//! 1. `load_input_wav` + `--input`-style sessions: a recorded take (mono
//!    44.1 kHz WAV) plays through the same pipeline as the simulated
//!    perfect playthrough. This is the tooling G-001 needs to run a
//!    real-guitar recording against a chart.
//! 2. Calibration mode (R-104 fix): with the normal ±50 ms window a latency
//!    misreport beyond the window yields all Misses and the D-013 offset
//!    assist gets no data (pinned by the frozen known-limitation test).
//!    The ±150 ms calibration window recovers those notes as hits so the
//!    assist can measure the systematic offset in one pass.

use gtapp::*;
use gtaudio::backend::FileBackend;
use gtcore::scoring::Judgment;
use std::path::{Path, PathBuf};

fn song_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/songs/example")
}

fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("gtapp-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn backend(input: Vec<f32>, s: &Settings) -> FileBackend {
    FileBackend::new(input, SAMPLE_RATE)
        .block_size(BLOCK_FRAMES)
        .channels(2)
        .latencies(s.l_in_s, s.l_out_s)
        .tail_frames((TAIL_S * SAMPLE_RATE) as u64)
}

fn run(song: &Song, s: Settings, input: Vec<f32>) -> SessionOutcome {
    let mut b = backend(input, &s);
    run_session(&mut b, SessionOptions { song, settings: s, started_at: "test".into(), log_path: None })
}

fn run_calibration(song: &Song, s: Settings, input: Vec<f32>) -> SessionOutcome {
    let mut b = backend(input, &s);
    run_session_calibrating(
        &mut b,
        SessionOptions { song, settings: s, started_at: "test-calibration".into(), log_path: None },
    )
}

/// Perfect playthrough shifted later by `frames`: what the device would
/// capture if the real round-trip latency exceeded the reported one by
/// `frames` frames (the R-104 misreport scenario).
fn shifted_input(song: &Song, s: &Settings, frames: usize) -> Vec<f32> {
    let mut v = vec![0.0f32; frames];
    v.extend_from_slice(&simulated_input(song.guitar_reference.as_ref().unwrap(), &s.clock()));
    v
}

// --------------------------------------------- recorded input (next step 2)

#[test]
fn recorded_wav_input_round_trips_through_the_pipeline() {
    let song = Song::load(&song_dir()).unwrap();
    let s = Settings::default();
    // Encode the simulated perfect take as a 16-bit PCM WAV (what a
    // recording tool would write), reload it through the recorded-input
    // loader, and play it back.
    let take = simulated_input(song.guitar_reference.as_ref().unwrap(), &s.clock());
    let dir = temp_dir("recorded");
    let wav_path = dir.join("take.wav");
    std::fs::write(&wav_path, gtaudio::wav::encode_pcm16(SAMPLE_RATE as u32, 1, &take)).unwrap();
    let loaded = load_input_wav(&wav_path).unwrap();
    assert_eq!(loaded.len(), take.len());
    // 16-bit quantization noise must not change judgments: every note
    // still Perfect with the SC-1a refinement within ±10 cents.
    let out = run(&song, s, loaded);
    assert_eq!(out.log.status, gtcore::session::SessionStatus::Completed);
    let n = song.notes().len();
    assert_eq!(out.judged.len(), n);
    assert!(out.judged.iter().all(|j| j.judgment == Judgment::Perfect), "{:?}", out.judged);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn load_input_wav_rejects_wrong_sample_rate_and_garbage() {
    let dir = temp_dir("badinput");
    let wav_path = dir.join("take.wav");
    std::fs::write(&wav_path, gtaudio::wav::encode_pcm16(48000, 1, &[0.0; 64])).unwrap();
    assert!(matches!(load_input_wav(&wav_path), Err(SongError::SampleRate { found: 48000, .. })));
    std::fs::write(&wav_path, b"not a wav at all").unwrap();
    assert!(matches!(load_input_wav(&wav_path), Err(SongError::Wav(_))));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn song_without_guitar_reference_runs_from_recorded_input() {
    // A chart-only directory (no guitar_reference asset) cannot use the
    // simulated perfect take, but a recorded input still plays: the
    // --input path in gt-headless.
    let dir = temp_dir("noreference");
    let src = song_dir();
    std::fs::copy(src.join("chart.json"), dir.join("chart.json")).unwrap();
    std::fs::copy(src.join("backing.wav"), dir.join("backing.wav")).unwrap();
    // Strip the guitar_reference asset from the chart copy.
    let mut chart: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("chart.json")).unwrap()).unwrap();
    chart.get_mut("assets").unwrap().as_object_mut().unwrap().remove("guitar_reference");
    std::fs::write(dir.join("chart.json"), serde_json::to_string(&chart).unwrap()).unwrap();
    let song = Song::load(&dir).unwrap();
    assert!(song.guitar_reference.is_none());
    // The committed example's own reference doubles as "the recording".
    let original = Song::load(&src).unwrap();
    let s = Settings::default();
    let take = simulated_input(original.guitar_reference.as_ref().unwrap(), &s.clock());
    let out = run(&song, s, take);
    assert!(out.judged.iter().all(|j| j.judgment == Judgment::Perfect), "{:?}", out.judged);
    std::fs::remove_dir_all(&dir).unwrap();
}

// ------------------------------------------- calibration mode (R-104 fix)

#[test]
fn calibration_mode_recovers_a_beyond_window_latency_misreport() {
    let song = Song::load(&song_dir()).unwrap();
    let s = Settings::default();
    // 120 ms of unreported latency: beyond the ±50 ms window, within the
    // ±150 ms calibration window.
    let shift = (0.120 * SAMPLE_RATE) as usize;
    let input = shifted_input(&song, &s, shift);

    // Normal mode: the known limitation — everything Misses, no assist data.
    let normal = run(&song, s, input.clone());
    let n = song.notes().len();
    assert_eq!(normal.judged.len(), n);
    assert!(normal.judged.iter().all(|j| j.judgment == Judgment::Miss), "normal mode should Miss all");
    assert!(
        normal.log.offset_assist.is_none(),
        "no hit notes ⇒ no offset-assist data (the pinned limitation)"
    );

    // Calibration mode: hits are recovered and the assist measures ≈ +120 ms.
    let cal = run_calibration(&song, s, input);
    assert_eq!(cal.judged.len(), n);
    assert!(
        cal.judged.iter().all(|j| j.judgment.is_hit()),
        "calibration must judge every note a hit: {:?}",
        cal.judged
    );
    let assist = cal.log.offset_assist.expect("hits ⇒ assist data");
    assert!(assist.offer, "n = {} hit notes should meet the ≥30 offer rule", assist.n);
    let expected_ms = shift as f64 / SAMPLE_RATE * 1e3;
    assert!(
        (assist.median_timing_error_ms - expected_ms).abs() <= 15.0,
        "median {} ms should estimate the {:.1} ms misreport",
        assist.median_timing_error_ms,
        expected_ms
    );
}

#[test]
fn calibration_mode_leaves_a_perfect_take_unchanged() {
    // Sanity: zero latency error ⇒ calibration reports ≈ 0 ms and every
    // note still grades Perfect (|error| ≤ 15 ms within the wide window).
    let song = Song::load(&song_dir()).unwrap();
    let s = Settings::default();
    let input = simulated_input(song.guitar_reference.as_ref().unwrap(), &s.clock());
    let cal = run_calibration(&song, s, input);
    assert!(cal.judged.iter().all(|j| j.judgment == Judgment::Perfect), "{:?}", cal.judged);
    let assist = cal.log.offset_assist.unwrap();
    assert!(assist.median_timing_error_ms.abs() <= 5.0, "{}", assist.median_timing_error_ms);
}
