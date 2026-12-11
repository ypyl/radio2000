//! The one loop: pull packets, decode them, feed the sink, stop when asked.

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::{MediaSourceStream, ReadOnlySource};
use symphonia::core::meta::MetadataOptions;

use crate::error::{Error, Result};
use crate::sink::Sink;

/// What the stream says about itself once the first frames are read.
#[derive(Debug, Clone, Copy)]
pub struct StreamFormat {
    /// Samples per second.
    pub sample_rate: u32,
    /// Channel count.
    pub channels: u16,
}

/// What the play loop reports while it runs.
#[derive(Debug, Clone, Copy)]
pub enum Progress {
    /// The stream's own format, once the decoder knows it.
    Format(StreamFormat),
    /// Whole seconds of audio written since the listen started.
    ///
    /// The count comes from the frames written rather than a clock, so it stops
    /// while the stream is stalled instead of running ahead of it.
    Second(u64),
}

/// The rate the stream announces.
///
/// It has to announce one, and it has to be a rate a sink can use: the frame
/// count and the converter's step are both divided by it, so a zero would panic
/// on the first second or spin the converter.
fn rate(announced: Option<u32>) -> Result<u32> {
    match announced {
        Some(rate) if rate > 0 => Ok(rate),
        _ => Err(Error::Stream(
            "the stream does not say a sample rate this build can play".to_string(),
        )),
    }
}

/// What a listen did.
#[derive(Debug, Clone, Copy)]
pub struct Report {
    /// Frames written to the sink.
    pub frames: u64,
    /// Samples per second of those frames.
    pub sample_rate: u32,
    /// Channel count of those frames.
    pub channels: u16,
}

/// Plays everything the reader carries, until the duration expires or it ends.
///
/// The reader is what the ICY layer hands over: audio bytes only. A duration of
/// `None` plays until the stream ends.
pub fn play<R>(
    reader: R,
    sink: &mut dyn Sink,
    max_seconds: Option<f64>,
    on_progress: &mut dyn FnMut(Progress),
) -> Result<Report>
where
    R: Read + Send + Sync + 'static,
{
    play_until(
        reader,
        sink,
        max_seconds,
        &AtomicBool::new(false),
        &AtomicBool::new(false),
        on_progress,
    )
}

/// Plays until the duration expires, the stream ends, or `stop` is set.
///
/// The stop flag is what lets the window move to another station without
/// waiting for the current one to fail or finish. While `paused` is set the
/// stream is still read but nothing is decoded, written, or counted, so playing
/// again is at live and the listening time does not run.
pub fn play_until<R>(
    reader: R,
    sink: &mut dyn Sink,
    max_seconds: Option<f64>,
    stop: &AtomicBool,
    paused: &AtomicBool,
    on_progress: &mut dyn FnMut(Progress),
) -> Result<Report>
where
    R: Read + Send + Sync + 'static,
{
    let source = MediaSourceStream::new(Box::new(ReadOnlySource::new(reader)), Default::default());
    let mut format = symphonia::default::get_probe()
        .probe(
            &Hint::new(),
            source,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|err| Error::Stream(format!("cannot read this stream: {err}")))?;

    let (track_id, sample_rate, channels, mut decoder) = {
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| Error::Stream("the stream carries no audio track".to_string()))?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|params| params.audio())
            .ok_or_else(|| Error::Stream("the stream does not describe its audio".to_string()))?;
        let sample_rate = rate(params.sample_rate)?;
        let channels = params
            .channels
            .as_ref()
            .map(|channels| channels.count())
            .unwrap_or(2)
            .clamp(1, u16::MAX as usize) as u16;
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .map_err(|err| {
                Error::Stream(format!(
                    "this build cannot play this stream's audio; it plays MP3 and AAC ({err})"
                ))
            })?;
        (track.id, sample_rate, channels, decoder)
    };

    sink.open(sample_rate, channels)?;
    on_progress(Progress::Format(StreamFormat {
        sample_rate,
        channels,
    }));

    let mut frames = 0u64;
    let mut reported = 0u64;
    let mut buffer: Vec<f32> = Vec::new();
    let mut stopped = false;
    loop {
        if stop.load(Ordering::Relaxed) {
            stopped = true;
            break;
        }
        if let Some(max) = max_seconds
            && frames as f64 >= max * f64::from(sample_rate)
        {
            break;
        }
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(SymphoniaError::ResetRequired) => break,
            Err(err) => return Err(Error::Stream(format!("the stream stopped: {err}"))),
        };
        if packet.track_id != track_id {
            continue;
        }
        if paused.load(Ordering::Relaxed) {
            // Keep the stream drained and at live without decoding what nobody
            // hears, and empty the device's cushion so no stale audio returns.
            sink.flush();
            continue;
        }
        match decoder.decode(&packet) {
            Ok(audio) => {
                buffer.resize(audio.samples_interleaved(), 0.0);
                audio.copy_to_slice_interleaved(&mut buffer);
                sink.write(&buffer)?;
                frames += (buffer.len() / usize::from(channels)) as u64;
                let seconds = frames / u64::from(sample_rate);
                if seconds > reported {
                    reported = seconds;
                    on_progress(Progress::Second(seconds));
                }
            }
            // A damaged packet is skipped; stations drop frames all the time.
            Err(SymphoniaError::DecodeError(_)) | Err(SymphoniaError::IoError(_)) => continue,
            Err(err) => return Err(Error::Stream(format!("the stream stopped: {err}"))),
        }
    }

    // The listener moved on, so what the sink still holds is the station they
    // left: drop it instead of playing it under the next station. The other
    // exits keep their drain, because there the buffered audio is the rest of
    // the listen.
    if stopped {
        sink.flush();
    }
    sink.finish()?;
    Ok(Report {
        frames,
        sample_rate,
        channels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rate that is missing or zero cannot be divided by, so it is refused in
    /// the same one sentence a missing one gets.
    #[test]
    fn a_stream_without_a_usable_rate_is_refused() {
        assert_eq!(rate(Some(44_100)).unwrap(), 44_100);
        for announced in [None, Some(0)] {
            let error = match rate(announced) {
                Ok(rate) => panic!("a rate of {announced:?} was accepted as {rate}"),
                Err(error) => error,
            };
            assert!(
                error.to_string().contains("sample rate"),
                "{announced:?} gave {error}"
            );
        }
    }
}
