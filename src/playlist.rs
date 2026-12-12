//! The stations the window lists: their titles and the addresses to open.

/// One station: the title it is shown under and the address to open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The title the app carries, or the playlist's when it is not the station's.
    pub title: String,
    /// The stream address.
    pub address: String,
}

impl Entry {
    /// The name the app calls this station.
    ///
    /// A playlist often carries a directory's identifier or another station's
    /// name instead of the station's own; the ones the app knows better are in
    /// `RENAMED`, keyed by a fragment of the address. The carried list already
    /// uses the station's own names, so this mostly guards an outside list.
    pub fn name(&self) -> &str {
        renamed(&self.address).unwrap_or(&self.title)
    }
}

/// Stations whose title is not their name, by a fragment of the address.
/// Everything here was checked against the stream and its directory on
/// 2026-12-12; nothing is inferred from the title.
const RENAMED: &[(&str, &str)] = &[
    // The title is radiojar's mount id, and `icy-name` repeats it.
    ("atr1e8aswa5tv", "Size Radio"),
    // SomaFM's `brfm`: a playlist naming another station entirely.
    ("brfm", "Black Rock FM"),
    // 101.ru's page for channel 261635 titles this listener-made channel.
    ("261635", "Free Rock"),
];

/// The name the app knows this address by, if the title is not it.
fn renamed(address: &str) -> Option<&'static str> {
    let address = address.to_ascii_lowercase();
    RENAMED
        .iter()
        .find(|(fragment, _)| address.contains(fragment))
        .map(|(_, name)| *name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(title: &str, address: &str) -> Entry {
        Entry {
            title: title.to_string(),
            address: address.to_string(),
        }
    }

    /// Scenario: a station the playlist misnames shows its real name.
    #[test]
    fn a_station_the_playlist_misnames_shows_its_real_name() {
        assert_eq!(
            entry(
                "atr1e8aswa5tv (radiojar)",
                "http://n0d.radiojar.com/atr1e8aswa5tv"
            )
            .name(),
            "Size Radio"
        );
        assert_eq!(
            entry("BAGeL Radio", "https://ice6.somafm.com/brfm-128-mp3").name(),
            "Black Rock FM"
        );
        assert_eq!(
            entry(
                "101.ru personal station",
                "https://pub0102.101.ru:8443/stream/personal/aacp/64/261635"
            )
            .name(),
            "Free Rock"
        );
    }

    /// Scenario: a station the app does not know keeps the playlist's title.
    #[test]
    fn a_station_the_app_does_not_know_keeps_the_playlists_title() {
        let unknown = entry("My Own Station", "https://example.test/live");
        assert_eq!(unknown.name(), "My Own Station");
    }
}
