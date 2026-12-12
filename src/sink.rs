//! Where decoded audio goes.
//!
//! The sink boundary is what lets a test run the whole chain without a sound
//! card: the decoder does not know whether it feeds a device or a file.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::error::{Error, Result};
use crate::resample::{Converter, Format};

/// The loudest the output plays, as a percentage.
pub const FULL: u32 = 100;

/// What the first step above silent plays, as a fraction of full amplitude.
const QUIETEST: f32 = 0.0009;
/// What the top of the rail plays. A desktop listener never needs full, so the
/// rail stops at half amplitude.
const LOUDEST: f32 = 0.5;
/// How long a write waits for the device to make room before the device is
/// treated as stopped.
const STALLED: Duration = Duration::from_secs(5);
/// How often a waiting write looks at the queue.
const POLL: Duration = Duration::from_millis(10);

/// One sample at a volume percentage. Zero is silence and the top of the rail is
/// half amplitude.
///
/// The setting is a position on a tapered scale, not a fraction of full: the rail
/// spans the range a listener uses, from [`QUIETEST`] at its first step to
/// [`LOUDEST`] at the top, and divides it by the square of the position.
pub fn scale(sample: f32, volume: u32) -> f32 {
    let step = volume.min(FULL);
    if step == 0 {
        return 0.0;
    }
    // The first step is the quiet end; the top is the loud one.
    let span = (step - 1) as f32 / (FULL - 1) as f32;
    sample * (QUIETEST + (LOUDEST - QUIETEST) * span * span)
}

/// A destination for interleaved `f32` samples.
pub trait Sink {
    /// Prepares the destination for audio at this rate and channel count.
    fn open(&mut self, sample_rate: u32, channels: u16) -> Result<()>;
    /// Writes interleaved samples.
    fn write(&mut self, samples: &[f32]) -> Result<()>;
    /// Drops whatever is buffered and not yet played.
    ///
    /// A device queues ahead, so a pause has to empty that queue: without it the
    /// sound plays on past the button, and comes back stale.
    fn flush(&mut self) {}
    /// Closes the destination, flushing whatever is buffered.
    fn finish(&mut self) -> Result<()>;
}

/// Plays to the default output device.
pub struct CpalSink {
    queue: Arc<Mutex<VecDeque<f32>>>,
    volume: Arc<AtomicU32>,
    stream: Option<cpal::Stream>,
    /// What the stream sends, as the converter was built for.
    source: Format,
    /// What the device plays, which is what the queue holds.
    device: Format,
    converter: Converter,
    /// Samples of the device format that the queue may hold.
    capacity: usize,
    /// How long a write waits for the device before it is given up on.
    stalled: Duration,
}

impl Default for CpalSink {
    fn default() -> Self {
        let source = Format::new(44_100, 2);
        CpalSink {
            queue: Arc::new(Mutex::new(VecDeque::new())),
            volume: Arc::new(AtomicU32::new(FULL)),
            stream: None,
            source,
            device: source,
            converter: Converter::new(source, source),
            capacity: queue_capacity(source),
            stalled: STALLED,
        }
    }
}

/// Two seconds of the device's audio is enough of a cushion.
fn queue_capacity(format: Format) -> usize {
    (format.rate as usize)
        .saturating_mul(usize::from(format.channels))
        .saturating_mul(2)
}

impl CpalSink {
    /// A sink that does nothing until `open` picks a device.
    pub fn new() -> Self {
        Self::default()
    }

    /// A sink that plays at the volume this value holds, shared with the caller.
    pub fn with_volume(volume: Arc<AtomicU32>) -> Self {
        CpalSink {
            volume,
            ..CpalSink::default()
        }
    }

    /// Waits until the device has drained the queue back to its cushion.
    ///
    /// A device that never makes room is not slow, it has stopped. Waiting for
    /// its callback would wait forever, and no failure would ever reach the
    /// window, so the write fails and the retry rules take over.
    fn wait_for_room(&self) -> Result<()> {
        let started = Instant::now();
        loop {
            let queued = self
                .queue
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .len();
            if queued <= self.capacity {
                return Ok(());
            }
            if started.elapsed() >= self.stalled {
                return Err(Error::Audio(
                    "the output device stopped taking audio".to_string(),
                ));
            }
            std::thread::sleep(POLL);
        }
    }
}

impl Sink for CpalSink {
    fn open(&mut self, sample_rate: u32, channels: u16) -> Result<()> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| Error::Audio("no output device is available".to_string()))?;

        // A device format that matches the stream exactly needs no conversion,
        // so it is preferred. Otherwise the device runs at its own format and
        // the stream is converted into it.
        let source = Format::new(sample_rate, channels);
        let config = match exact_format(&device, source)? {
            Some(config) => config,
            None => own_format(&device)?,
        };
        let device_format = Format::new(config.sample_rate(), config.channels());
        // shortcut: linear interpolation, upgrade to a windowed-sinc resampler or a crate when a low-rate station is a daily one and the top end is audible.
        self.source = source;
        self.device = device_format;
        self.converter = Converter::new(source, device_format);
        self.capacity = queue_capacity(device_format);

        let queue = Arc::clone(&self.queue);
        let volume = Arc::clone(&self.volume);
        let output_channels = usize::from(config.channels());
        let stream = device
            .build_output_stream(
                config.config(),
                move |out: &mut [f32], _| {
                    let level = volume.load(Ordering::Relaxed);
                    let mut queue = queue.lock().unwrap_or_else(|err| err.into_inner());
                    for sample in out.iter_mut() {
                        *sample = scale(queue.pop_front().unwrap_or(0.0), level);
                    }
                    debug_assert!(out.len().is_multiple_of(output_channels));
                },
                |err| eprintln!("radio2000: audio device: {err}"),
                None,
            )
            .map_err(|err| Error::Audio(format!("cannot open the output device: {err}")))?;
        stream
            .play()
            .map_err(|err| Error::Audio(format!("cannot start the output device: {err}")))?;

        self.stream = Some(stream);
        Ok(())
    }

    fn write(&mut self, samples: &[f32]) -> Result<()> {
        if self.converter.passthrough() {
            let mut queue = self.queue.lock().unwrap_or_else(|err| err.into_inner());
            queue.extend(samples.iter().copied());
        } else {
            let mut converted = Vec::with_capacity(samples.len() * 3);
            self.converter.convert(samples, &mut converted);
            let mut queue = self.queue.lock().unwrap_or_else(|err| err.into_inner());
            queue.extend(converted);
        }
        // The device drains the queue from its own thread; wait here instead of
        // growing it without limit.
        self.wait_for_room()
    }

    fn flush(&mut self) {
        self.queue
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .clear();
    }

    fn finish(&mut self) -> Result<()> {
        // Let the device play out what was already decoded, so a three-second
        // listen lasts three seconds instead of cutting two seconds of buffer.
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline {
            let pending = self
                .queue
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .len();
            if pending == 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        self.stream = None;
        Ok(())
    }
}

/// A device format that matches the stream exactly, when the device offers one.
fn exact_format(
    device: &cpal::Device,
    source: Format,
) -> Result<Option<cpal::SupportedStreamConfig>> {
    let config = device
        .supported_output_configs()
        .map_err(|err| Error::Audio(format!("cannot read the device's formats: {err}")))?
        .filter(|range| range.channels() == source.channels)
        .filter(|range| matches!(range.sample_format(), cpal::SampleFormat::F32))
        .find_map(|range| range.try_with_sample_rate(source.rate));
    Ok(config)
}

/// The format the device would use for itself, as 32-bit float.
fn own_format(device: &cpal::Device) -> Result<cpal::SupportedStreamConfig> {
    let default = device
        .default_output_config()
        .map_err(|err| Error::Audio(format!("cannot read the device's format: {err}")))?;
    if matches!(default.sample_format(), cpal::SampleFormat::F32) {
        return Ok(default);
    }
    let at_default = device
        .supported_output_configs()
        .map_err(|err| Error::Audio(format!("cannot read the device's formats: {err}")))?
        .filter(|range| matches!(range.sample_format(), cpal::SampleFormat::F32))
        .find_map(|range| range.try_with_sample_rate(default.sample_rate()));
    if let Some(config) = at_default {
        return Ok(config);
    }
    device
        .supported_output_configs()
        .map_err(|err| Error::Audio(format!("cannot read the device's formats: {err}")))?
        .find(|range| matches!(range.sample_format(), cpal::SampleFormat::F32))
        .map(|range| range.with_max_sample_rate())
        .ok_or_else(|| Error::Audio("the output device offers no 32-bit float format".to_string()))
}

/// Writes 16-bit PCM to a WAV file, patching the sizes when it closes.
pub struct WavSink {
    writer: Option<BufWriter<File>>,
    data_bytes: u32,
    sample_rate: u32,
    channels: u16,
}

impl WavSink {
    /// A sink that will write to this path.
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let file = File::create(path.as_ref())?;
        Ok(WavSink {
            writer: Some(BufWriter::new(file)),
            data_bytes: 0,
            sample_rate: 44_100,
            channels: 2,
        })
    }
}

impl Sink for WavSink {
    fn open(&mut self, sample_rate: u32, channels: u16) -> Result<()> {
        self.sample_rate = sample_rate;
        self.channels = channels;
        let writer = self
            .writer
            .as_mut()
            .ok_or_else(|| Error::Io(std::io::Error::other("the file is already closed")))?;
        writer.write_all(&wav_header(sample_rate, channels, 0))?;
        Ok(())
    }

    fn write(&mut self, samples: &[f32]) -> Result<()> {
        let writer = self
            .writer
            .as_mut()
            .ok_or_else(|| Error::Io(std::io::Error::other("the file is already closed")))?;
        let mut bytes = Vec::with_capacity(samples.len() * 2);
        for sample in samples {
            let value = (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        writer.write_all(&bytes)?;
        // shortcut: the header's sizes are 32-bit, so a recording past 4 GiB
        // (about 6.7 hours of 44.1 kHz stereo) keeps 4 GiB in its header and
        // plays short. Upgrade to an RF64 header when a recording that long is a
        // real use.
        self.data_bytes = self.data_bytes.saturating_add(bytes.len() as u32);
        Ok(())
    }

    fn finish(&mut self) -> Result<()> {
        let Some(writer) = self.writer.take() else {
            return Ok(());
        };
        let mut file = writer
            .into_inner()
            .map_err(|err| Error::Io(std::io::Error::other(err.to_string())))?;
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&wav_header(
            self.sample_rate,
            self.channels,
            self.data_bytes,
        ))?;
        file.flush()?;
        Ok(())
    }
}

/// A canonical 44-byte WAV header for 16-bit PCM.
fn wav_header(sample_rate: u32, channels: u16, data_bytes: u32) -> [u8; 44] {
    let channels = u32::from(channels);
    let bits = 16u32;
    let block_align = channels * bits / 8;
    let byte_rate = sample_rate * block_align;
    let mut header = [0u8; 44];
    header[0..4].copy_from_slice(b"RIFF");
    header[4..8].copy_from_slice(&(36 + data_bytes).to_le_bytes());
    header[8..12].copy_from_slice(b"WAVE");
    header[12..16].copy_from_slice(b"fmt ");
    header[16..20].copy_from_slice(&16u32.to_le_bytes());
    header[20..22].copy_from_slice(&1u16.to_le_bytes());
    header[22..24].copy_from_slice(&(channels as u16).to_le_bytes());
    header[24..28].copy_from_slice(&sample_rate.to_le_bytes());
    header[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    header[32..34].copy_from_slice(&(block_align as u16).to_le_bytes());
    header[34..36].copy_from_slice(&(bits as u16).to_le_bytes());
    header[36..40].copy_from_slice(b"data");
    header[40..44].copy_from_slice(&data_bytes.to_le_bytes());
    header
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: the volume scales the sound.
    #[test]
    fn the_volume_scales_every_sample() {
        assert_eq!(scale(0.5, 0), 0.0);
        // Half the rail is about a quarter of the top, not half amplitude.
        let half = scale(1.0, 50);
        assert!((half - 0.125).abs() < 0.005, "half is {half}");
        // A percentage past the top is the top, not a boost.
        assert_eq!(scale(0.5, 500), 0.25);
    }

    /// Scenario: the low settings are quiet.
    #[test]
    fn the_low_settings_are_quiet() {
        assert!((scale(1.0, 1) - 0.0009).abs() < 1e-6);
        assert!(scale(1.0, 50) < 0.2, "half the rail is not a taper");
    }

    /// Scenario: the top of the rail is half amplitude.
    #[test]
    fn the_top_of_the_rail_is_half_amplitude() {
        assert_eq!(scale(1.0, FULL), 0.5);
        assert_eq!(scale(-1.0, FULL), -0.5);
    }

    #[test]
    fn the_header_names_the_format() {
        let header = wav_header(44_100, 2, 0);
        assert_eq!(&header[0..4], b"RIFF");
        assert_eq!(&header[8..12], b"WAVE");
        assert_eq!(
            u32::from_le_bytes(header[24..28].try_into().unwrap()),
            44_100
        );
        assert_eq!(u16::from_le_bytes(header[22..24].try_into().unwrap()), 2);
        assert_eq!(u16::from_le_bytes(header[34..36].try_into().unwrap()), 16);
    }

    /// Scenario: a device that stops is treated as dropped
    #[test]
    fn a_device_that_stops_is_treated_as_dropped() {
        let limit = Duration::from_millis(80);
        let mut sink = CpalSink {
            stalled: limit,
            ..CpalSink::default()
        };
        // One sample past the cushion, and no callback to drain it: the device
        // has stopped taking audio.
        let samples = vec![0.0; sink.capacity + 1];
        let started = Instant::now();

        let error = sink
            .write(&samples)
            .expect_err("a stalled device did not fail the write");

        let waited = started.elapsed();
        assert!(waited >= limit, "the write gave up after only {waited:?}");
        assert!(
            waited < Duration::from_secs(2),
            "the write waited {waited:?} to notice the device stopped"
        );
        assert!(
            error.to_string().contains("stopped taking audio"),
            "the error does not name the device: {error}"
        );
    }
}
