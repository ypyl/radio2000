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
