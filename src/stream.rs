//! Opening a station address and reading what it says about itself.

use reqwest::blocking::Response;

use crate::error::{Error, Result};
use crate::icy::IcyReader;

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

/// Opens a station address and asks for its metadata.
///
/// The `User-Agent` matters: some directories and stations refuse a request that
/// does not name itself.
pub fn open(url: &str, on_title: impl FnMut(&str) + Send + 'static) -> Result<Station> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(concat!("radio2000/", env!("CARGO_PKG_VERSION")))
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
