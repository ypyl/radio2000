//! Importing a station directory into a playlist of the app's own.
//!
//! SomaFM publishes its channels as one JSON document and gives each channel a
//! `.pls` playlist of direct stream addresses. The import reads both, keeps the
//! best MP3 address of each channel, and writes an extended M3U the app already
//! knows how to open. ADR 0005 decides the JSON side.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::error::{Error, Result};
use crate::playlist::Entry;
use crate::status;

/// The directory this import knows.
pub const SOMAFM: &str = "https://somafm.com";

/// The most the app will read from the directory document.
const DIRECTORY_LIMIT: u64 = 4 * 1024 * 1024;
/// The most the app will read from one channel's playlist.
const PLAYLIST_LIMIT: u64 = 64 * 1024;
/// How much of a station's title fits on one playlist line.
const TITLE_LIMIT: usize = 120;
/// How long a directory or playlist may take to answer.
const TIMEOUT: Duration = Duration::from_secs(10);

/// What an import wrote, and how much it found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    /// The playlist file that was written.
    pub path: PathBuf,
    /// The stations in it.
    pub written: usize,
    /// The channels the directory listed.
    pub listed: usize,
    /// The style of each station written, by address.
    pub styles: Vec<(String, String)>,
}

/// One channel of the directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    /// The name the directory gives it.
    pub title: String,
    /// The style it plays, as the directory words it.
    pub genre: Option<String>,
    /// The playlists it offers, best first as the directory sends them.
    pub playlists: Vec<Playlist>,
}

/// One playlist offer of a channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    /// Where the `.pls` lives, absolute or relative to the directory.
    pub url: String,
    /// `mp3`, `aac`, `aacp`, as the directory reports it.
    pub format: String,
    /// `highest`, `high`, `low`, as the directory reports it.
    pub quality: String,
}

/// Fetches the directory, resolves its channels, and writes `out`.
///
/// A channel whose playlist cannot be read is skipped and counted: a listener
/// would rather have 49 stations than none.
pub fn import(base: &str, out: &Path) -> Result<Imported> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(crate::stream::USER_AGENT)
        .timeout(TIMEOUT)
        .build()
        .map_err(|err| Error::Http(format!("cannot start the import: {err}")))?;

    let base = base.trim_end_matches('/');
    let document = fetch(&client, &format!("{base}/channels.json"), DIRECTORY_LIMIT)?;
    let channels = channels(&document)?;

    let mut entries = Vec::new();
    let mut styles = Vec::new();
    for channel in &channels {
        let Some(url) = best_playlist(channel) else {
            continue;
        };
        let Ok(playlist) = fetch(&client, &absolute(base, url), PLAYLIST_LIMIT) else {
            continue;
        };
        let Some(address) = first_stream(&playlist) else {
            continue;
        };
        if let Some(genre) = &channel.genre {
            styles.push((address.clone(), genre.clone()));
        }
        entries.push(Entry {
            title: channel.title.clone(),
            address,
        });
    }

    // A bad day at the directory must not empty a playlist that worked
    // yesterday, so nothing resolved is a failure and the old file stays.
    if entries.is_empty() {
        return Err(Error::Http(format!(
            "none of the {} channels could be resolved, so {out} was left alone",
            channels.len(),
            out = out.display()
        )));
    }

    let text = playlist_text(&entries);
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    crate::store::write_atomically(out, &text)?;
    Ok(Imported {
        path: out.to_path_buf(),
        written: entries.len(),
        listed: channels.len(),
        styles,
    })
}

fn fetch(client: &reqwest::blocking::Client, url: &str, limit: u64) -> Result<String> {
    let response = client
        .get(url)
        .send()
        .map_err(|err| Error::Http(format!("{url}: {err}")))?;
    let status = response.status();
    if !status.is_success() {
        return Err(Error::Http(format!(
            "{url}: the directory answered {status}"
        )));
    }
    let mut bytes = Vec::new();
    response
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|err| Error::Http(format!("{url}: {err}")))?;
    if bytes.len() as u64 > limit {
        return Err(Error::Http(format!(
            "{url}: the answer is larger than the {limit} bytes this import reads"
        )));
    }
    String::from_utf8(bytes).map_err(|_| Error::Http(format!("{url}: the answer is not text")))
}

/// Reads the channels of the directory document.
///
/// Every field takes a default, so a document that grows, loses or renames a
/// field still imports what it can. A document that is not JSON at all is an
/// error: there is nothing to import and the listener should know why.
pub fn channels(document: &str) -> Result<Vec<Channel>> {
    let value: Value = serde_json::from_str(document)
        .map_err(|err| Error::Http(format!("the directory is not readable JSON: {err}")))?;
    let list = value
        .get("channels")
        .and_then(Value::as_array)
        .ok_or_else(|| Error::Http("the directory lists no channels".to_string()))?;

    Ok(list
        .iter()
        .filter_map(|item| {
            let title = item.get("title").and_then(Value::as_str)?.to_string();
            let genre = item
                .get("genre")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|genre| !genre.is_empty())
                .map(str::to_string);
            let playlists = item
                .get("playlists")
                .and_then(Value::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(|entry| {
                            Some(Playlist {
                                url: entry.get("url").and_then(Value::as_str)?.to_string(),
                                format: text(entry, "format"),
                                quality: text(entry, "quality"),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            Some(Channel {
                title,
                genre,
                playlists,
            })
        })
        .collect())
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// The playlist worth fetching: the best MP3, then any MP3, then whatever the
/// channel offers first.
fn best_playlist(channel: &Channel) -> Option<&str> {
    let by = |format: &str, quality: &str| {
        channel
            .playlists
            .iter()
            .find(|playlist| {
                playlist.format.eq_ignore_ascii_case(format)
                    && playlist.quality.eq_ignore_ascii_case(quality)
            })
            .map(|playlist| playlist.url.as_str())
    };
    by("mp3", "highest")
        .or_else(|| {
            channel
                .playlists
                .iter()
                .find(|p| p.format.eq_ignore_ascii_case("mp3"))
                .map(|p| p.url.as_str())
        })
        .or_else(|| {
            channel
                .playlists
                .first()
                .map(|playlist| playlist.url.as_str())
        })
}

/// The first direct stream address in a `.pls` playlist.
///
/// The format is line oriented: `FileN=<address>`. Only an HTTP or HTTPS
/// address is a stream; anything else is not written.
pub fn first_stream(playlist: &str) -> Option<String> {
    playlist
        .lines()
        .filter_map(|line| line.trim().split_once('='))
        .find(|(key, _)| key.eq_ignore_ascii_case("File1"))
        .map(|(_, address)| address.trim().to_string())
        .filter(|address| address.starts_with("http://") || address.starts_with("https://"))
}

fn absolute(base: &str, url: &str) -> String {
    if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else {
        format!("{base}{url}")
    }
}

/// The playlist text for these stations.
///
/// A station's title is untrusted text from the directory, and this file is
/// line oriented: a line break would start a new entry and a leading `#` would
/// be a directive. The title is flattened to one line first.
pub fn playlist_text(entries: &[Entry]) -> String {
    let mut text = String::from("#EXTM3U\n");
    for entry in entries {
        text.push_str("#EXTINF:-1,");
        text.push_str(&status::one_line(&entry.title, TITLE_LIMIT));
        text.push('\n');
        text.push_str(entry.address.trim());
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
    }

    #[test]
    fn the_directory_document_is_read_into_channels() {
        let channels = channels(&fixture("somafm-channels.json")).expect("cannot read the fixture");
        assert_eq!(channels.len(), 2);
        assert_eq!(channels[0].title, "Drone Zone");
        assert_eq!(channels[1].title, "Groove Salad");
        assert_eq!(channels[1].playlists[0].format, "mp3");
        assert_eq!(channels[1].playlists[0].quality, "highest");
    }

    #[test]
    fn the_directory_genre_is_kept_for_the_style_column() {
        let channels = channels(&fixture("somafm-channels.json")).expect("cannot read the fixture");
        assert_eq!(channels[0].genre.as_deref(), Some("ambient"));
        assert_eq!(channels[1].genre.as_deref(), Some("ambient|electronic"));
    }

    #[test]
    fn the_best_playlist_is_the_highest_mp3() {
        let channels = channels(&fixture("somafm-channels.json")).expect("cannot read the fixture");
        let url = best_playlist(&channels[1]).expect("no playlist");
        assert!(url.contains("groovesalad"), "{url}");
        assert!(url.ends_with(".pls"), "{url}");
    }

    #[test]
    fn a_channel_without_playlists_is_skipped() {
        let document = r#"{"channels":[{"title":"Nothing"},{"title":"One","playlists":[{"url":"/a.pls","format":"mp3","quality":"highest"}]}]}"#;
        let channels = channels(document).expect("cannot read the document");
        assert_eq!(channels.len(), 2);
        assert!(best_playlist(&channels[0]).is_none());
    }

    #[test]
    fn a_document_that_is_not_json_is_an_error() {
        let error = channels("<html>not a directory</html>").expect_err("not JSON and accepted");
        assert!(error.to_string().contains("not readable JSON"), "{error}");
    }

    #[test]
    fn the_first_stream_address_wins() {
        let playlist = fixture("somafm-groovesalad.pls");
        assert_eq!(
            first_stream(&playlist).as_deref(),
            Some("https://ice6.somafm.com/groovesalad-128-mp3")
        );
    }

    #[test]
    fn a_playlist_without_an_http_address_gives_nothing() {
        assert_eq!(first_stream("[playlist]\nFile1=file:///etc/passwd\n"), None);
        assert_eq!(first_stream(""), None);
    }

    #[test]
    fn a_relative_playlist_address_joins_the_directory() {
        assert_eq!(
            absolute("https://somafm.com", "/a.pls"),
            "https://somafm.com/a.pls"
        );
        assert_eq!(
            absolute("https://somafm.com", "https://api.somafm.com/a.pls"),
            "https://api.somafm.com/a.pls"
        );
    }

    /// Scenario: a title with a line break stays one entry.
    #[test]
    fn a_title_with_a_line_break_stays_one_entry() {
        let entries = vec![Entry {
            title: "Drone Zone\n#EXTINF:-1,Injected\r\nSecond".to_string(),
            address: "https://ice.somafm.com/dronezone".to_string(),
        }];
        let text = playlist_text(&entries);

        // The title's own words must not become lines of their own.
        assert_eq!(text.lines().count(), 3, "{text}");
        let parsed = crate::playlist::parse(&text);
        assert_eq!(parsed.len(), 1, "{text}");
        assert_eq!(parsed[0].title, "Drone Zone #EXTINF:-1,Injected Second");
    }
}
