//! `gt-headless <song_dir> [--log <session.json>] [--fail-at <seconds>]`
//!                    [--input <take.wav>] [--calibrate]`
//!
//! Plays a song's rendered guitar reference (or a recorded input take via
//! `--input`) through the full pipeline on the deterministic file backend
//! (no audio hardware, faster than real time) and writes the session log.
//! `--calibrate` runs the wide-window calibration mode (R-104) and prints
//! the suggested δ_a correction from the offset assist. Exit code 0 on a
//! completed session, 2 if the (simulated) device was lost, 1 on error.

use gtaudio::backend::FileBackend;
use gtapp::*;
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(dir) = args.next() else {
        eprintln!("usage: gt-headless <song_dir> [--log <session.json>] [--fail-at <seconds>] [--input <take.wav>] [--calibrate]");
        std::process::exit(1);
    };
    let (mut log_path, mut fail_at, mut input_path, mut calibrate) = (None, None, None, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--log" => log_path = args.next().map(PathBuf::from),
            "--fail-at" => fail_at = args.next().and_then(|s| s.parse::<f64>().ok()),
            "--input" => input_path = args.next().map(PathBuf::from),
            "--calibrate" => calibrate = true,
            other => {
                eprintln!("unknown argument: {other}");
                std::process::exit(1);
            }
        }
    }
    let song = match Song::load(&PathBuf::from(&dir)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let settings = Settings::default();
    let clock = settings.clock();
    let input = match &input_path {
        // A recorded take (e.g. a real-guitar recording for G-001 evidence)
        // as the device captured it, from stream frame 0.
        Some(p) => match load_input_wav(p) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        None => {
            let Some(reference) = song.guitar_reference.as_ref() else {
                eprintln!("song has no guitar_reference to play back; pass --input <take.wav>");
                std::process::exit(1);
            };
            simulated_input(reference, &clock)
        }
    };
    let mut backend = FileBackend::new(input, SAMPLE_RATE)
        .block_size(BLOCK_FRAMES)
        .channels(2)
        .latencies(settings.l_in_s, settings.l_out_s)
        .tail_frames((TAIL_S * SAMPLE_RATE) as u64);
    if let Some(s) = fail_at {
        backend = backend.fail_at_frame((s * SAMPLE_RATE) as u64);
    }
    let out = if calibrate {
        run_session_calibrating(
            &mut backend,
            SessionOptions { song: &song, settings, started_at: "headless-calibration".into(), log_path },
        )
    } else {
        run_session(
            &mut backend,
            SessionOptions { song: &song, settings, started_at: "headless".into(), log_path },
        )
    };
    let s = &out.log.summary;
    println!(
        "{}: {} notes — Perfect {} Great {} Good {} Miss {} — score {:.1}% (longest streak {})",
        out.log.song_title, s.total, s.perfect, s.great, s.good, s.miss, s.score_percent, s.longest_streak
    );
    if calibrate {
        println!("calibration mode: onset window ±{} ms", CALIBRATION_WINDOW_MS);
        match &out.log.offset_assist {
            Some(a) if a.offer => println!(
                "offset assist: median timing error {:.1} ms over {} hits — suggest adjusting δ_a by {:.1} ms",
                a.median_timing_error_ms, a.n, -a.median_timing_error_ms
            ),
            Some(a) => println!(
                "offset assist: only {} hit notes (need ≥ {}); median timing error {:.1} ms",
                a.n,
                gtcore::session::OFFSET_ASSIST_MIN_NOTES,
                a.median_timing_error_ms,
            ),
            None => println!("offset assist: no hit notes; cannot estimate the offset"),
        }
    }
    if let Some(n) = &out.notice {
        println!("NOTICE: {n}");
    }
    std::process::exit(match out.log.status {
        gtcore::session::SessionStatus::Completed => 0,
        gtcore::session::SessionStatus::DeviceLost { .. } => 2,
        _ => 1,
    });
}
