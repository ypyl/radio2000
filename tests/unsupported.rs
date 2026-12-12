//! A stream in a codec the build does not have is reported plainly.

use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use radio2000::engine;
use radio2000::sink::Sink;

#[derive(Default)]
struct Sinkhole;

impl Sink for Sinkhole {
    fn open(&mut self, _: u32, _: u16) -> radio2000::Result<()> {
        Ok(())
    }
    fn write(&mut self, _: &[f32]) -> radio2000::Result<()> {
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

/// Scenario: an unsupported codec is reported plainly.
#[test]
fn an_unsupported_codec_is_reported_plainly() {
    let file = File::open(fixture("tone-1s-opus.ogg")).expect("the Opus fixture is missing");
    let mut sink = Sinkhole;
    let error = match engine::play_until(
        file,
        &mut sink,
        &AtomicBool::new(false),
        &AtomicBool::new(false),
        &mut |_| {},
    ) {
        Ok(_) => panic!("the Opus stream decoded, which it should not"),
        Err(error) => error.to_string(),
    };
    assert!(
        error.contains("cannot play this stream's audio"),
        "the message does not say what is wrong: {error}"
    );
    assert!(
        error.contains("MP3 and AAC"),
        "the message does not name what plays: {error}"
    );
}
