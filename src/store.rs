//! The state kept between sessions: which station, the volume, and styles.
//!
//! ADR 0004 decides the file and its shape. The reader is deliberately
//! forgiving: a file that cannot be read is the same as no file, because the
//! state is a convenience and never something the listener has to fix.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::sink;

/// The most the app will read from the state file. Anything past it is not state.
const LIMIT: u64 = 64 * 1024;

/// The app's own directory in the user's profile, or `None` when the profile
/// is unknown. Everything the app keeps for itself goes here.
pub fn profile_dir() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(appdata).join("radio2000"))
}

/// Writes a file the app keeps, whole or not at all.
///
/// The text goes to a file beside the target and is renamed over it, so a reader
/// sees the old file or the new one and never half of either. A write that
/// cannot finish leaves the old file and removes what it wrote.
pub fn write_atomically(path: &Path, text: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let temp = path.with_file_name(name);
    let written = fs::write(&temp, text).and_then(|()| fs::rename(&temp, path));
    if written.is_err() {
        let _ = fs::remove_file(&temp);
    }
    written
}

/// What the last session left behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    /// The address of the station that was selected.
    pub station: Option<String>,
    /// The output volume, as a percentage.
    pub volume: u32,
    /// The style of every station the app has learned, by address.
    pub styles: BTreeMap<String, String>,
}

impl Default for State {
    fn default() -> Self {
        State {
            station: None,
            volume: sink::FULL,
            styles: BTreeMap::new(),
        }
    }
}

/// The file the state lives in, and what it holds now.
#[derive(Debug)]
pub struct Store {
    path: PathBuf,
    state: State,
}

impl Store {
    /// The store in the user's profile, or `None` when there is no profile.
    pub fn in_profile() -> Option<Store> {
        Some(Store::at(profile_dir()?.join("state.conf")))
    }

    /// A store at this path, for a test or an unusual profile.
    pub fn at(path: impl Into<PathBuf>) -> Store {
        Store {
            path: path.into(),
            state: State::default(),
        }
    }

    /// The path the state is written to.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads the file, keeping what it found. A missing or broken file is the
    /// defaults, and never an error.
    pub fn load(&mut self) -> State {
        self.state = read(&self.path).unwrap_or_default();
        self.state.clone()
    }

    /// What the store holds now.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// Remembers the station and writes the file. A failed write is dropped.
    pub fn remember_station(&mut self, address: &str) {
        self.state.station = Some(address.to_string());
        let _ = self.save();
    }

    /// Remembers one station's style and writes the file. A failed write is
    /// dropped.
    pub fn remember_style(&mut self, address: &str, style: &str) {
        self.state
            .styles
            .insert(address.to_string(), style.to_string());
        let _ = self.save();
    }

    /// Remembers several styles with one write, for an import.
    pub fn remember_styles<'a>(&mut self, styles: impl IntoIterator<Item = (&'a str, &'a str)>) {
        for (address, style) in styles {
            self.state
                .styles
                .insert(address.to_string(), style.to_string());
        }
        let _ = self.save();
    }

    /// Remembers the volume and writes the file. A failed write is dropped.
    pub fn remember_volume(&mut self, percent: u32) {
        self.state.volume = percent.min(sink::FULL);
        let _ = self.save();
    }

    fn save(&self) -> io::Result<()> {
        let mut text = String::new();
        if let Some(station) = &self.state.station {
            text.push_str("station=");
            text.push_str(station);
            text.push('\n');
        }
        text.push_str("volume=");
        text.push_str(&self.state.volume.to_string());
        text.push('\n');
        // A repeating key, one line per station. The address is separated from
        // the style by a tab, because an address carries `=` in its query string.
        for (address, style) in &self.state.styles {
            text.push_str("style=");
            text.push_str(address);
            text.push('\t');
            text.push_str(style);
            text.push('\n');
        }

        write_atomically(&self.path, &text)
    }
}

fn read(path: &Path) -> Option<State> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(LIMIT)
        .read_to_end(&mut bytes)
        .ok()?;
    let text = String::from_utf8(bytes).ok()?;
    Some(parse(&text))
}

fn parse(text: &str) -> State {
    let mut state = State::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "station" if !value.is_empty() => state.station = Some(value.to_string()),
            // A volume past full, below silent, or not a number is the default
            // rather than a clamp: the file is not a place to invent a value.
            "volume" => {
                state.volume = value
                    .parse::<u32>()
                    .ok()
                    .filter(|percent| *percent <= sink::FULL)
                    .unwrap_or(sink::FULL);
            }
            "style" => {
                if let Some((address, style)) = value.split_once('\t') {
                    let address = address.trim();
                    let style = style.trim();
                    if !address.is_empty() && !style.is_empty() {
                        state.styles.insert(address.to_string(), style.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(name: &str) -> PathBuf {
        let dir = PathBuf::from(".tmp");
        std::fs::create_dir_all(&dir).expect("cannot make .tmp");
        let path = dir.join(name);
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn the_state_round_trips() {
        let path = path("store-round-trip.conf");
        let mut store = Store::at(&path);
        store.remember_station("https://example.test/a?x=1");
        store.remember_volume(40);

        let mut read_back = Store::at(&path);
        let state = read_back.load();
        assert_eq!(state.station.as_deref(), Some("https://example.test/a?x=1"));
        assert_eq!(state.volume, 40);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_missing_file_is_the_defaults() {
        let mut store = Store::at(path("store-missing.conf"));
        assert_eq!(store.load(), State::default());
    }

    #[test]
    fn a_file_that_is_not_state_is_the_defaults() {
        let path = path("store-not-state.conf");
        std::fs::write(&path, [0xff, 0xfe, 0x00, 0x01]).expect("cannot write");
        let mut store = Store::at(&path);
        assert_eq!(store.load(), State::default());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn only_the_first_sixty_four_kilobytes_are_state() {
        let path = path("store-too-long.conf");
        let mut text = String::new();
        while text.len() < LIMIT as usize {
            text.push_str("# padding padding padding padding padding\n");
        }
        text.push_str("station=https://example.test/past-the-limit\n");
        std::fs::write(&path, text).expect("cannot write");
        let mut store = Store::at(&path);
        assert_eq!(store.load().station, None);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn unknown_keys_and_broken_lines_are_skipped() {
        let path = path("store-extra-keys.conf");
        std::fs::write(
            &path,
            "colour=blue\nthis line has no equals sign\n\n# a comment\nstation=https://example.test/a\nvolume=55\n",
        )
        .expect("cannot write");
        let mut store = Store::at(&path);
        let state = store.load();
        assert_eq!(state.station.as_deref(), Some("https://example.test/a"));
        assert_eq!(state.volume, 55);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_save_replaces_the_file_instead_of_appending() {
        let path = path("store-replace.conf");
        let mut store = Store::at(&path);
        store.remember_station("https://example.test/first");
        store.remember_station("https://example.test/second");

        let text = std::fs::read_to_string(&path).expect("cannot read");
        assert_eq!(text.matches("station=").count(), 1, "{text}");
        assert!(!text.contains("first"), "{text}");

        let mut read_back = Store::at(&path);
        assert_eq!(
            read_back.load().station.as_deref(),
            Some("https://example.test/second")
        );
        let _ = std::fs::remove_file(path);
    }

    /// Scenario: a volume the file cannot mean is full.
    #[test]
    fn a_volume_the_file_cannot_mean_is_full() {
        for line in ["volume=101\n", "volume=-5\n", "volume=loud\n", "volume=\n"] {
            let path = path("store-bad-volume.conf");
            std::fs::write(&path, line).expect("cannot write");
            let mut store = Store::at(&path);
            assert_eq!(store.load().volume, sink::FULL, "{line:?}");
            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn a_volume_below_full_is_kept() {
        let path = path("store-volume.conf");
        std::fs::write(&path, "volume=0\n").expect("cannot write");
        let mut store = Store::at(&path);
        assert_eq!(store.load().volume, 0);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_style_round_trips_with_its_address() {
        let path = path("store-styles.conf");
        let mut store = Store::at(&path);
        store.remember_style(
            "https://pub0102.101.ru:8443/stream/personal/aacp/64/261635?token=a=b",
            "ambient chill",
        );

        let mut read_back = Store::at(&path);
        let state = read_back.load();
        assert_eq!(
            state
                .styles
                .get("https://pub0102.101.ru:8443/stream/personal/aacp/64/261635?token=a=b")
                .map(String::as_str),
            Some("ambient chill")
        );
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_later_style_for_the_same_address_wins() {
        let path = path("store-style-twice.conf");
        std::fs::write(
            &path,
            "style=http://a.test/x\tfirst\nstyle=http://a.test/x\tsecond\n",
        )
        .expect("cannot write");
        let mut store = Store::at(&path);
        assert_eq!(
            store
                .load()
                .styles
                .get("http://a.test/x")
                .map(String::as_str),
            Some("second")
        );
        let _ = std::fs::remove_file(path);
    }
}
