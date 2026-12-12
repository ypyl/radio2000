//! The AAC streams in the list decode like the MP3 ones.

use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use radio2000::engine;
use radio2000::sink::Sink;

#[derive(Default)]
struct Collector {
    samples: Vec<f32>,
    rate: u32,
    channels: u16,
}

impl Sink for Collector {
    fn open(&mut self, sample_rate: u32, channels: u16) -> radio2000::Result<()> {
        self.rate = sample_rate;
        self.channels = channels;
        Ok(())
    }

    fn write(&mut self, samples: &[f32]) -> radio2000::Result<()> {
        self.samples.extend_from_slice(samples);
        Ok(())
    }

    fn finish(&mut self) -> radio2000::Result<()> {
        Ok(())
    }
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// Scenario: an AAC stream is decoded to playable samples.
#[test]
fn an_aac_stream_is_decoded_to_playable_samples() {
    let file = File::open(fixture("tone-1s.aac")).expect("the AAC fixture is missing");
    let mut sink = Collector::default();
    let report = engine::play_until(
        file,
        &mut sink,
        &AtomicBool::new(false),
        &AtomicBool::new(false),
        &mut |_| {},
    )
    .expect("AAC decode failed");

    assert_eq!(sink.rate, 44_100);
    assert_eq!(sink.channels, 2);
    assert!(report.frames > 30_000, "only {} frames", report.frames);
    assert!(sink.samples.iter().any(|sample| *sample != 0.0));
}
