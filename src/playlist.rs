//! Reading a playlist file into the stations the window lists.

use std::path::Path;

use crate::error::Result;

/// One station: the title the playlist gives it and the address to open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The `#EXTINF` title, or the address when the playlist carries none.
    pub title: String,
    /// The stream address.
    pub address: String,
}

impl Entry {
    /// The name the app calls this station.
    ///
    /// A playlist often carries a directory's identifier or another station's
    /// name instead of the station's own; the ones the app knows better are in
    /// `RENAMED`, keyed by a fragment of the address. The playlist file is the
    /// listener's and is never rewritten.
    pub fn name(&self) -> &str {
        renamed(&self.address).unwrap_or(&self.title)
    }
}

/// Stations whose playlist title is not their name, by a fragment of the
/// address. Everything here was checked against the stream and its directory on
/// 2026-12-11; nothing is inferred from the title.
const RENAMED: &[(&str, &str)] = &[
    // The title is radiojar's mount id, and `icy-name` repeats it.
    ("atr1e8aswa5tv", "Size Radio"),
    // SomaFM's `brfm`: the playlist names a different station entirely.
    ("brfm", "Black Rock FM"),
    // 101.ru's page for channel 261635 titles this listener-made channel.
    ("261635", "Free Rock"),
];

/// The name the app knows this address by, if the playlist's title is not it.
fn renamed(address: &str) -> Option<&'static str> {
    let address = address.to_ascii_lowercase();
    RENAMED
        .iter()
        .find(|(fragment, _)| address.contains(fragment))
        .map(|(_, name)| *name)
}

/// Reads a `.m3u` or `.m3u8` file.
pub fn load(path: impl AsRef<Path>) -> Result<Vec<Entry>> {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)?;
    Ok(parse(&text))
}

/// Reads the entries of an extended M3U list.
///
/// Blank lines, `#EXTM3U`, other comments and anything that is not an `http` or
/// `https` address are skipped: a stale line in someone's playlist must not stop
/// the rest of it from opening.
pub fn parse(text: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut pending: Option<String> = None;
    for line in text.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXTINF:") {
            pending = rest
                .split_once(',')
                .map(|(_, title)| title.trim().to_string())
                .filter(|title| !title.is_empty());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if !(line.starts_with("http://") || line.starts_with("https://")) {
            continue;
        }
        let title = pending.take().unwrap_or_else(|| line.to_string());
        entries.push(Entry {
            title,
            address: line.to_string(),
        });
    }
    entries
}
