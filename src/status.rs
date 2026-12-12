//! The lines the window shows about a stream, cleaned for the screen.

/// The line while a retry waits, so the listener knows why the sound stopped.
pub fn reconnecting(attempt: u32, seconds: u64) -> String {
    format!("reconnecting in {seconds}s (attempt {attempt})")
}

/// How much of a station's title the now-playing line shows.
pub(crate) const TITLE_LIMIT: usize = 200;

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
    fn a_title_with_control_characters_is_cleaned() {
        assert_eq!(
            one_line("\u{7}Artist - Track\u{7}", TITLE_LIMIT),
            "Artist - Track"
        );
    }

    #[test]
    fn a_control_only_title_cleans_to_nothing() {
        assert_eq!(one_line("\u{7}\u{1b}", TITLE_LIMIT), "");
    }

    #[test]
    fn a_long_title_is_capped() {
        let title = "x".repeat(500);
        assert_eq!(one_line(&title, TITLE_LIMIT).len(), TITLE_LIMIT);
    }
}
