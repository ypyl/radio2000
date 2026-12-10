//! Scenario tests for the stop rule and the WAV sink.

use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use radio2000::engine;
use radio2000::sink::{Sink, WavSink};

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("tone-1s.mp3")
}

/// Scenario: a duration ends the listen.
#[test]
fn a_duration_ends_the_listen() {
    let started = Instant::now();
    let mut sink = WavSink::new(".tmp/duration.wav").expect("cannot write .tmp/duration.wav");
    let file = File::open(fixture()).expect("the tone fixture is missing");
    let report = engine::play(file, &mut sink, Some(0.25), &mut |_| {}).expect("play failed");
    let elapsed = started.elapsed();

    assert!(elapsed < Duration::from_secs(2), "took {elapsed:?}");
    let expected = 0.25 * f64::from(report.sample_rate);
    assert!(
        (report.frames as f64) >= expected,
        "stopped at {} frames, before {}",
        report.frames,
        expected
    );
    let _ = std::fs::remove_file(".tmp/duration.wav");
}

/// Scenario: a stream that ends stops the listen.
#[test]
fn a_stream_that_ends_stops_the_listen() {
    let mut sink = Nice::default();
    let file = File::open(fixture()).expect("the tone fixture is missing");
    let report = engine::play(file, &mut sink, None, &mut |_| {}).expect("play failed");

    assert!(report.frames > 0);
    assert!(sink.finished, "the sink was never closed");
}

/// The play loop reports whole seconds from the frames it wrote, so the
/// window's listening time cannot run ahead of the audio.
#[test]
fn the_play_loop_reports_whole_seconds() {
    let mut sink = Nice::default();
    let file = File::open(fixture()).expect("the tone fixture is missing");
    let mut seconds = Vec::new();
    engine::play(file, &mut sink, None, &mut |progress| {
        if let engine::Progress::Second(second) = progress {
            seconds.push(second);
        }
    })
    .expect("play failed");

    assert_eq!(seconds.first(), Some(&1), "no second mark: {seconds:?}");
    assert!(
        seconds.windows(2).all(|pair| pair[0] < pair[1]),
        "seconds went backwards: {seconds:?}"
    );
}

#[test]
fn the_wav_file_has_sizes_patched_on_finish() {
    let path = ".tmp/patched.wav";
    let mut sink = WavSink::new(path).expect("cannot create the file");
    sink.open(44_100, 2).expect("open failed");
    sink.write(&[0.0, 0.5, -0.5, 0.25]).expect("write failed");
    sink.finish().expect("finish failed");

    let mut bytes = Vec::new();
    File::open(path)
        .expect("the file is missing")
        .read_to_end(&mut bytes)
        .expect("cannot read the file");
    let riff = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    let data = u32::from_le_bytes(bytes[40..44].try_into().unwrap());
    assert_eq!(data, 8, "four samples of two bytes each");
    assert_eq!(riff as usize, bytes.len() - 8);
    let _ = std::fs::remove_file(path);
}

#[derive(Default)]
struct Nice {
    frames: u64,
    finished: bool,
}

impl Sink for Nice {
    fn open(&mut self, _: u32, _: u16) -> radio2000::Result<()> {
        Ok(())
    }

    fn write(&mut self, samples: &[f32]) -> radio2000::Result<()> {
        self.frames += samples.len() as u64;
        Ok(())
    }

    fn finish(&mut self) -> radio2000::Result<()> {
        self.finished = true;
        Ok(())
    }
}
