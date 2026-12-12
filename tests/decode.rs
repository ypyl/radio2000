//! Scenario test for decoding a stream into playable samples.

use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use radio2000::engine::{self, StreamFormat};
use radio2000::sink::Sink;

#[derive(Default)]
struct Collector {
    samples: Vec<f32>,
    format: Option<StreamFormat>,
    finished: bool,
}

impl Sink for Collector {
    fn open(&mut self, sample_rate: u32, channels: u16) -> radio2000::Result<()> {
        self.format = Some(StreamFormat {
            sample_rate,
            channels,
        });
        Ok(())
    }

    fn write(&mut self, samples: &[f32]) -> radio2000::Result<()> {
        self.samples.extend_from_slice(samples);
        Ok(())
    }

    fn finish(&mut self) -> radio2000::Result<()> {
        self.finished = true;
        Ok(())
    }
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// Scenario: a stream's audio becomes playable samples.
#[test]
fn a_streams_audio_becomes_playable_samples() {
    let file = File::open(fixture("tone-1s.mp3")).expect("the tone fixture is missing");
    let mut sink = Collector::default();
    let report = engine::play_until(
        file,
        &mut sink,
        &AtomicBool::new(false),
        &AtomicBool::new(false),
        &mut |_| {},
    )
    .expect("decode failed");

    let format = sink.format.expect("the format was never announced");
    assert_eq!(format.sample_rate, 44_100);
    assert_eq!(format.channels, 2);
    assert_eq!(report.sample_rate, 44_100);
    assert_eq!(report.channels, 2);
    assert_eq!(report.frames, sink.samples.len() as u64 / 2);
    // One second of a 440 Hz tone is far more than a few thousand frames.
    assert!(report.frames > 40_000, "only {} frames", report.frames);
    assert!(
        sink.samples.iter().any(|sample| *sample != 0.0),
        "the decoder produced silence"
    );
    assert!(sink.finished);
}
