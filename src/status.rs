//! The now-playing line and the status line under the list.

/// The format of what is playing, in the shape a foobar2000 listener reads.
///
/// A station that announces no bitrate still gets a line: the gap says so
/// instead of pushing the other facts out of place.
pub fn line(codec: Option<&str>, bitrate: Option<&str>, sample_rate: u32, channels: u16) -> String {
    let codec = codec.unwrap_or("audio");
    let bitrate = match bitrate {
        Some(kbps) => format!("{kbps} kbps"),
        None => "bitrate unknown".to_string(),
    };
    let layout = match channels {
        1 => "mono".to_string(),
        2 => "stereo".to_string(),
        other => format!("{other} channels"),
    };
    format!("{codec} | {bitrate} | {sample_rate} Hz | {layout}")
}

/// The whole line: the format, then how long this station has been playing.
pub fn playing(
    codec: Option<&str>,
    bitrate: Option<&str>,
    sample_rate: u32,
    channels: u16,
    seconds: u64,
) -> String {
    format!(
        "{} | {}",
        line(codec, bitrate, sample_rate, channels),
        elapsed(seconds)
    )
}

/// The line while a retry waits, so the listener knows why the sound stopped.
pub fn reconnecting(attempt: u32, seconds: u64) -> String {
    format!("reconnecting in {seconds}s (attempt {attempt})")
}

/// Listening time as hours, minutes and seconds. Hours grow past two digits.
pub fn elapsed(seconds: u64) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

/// The last title the station announced.
///
/// A station sends an empty title when it has nothing new to say, so the line
/// keeps what it had instead of printing a blank.
#[derive(Debug, Default)]
pub struct TitleLine {
    current: Option<String>,
}

impl TitleLine {
    /// Takes a raw title from the stream and returns the line to show, if it
    /// changed.
    pub fn update(&mut self, raw: &str) -> Option<&str> {
        let title = one_line(raw, TITLE_LIMIT);
        if title.is_empty() {
            return None;
        }
        self.current = Some(title);
        self.current.as_deref()
    }

    /// The title currently shown, if any.
    pub fn current(&self) -> Option<&str> {
        self.current.as_deref()
    }
}

/// How much of a station's title the now-playing line shows.
const TITLE_LIMIT: usize = 200;

/// Keeps what one line can hold: no control characters, one space between
/// words, and a bounded length.
///
/// A station's title is untrusted text from the network. A raw escape sequence
/// would rewrite the listener's screen, and a line break would start a new line
/// in anything the title is written into, so both become spaces.
pub(crate) fn one_line(raw: &str, limit: usize) -> String {
    let spaced: String = raw
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect();
    spaced
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(limit)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_with_control_characters_is_cleaned() {
        let mut line = TitleLine::default();
        assert_eq!(
            line.update("\u{7}Artist - Track\u{7}"),
            Some("Artist - Track")
        );
    }

    #[test]
    fn a_control_only_title_keeps_the_previous_one() {
        let mut line = TitleLine::default();
        assert_eq!(line.update("first"), Some("first"));
        assert_eq!(line.update("\u{7}\u{1b}"), None);
        assert_eq!(line.current(), Some("first"));
    }

    #[test]
    fn a_long_title_is_capped() {
        let mut line = TitleLine::default();
        let title = "x".repeat(500);
        assert_eq!(line.update(&title).map(str::len), Some(200));
    }

    /// Scenario: the status line names the playing station's format.
    #[test]
    fn the_status_line_names_the_playing_stations_format() {
        assert_eq!(
            line(Some("MP3"), Some("128"), 44_100, 2),
            "MP3 | 128 kbps | 44100 Hz | stereo"
        );
    }

    /// Scenario: a station that announces no bitrate still shows its format.
    #[test]
    fn a_station_that_announces_no_bitrate_still_shows_its_format() {
        assert_eq!(
            line(Some("AAC"), None, 22_050, 1),
            "AAC | bitrate unknown | 22050 Hz | mono"
        );
        assert_eq!(
            line(None, Some("64"), 48_000, 2),
            "audio | 64 kbps | 48000 Hz | stereo"
        );
    }

    /// Scenario: the listening time is shown as hours, minutes and seconds.
    #[test]
    fn the_listening_time_is_shown_as_hours_minutes_and_seconds() {
        assert_eq!(elapsed(0), "00:00:00");
        assert_eq!(elapsed(9), "00:00:09");
        assert_eq!(elapsed(3851), "01:04:11");
        assert_eq!(elapsed(360_000), "100:00:00");
    }

    /// Scenario: the window says the station is reconnecting.
    #[test]
    fn the_reconnect_line_names_the_wait_and_the_attempt() {
        assert_eq!(
            reconnecting(3, 4),
            "reconnecting in 4s (attempt 3)",
            "the line a listener reads while a retry waits"
        );
    }

    #[test]
    fn the_playing_line_ends_with_the_listening_time() {
        assert_eq!(
            playing(Some("MP3"), Some("128"), 44_100, 2, 65),
            "MP3 | 128 kbps | 44100 Hz | stereo | 00:01:05"
        );
    }
}
