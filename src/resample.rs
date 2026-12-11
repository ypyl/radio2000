//! Turning a stream's rate and channel count into what the device plays.
//!
//! A station sends what it sends: 22050 Hz mono is as real as 44100 Hz stereo,
//! and an output device offers what it offers. The sink asks for the device's
//! own format when the stream's does not exist there, and this is the bridge.

/// A rate and a channel count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Format {
    /// Frames per second.
    pub rate: u32,
    /// Channels per frame.
    pub channels: u16,
}

impl Format {
    /// A format from its parts.
    pub fn new(rate: u32, channels: u16) -> Self {
        Format { rate, channels }
    }
}

/// The widest frame this converter interpolates. Radio is one or two channels.
const WIDEST: usize = 8;

/// Converts interleaved `f32` frames from one format to another.
///
/// The rate is resampled by linear interpolation, which is enough for a radio
/// stream and costs almost nothing. Channels are copied, duplicated or averaged.
#[derive(Debug)]
pub struct Converter {
    from: Format,
    to: Format,
    /// Input frames per output frame.
    step: f64,
    /// Where the next output frame sits between the previous and the current one.
    position: f64,
    /// The frame before the one being written, for interpolation.
    previous: [f32; WIDEST],
    /// Whether the first frame has been written, so a stream starts at its own
    /// level instead of ramping up from silence.
    started: bool,
}

impl Converter {
    /// A converter from one format to another.
    pub fn new(from: Format, to: Format) -> Converter {
        Converter {
            from,
            to,
            step: f64::from(from.rate) / f64::from(to.rate.max(1)),
            position: 0.0,
            previous: [0.0; WIDEST],
            started: false,
        }
    }

    /// True when the stream already is what the device wants.
    pub fn passthrough(&self) -> bool {
        self.from == self.to
    }

    /// Converts interleaved frames, appending the result to `out`.
    ///
    /// A frame that is not the width the converter was built for is dropped: a
    /// stream that changes its channel count mid-packet is a broken stream, not
    /// something to guess about.
    pub fn convert(&mut self, input: &[f32], out: &mut Vec<f32>) {
        if self.passthrough() {
            out.extend_from_slice(input);
            return;
        }
        let width = usize::from(self.from.channels);
        if width == 0 || width > WIDEST {
            return;
        }
        for frame in input.chunks_exact(width) {
            if self.from.rate == self.to.rate {
                self.write(frame, out);
            } else {
                self.resample(frame, out);
            }
        }
    }

    /// Writes one frame in the output's channel layout.
    fn write(&self, frame: &[f32], out: &mut Vec<f32>) {
        match (self.from.channels, self.to.channels) {
            (1, 2) => {
                out.push(frame[0]);
                out.push(frame[0]);
            }
            (2, 1) => out.push((frame[0] + frame[1]) * 0.5),
            (from, to) if from == to => out.extend_from_slice(frame),
            // Neither mono nor stereo is what a radio station sends; keep the
            // first channel rather than invent a mix.
            (_, to) => out.extend(std::iter::repeat_n(frame[0], usize::from(to))),
        }
    }

    /// Emits the output frames that fall inside this input frame's interval.
    fn resample(&mut self, frame: &[f32], out: &mut Vec<f32>) {
        let width = usize::from(self.from.channels);
        if !self.started {
            // The stream's first frame is heard as it is, not as a ramp from
            // the zero this converter was built with.
            self.started = true;
            self.previous[..width].copy_from_slice(frame);
            self.write(frame, out);
            self.position = self.step;
            return;
        }
        let mut mixed = [0.0f32; WIDEST];
        while self.position < 1.0 {
            let at = self.position as f32;
            for (index, sample) in frame.iter().enumerate() {
                let previous = self.previous[index];
                mixed[index] = previous + (sample - previous) * at;
            }
            self.write(&mixed[..width], out);
            self.position += self.step;
        }
        self.position -= 1.0;
        self.previous[..width].copy_from_slice(frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mono(samples: &[f32]) -> Vec<f32> {
        let mut out = Vec::new();
        Converter::new(Format::new(48_000, 1), Format::new(48_000, 2)).convert(samples, &mut out);
        out
    }

    #[test]
    fn a_matching_format_is_passed_through() {
        let mut converter = Converter::new(Format::new(44_100, 2), Format::new(44_100, 2));
        let input = vec![0.1, -0.1, 0.2, -0.2];
        let mut out = Vec::new();
        converter.convert(&input, &mut out);
        assert!(converter.passthrough());
        assert_eq!(out, input);
    }

    #[test]
    fn mono_reaches_both_channels() {
        assert_eq!(mono(&[0.5, -0.5]), vec![0.5, 0.5, -0.5, -0.5]);
    }

    #[test]
    fn stereo_is_averaged_to_mono() {
        let mut converter = Converter::new(Format::new(48_000, 2), Format::new(48_000, 1));
        let mut out = Vec::new();
        converter.convert(&[0.5, -0.5, 1.0, 0.0], &mut out);
        assert_eq!(out, vec![0.0, 0.5]);
    }

    #[test]
    fn a_second_stays_a_second_when_the_rate_changes() {
        let mut converter = Converter::new(Format::new(22_050, 1), Format::new(48_000, 2));
        let input = vec![0.25f32; 22_050];
        let mut out = Vec::new();
        converter.convert(&input, &mut out);

        let frames = out.len() / 2;
        assert!(
            (47_975..=48_025).contains(&frames),
            "one second became {frames} frames"
        );
        assert!(
            out.iter().all(|sample| (*sample - 0.25).abs() < 1e-6),
            "a constant did not stay constant"
        );
        // Both channels carry the same sample.
        assert_eq!(out[0], out[1]);
    }

    #[test]
    fn a_quiet_signal_stays_quiet() {
        let mut converter = Converter::new(Format::new(22_050, 1), Format::new(48_000, 2));
        let mut out = Vec::new();
        converter.convert(&vec![0.0f32; 1024], &mut out);
        assert!(out.iter().all(|sample| *sample == 0.0));
    }

    /// A device that runs slower than the station is the shape that emits fewer
    /// frames than it reads, and it keeps a second a second too.
    #[test]
    fn a_second_stays_a_second_when_the_rate_falls() {
        let mut converter = Converter::new(Format::new(48_000, 2), Format::new(44_100, 2));
        let mut out = Vec::new();
        converter.convert(&vec![0.25f32; 48_000 * 2], &mut out);

        let frames = out.len() / 2;
        assert!(
            (44_075..=44_125).contains(&frames),
            "one second became {frames} frames"
        );
        assert!(
            out.iter().all(|sample| (*sample - 0.25).abs() < 1e-6),
            "a constant did not stay constant"
        );
    }
}
