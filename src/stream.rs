//! Opening a station address and reading what it says about itself.

use std::time::Duration;

use reqwest::blocking::Response;

use crate::error::{Error, Result};
use crate::icy::IcyReader;

/// How long a station may send nothing before the listen is treated as dropped.
///
/// A radio stream sends a little audio many times a second, so silence is not
/// buffering. The client applies this to each read, not to the whole request:
/// a whole-request limit would cut a listen short after ten seconds.
pub const SILENCE: Duration = Duration::from_secs(10);

/// An open station: its audio, and the headers it answered with.
pub struct Station {
    /// Audio bytes only, metadata blocks stripped.
    pub reader: IcyReader<Response>,
    /// The name the station announces, if any.
    pub name: Option<String>,
    /// The bitrate the station announces, in kbps.
    pub bitrate: Option<String>,
    /// The genre the station announces, if any.
    pub genre: Option<String>,
    /// The content type it answered with.
    pub content_type: Option<String>,
}

/// How the request names itself.
///
/// The hyphen is not decoration. SomaFM answers 403 to a user agent with `radio`
/// followed by a digit, so `radio2000/0.0.0` is refused while `radio-2000/0.0.0`
/// is served (2026-12-09, nine user agents probed against
/// `ice6.somafm.com/groovesalad-128-mp3`). The test below keeps it that way.
pub const USER_AGENT: &str = concat!("radio-2000/", env!("CARGO_PKG_VERSION"));

/// Opens a station address and asks for its metadata.
///
/// The `User-Agent` matters: some directories and stations refuse a request that
/// does not name itself.
pub fn open(url: &str, on_title: impl FnMut(&str) + Send + 'static) -> Result<Station> {
    open_within(url, SILENCE, on_title)
}

/// Opens a station, giving up when it sends nothing for `silence`.
///
/// The limit is an argument so a test can use milliseconds instead of the ten
/// seconds a listener gets.
pub fn open_within(
    url: &str,
    silence: Duration,
    on_title: impl FnMut(&str) + Send + 'static,
) -> Result<Station> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(silence)
        .build()
        .map_err(|err| Error::Http(format!("{url}: {err}")))?;
    let response = client
        .get(url)
        .header("Icy-MetaData", "1")
        .send()
        .map_err(|err| Error::Http(format!("{url}: {err}")))?;

    let status = response.status();
    if !status.is_success() {
        return Err(Error::Http(format!("{url}: the station answered {status}")));
    }

    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    };

    let name = header("icy-name");
    let bitrate = header("icy-br");
    let genre = header("icy-genre");
    let content_type = header("content-type");
    let metaint = header("icy-metaint")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);

    Ok(Station {
        reader: IcyReader::new(response, metaint, on_title),
        name,
        bitrate,
        genre,
        content_type,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The blocked shape: `radio` immediately followed by a digit.
    fn blocked(agent: &str) -> bool {
        let bytes = agent.as_bytes();
        bytes
            .windows(6)
            .any(|window| window[..5].eq_ignore_ascii_case(b"radio") && window[5].is_ascii_digit())
    }

    #[test]
    fn the_user_agent_is_not_the_blocked_shape() {
        assert!(
            !blocked(USER_AGENT),
            "{USER_AGENT} is the shape SomaFM refuses"
        );
        assert!(USER_AGENT.starts_with("radio-2000/"), "{USER_AGENT}");
        assert!(
            blocked("radio2000/0.0.0"),
            "the guard must catch the old name"
        );
    }
}
