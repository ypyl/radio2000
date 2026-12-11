//! Scenario tests for the stop rule and the WAV sink.

use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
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

/// A reader that counts the bytes it hands over.
struct Counted<R> {
    inner: R,
    bytes: Arc<AtomicUsize>,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let read = self.inner.read(buf)?;
        self.bytes.fetch_add(read, Ordering::Relaxed);
        Ok(read)
    }
}

/// A sink that counts what reaches it, and can resume a paused listen.
#[derive(Default)]
struct Counter {
    samples: usize,
    flushes: usize,
    finished: bool,
    /// Clears the pause flag once this many flushes have happened.
    resume_after: Option<(usize, Arc<AtomicBool>)>,
}

impl Sink for Counter {
    fn open(&mut self, _: u32, _: u16) -> radio2000::Result<()> {
        Ok(())
    }

    fn write(&mut self, samples: &[f32]) -> radio2000::Result<()> {
        self.samples += samples.len();
        Ok(())
    }

    fn flush(&mut self) {
        self.flushes += 1;
        if let Some((after, pause)) = &self.resume_after
            && self.flushes >= *after
        {
            pause.store(false, Ordering::Relaxed);
        }
    }

    fn finish(&mut self) -> radio2000::Result<()> {
        self.finished = true;
        Ok(())
    }
}

/// A listen the listener stopped drops what the sink had buffered, so the next
/// station does not start over the last one's tail.
#[test]
fn a_stopped_listen_drops_what_it_buffered() {
    let stop = AtomicBool::new(false);
    let mut sink = Counter::default();
    let file = File::open(fixture()).expect("the tone fixture is missing");

    engine::play_until(
        file,
        &mut sink,
        None,
        &stop,
        &AtomicBool::new(false),
        &mut |progress| {
            if let engine::Progress::Second(1) = progress {
                stop.store(true, Ordering::Relaxed);
            }
        },
    )
    .expect("the stopped play failed");

    assert!(sink.samples > 0, "nothing played before the stop");
    assert_eq!(sink.flushes, 1, "the buffered audio was not dropped");
    assert!(sink.finished, "the sink was not closed");
}

/// Scenario: a paused station goes silent.
#[test]
fn a_paused_listen_writes_nothing_but_keeps_reading() {
    let size = std::fs::metadata(fixture())
        .expect("the tone fixture is missing")
        .len() as usize;
    let bytes = Arc::new(AtomicUsize::new(0));
    let paused = AtomicBool::new(true);
    let mut sink = Counter::default();
    let file = File::open(fixture()).expect("the tone fixture is missing");
    let reader = Counted {
        inner: file,
        bytes: Arc::clone(&bytes),
    };

    engine::play_until(
        reader,
        &mut sink,
        None,
        &AtomicBool::new(false),
        &paused,
        &mut |_| {},
    )
    .expect("the paused play failed");

    assert_eq!(sink.samples, 0, "samples were played while paused");
    assert!(sink.flushes > 0, "the sink was never drained");
    assert_eq!(
        bytes.load(Ordering::Relaxed),
        size,
        "the stream was not read while paused"
    );
}

/// Scenario: the listening time stops while paused.
#[test]
fn the_listening_time_stops_while_paused() {
    let paused = Arc::new(AtomicBool::new(false));
    let mut sink = Counter::default();
    let mut seconds = Vec::new();
    let pause_on_first = Arc::clone(&paused);
    let file = File::open(fixture()).expect("the tone fixture is missing");

    engine::play_until(
        file,
        &mut sink,
        None,
        &AtomicBool::new(false),
        &paused,
        &mut |progress| {
            if let engine::Progress::Second(second) = progress {
                seconds.push(second);
                pause_on_first.store(true, Ordering::Relaxed);
            }
        },
    )
    .expect("play failed");

    assert_eq!(seconds, vec![1], "the time ran on: {seconds:?}");
    assert!(sink.samples > 0, "nothing played before the pause");
}

/// Scenario: playing again continues at live.
#[test]
fn playing_again_writes_again() {
    let paused = Arc::new(AtomicBool::new(true));
    let mut sink = Counter {
        resume_after: Some((3, Arc::clone(&paused))),
        ..Counter::default()
    };
    let mut seconds = Vec::new();
    let file = File::open(fixture()).expect("the tone fixture is missing");

    engine::play_until(
        file,
        &mut sink,
        None,
        &AtomicBool::new(false),
        &paused,
        &mut |progress| {
            if let engine::Progress::Second(second) = progress {
                seconds.push(second);
            }
        },
    )
    .expect("play failed");

    assert!(sink.samples > 0, "nothing played after the resume");
    // The count picks up where it stopped, and never starts over at zero.
    assert!(!seconds.contains(&0), "the time restarted: {seconds:?}");
    assert!(seconds.windows(2).all(|pair| pair[0] < pair[1]));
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
