//! The list the window shows: order, selection, the playing station, the title.
//!
//! This is the whole of the list's behavior, kept away from the window so it can
//! be tested without rendering anything.

use std::collections::BTreeMap;

use crate::playlist::Entry;

/// What a column can sort by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortBy {
    /// The playlist's own order.
    #[default]
    Playlist,
    /// The station title.
    Title,
    /// The style the station announced or its directory gave it.
    Style,
}

impl SortBy {
    /// The column id the window, the store and the sorter share.
    pub fn column(self) -> &'static str {
        match self {
            SortBy::Playlist => "playlist",
            SortBy::Title => "station",
            SortBy::Style => "style",
        }
    }

    /// The sort a column id names, if the window has such a column.
    pub fn from_column(column: &str) -> Option<SortBy> {
        match column {
            "playlist" => Some(SortBy::Playlist),
            "station" => Some(SortBy::Title),
            "style" => Some(SortBy::Style),
            _ => None,
        }
    }
}

/// The stations, in the order shown, with one selected and at most one playing.
pub struct StationList {
    entries: Vec<Entry>,
    order: Vec<usize>,
    selected: Option<usize>,
    playing: Option<usize>,
    now_playing: Option<String>,
    codec: Option<String>,
    bitrate: Option<String>,
    styles: BTreeMap<String, String>,
    sort: SortBy,
    descending: bool,
}

impl StationList {
    /// A list of these stations, in the file's order, with nothing selected.
    pub fn new(entries: Vec<Entry>) -> Self {
        let order = (0..entries.len()).collect();
        StationList {
            entries,
            order,
            selected: None,
            playing: None,
            now_playing: None,
            codec: None,
            bitrate: None,
            styles: BTreeMap::new(),
            sort: SortBy::Playlist,
            descending: false,
        }
    }

    /// The number of rows shown.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the list is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The station shown at a row.
    pub fn at(&self, row: usize) -> Option<&Entry> {
        self.order
            .get(row)
            .and_then(|index| self.entries.get(*index))
    }

    /// The row the selection sits on.
    pub fn selected_row(&self) -> Option<usize> {
        self.selected
            .and_then(|entry| self.order.iter().position(|index| *index == entry))
    }

    /// The station the selection names.
    pub fn selected(&self) -> Option<&Entry> {
        self.selected.and_then(|index| self.entries.get(index))
    }

    /// Selects a row. Returns the entry index, which the caller plays.
    pub fn select_row(&mut self, row: usize) -> Option<usize> {
        let index = self.entry_at(row)?;
        self.selected = Some(index);
        Some(index)
    }

    /// The entry whose station has this address, if the list holds it.
    pub fn entry_by_address(&self, address: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| entry.address == address)
    }

    /// Selects the station at this address. Rows move when the list is sorted,
    /// so this is what a remembered station is found by.
    pub fn select_address(&mut self, address: &str) -> Option<usize> {
        let index = self.entry_by_address(address)?;
        self.selected = Some(index);
        Some(index)
    }

    /// Selects the entry with this id, as the window reports it.
    pub fn select_id(&mut self, id: &str) -> Option<usize> {
        let index = parse_row_id(id)?;
        if index >= self.entries.len() {
            return None;
        }
        self.selected = Some(index);
        Some(index)
    }

    /// Marks an entry as the one playing and clears what the old one announced.
    pub fn play(&mut self, index: usize, title: Option<String>) {
        self.playing = Some(index);
        self.now_playing = title;
        self.codec = None;
        self.bitrate = None;
        self.selected = Some(index);
    }

    /// Records what the playing station announced about its audio.
    pub fn set_format(&mut self, codec: Option<String>, bitrate: Option<String>) {
        self.codec = codec;
        self.bitrate = bitrate;
    }

    /// The playing station's codec, if it announced one.
    pub fn codec(&self) -> Option<&str> {
        self.codec.as_deref()
    }

    /// The playing station's bitrate, if it announced one.
    pub fn bitrate(&self) -> Option<&str> {
        self.bitrate.as_deref()
    }

    /// The entry index shown at a row.
    pub fn entry_at(&self, row: usize) -> Option<usize> {
        self.order.get(row).copied()
    }

    /// The title shown at a row.
    pub fn title_at(&self, row: usize) -> Option<&str> {
        self.at(row).map(|entry| entry.title.as_str())
    }

    /// The address shown at a row.
    pub fn address_at(&self, row: usize) -> Option<&str> {
        self.at(row).map(|entry| entry.address.as_str())
    }

    /// The address of a station by its entry index.
    pub fn address_at_entry(&self, entry: usize) -> Option<&str> {
        self.entries.get(entry).map(|entry| entry.address.as_str())
    }

    /// Remembers a station's style. An empty style is not a style.
    pub fn set_style(&mut self, address: &str, style: &str) {
        let style = style.trim();
        if style.is_empty() {
            return;
        }
        self.styles.insert(address.to_string(), style.to_string());
    }

    /// The style shown at a row, if the station has one.
    pub fn style_at(&self, row: usize) -> Option<&str> {
        let entry = self.at(row)?;
        self.styles.get(&entry.address).map(String::as_str)
    }

    /// The address of the station that is playing, if any.
    pub fn playing_address(&self) -> Option<&str> {
        self.playing
            .and_then(|index| self.entries.get(index))
            .map(|entry| entry.address.as_str())
    }

    /// The entry that is playing, if any.
    pub fn playing(&self) -> Option<usize> {
        self.playing
    }

    /// Whether a row's station is the playing one.
    pub fn is_playing(&self, row: usize) -> bool {
        self.entry_at(row) == self.playing
    }

    /// The now-playing title, shown only on the playing row.
    pub fn now_playing(&self) -> Option<&str> {
        self.now_playing.as_deref()
    }

    /// Takes a title update from the station.
    pub fn set_title(&mut self, title: &str) -> bool {
        let title = title.trim();
        if title.is_empty() {
            return false;
        }
        self.now_playing = Some(title.to_string());
        true
    }

    /// Stops showing a title and a playing station.
    pub fn stop(&mut self) {
        self.playing = None;
        self.now_playing = None;
        self.codec = None;
        self.bitrate = None;
    }

    /// Sorts the rows, keeping the selection on its station.
    pub fn sort(&mut self, by: SortBy, descending: bool) {
        self.sort = by;
        self.descending = descending;
        match by {
            SortBy::Playlist => self.order = (0..self.entries.len()).collect(),
            SortBy::Title => {
                self.order.sort_by(|a, b| {
                    // Case-insensitive, so "Chillits" sits before "CINEMIX" and
                    // "BAGeL Radio" beside the other B names.
                    let order = self.entries[*a]
                        .title
                        .to_lowercase()
                        .cmp(&self.entries[*b].title.to_lowercase());
                    if descending { order.reverse() } else { order }
                });
            }
            SortBy::Style => {
                let style = |index: usize| {
                    self.styles
                        .get(&self.entries[index].address)
                        .map(String::as_str)
                        .unwrap_or_default()
                };
                self.order.sort_by(|a, b| {
                    let (left, right) = (style(*a), style(*b));
                    // A station whose style nobody knows is not a style; it
                    // sorts after the ones that have one, either way.
                    left.is_empty().cmp(&right.is_empty()).then_with(|| {
                        let order = left.to_lowercase().cmp(&right.to_lowercase());
                        if descending { order.reverse() } else { order }
                    })
                });
            }
        }
    }

    /// The sort in use.
    pub fn sort_key(&self) -> (SortBy, bool) {
        (self.sort, self.descending)
    }

    /// Moves the selection and returns the entry to play.
    ///
    /// With nothing selected, next starts at the top and previous at the bottom.
    /// The ends wrap.
    pub fn step(&mut self, forward: bool) -> Option<usize> {
        if self.entries.is_empty() {
            return None;
        }
        let row = match self.selected_row() {
            Some(row) if forward => (row + 1) % self.order.len(),
            Some(row) => (row + self.order.len() - 1) % self.order.len(),
            None if forward => 0,
            None => self.order.len() - 1,
        };
        self.select_row(row)
    }
}

/// Row ids the window hands back, `row-<entry>`.
pub fn row_id(entry: usize) -> String {
    format!("row-{entry}")
}

fn parse_row_id(id: &str) -> Option<usize> {
    id.strip_prefix("row-")?.parse().ok()
}
