//! The stations the app carries, so it opens on a board without a playlist.
//!
//! These are the stations this build was made for, with the names they use
//! themselves. Their covers are in `scene`, keyed by the same addresses, so the
//! list and the art cannot drift apart without a test noticing.

use crate::playlist::Entry;

/// The station list the window opens on when no playlist is given, in the order
/// it is shown.
///
/// A name here is the station's own, not a directory's id: `Size Radio` is the
/// channel behind the radiojar mount, and `Black Rock FM` is what SomaFM's `brfm`
/// stream really is.
pub const KNOWN: &[(&str, &str)] = &[
    ("Size Radio", "http://n0d.radiojar.com/atr1e8aswa5tv"),
    ("CINEMIX Radio", "https://kathy.torontocast.com:1190/stream"),
    ("Dance FM", "http://stream.zeno.fm/cygwwun7a5zuv"),
    (
        "freeCodeCamp.org Code Radio",
        "https://coderadio-admin-v2.freecodecamp.org/listen/coderadio/radio.mp3",
    ),
    (
        "Generation Dance Radio",
        "https://generationdance.lu/radio/8030/hd",
    ),
    ("Groove Salad", "http://ice6.somafm.com/groovesalad-128-mp3"),
    ("Dance Wave!", "http://dancewave.online/dance.mp3"),
    (
        "Free Rock",
        "https://pub0102.101.ru:8443/stream/personal/aacp/64/261635",
    ),
    ("RadioBOSS Stream", "http://185.64.76.49:8000/128"),
    (
        "Left Coast 70s",
        "https://ice4.somafm.com/seventies-128-mp3",
    ),
    (
        "Deep Space One",
        "https://ice2.somafm.com/deepspaceone-128-mp3",
    ),
    ("Drone Zone", "https://ice6.somafm.com/dronezone-256-mp3"),
    (
        "Space Station Soma",
        "https://ice6.somafm.com/spacestation-128-mp3",
    ),
    ("DEF CON Radio", "https://ice6.somafm.com/defcon-256-mp3"),
    ("ThistleRadio", "https://ice2.somafm.com/thistle-128-mp3"),
    ("Folk Forward", "https://ice2.somafm.com/folkfwd-128-mp3"),
    ("The Trip", "https://ice6.somafm.com/thetrip-128-mp3"),
    ("Fluid", "https://ice6.somafm.com/fluid-128-mp3"),
    (
        "Suburbs of Goa",
        "https://ice6.somafm.com/suburbsofgoa-128-mp3",
    ),
    (
        "Heavyweight Reggae",
        "https://ice6.somafm.com/reggae-128-mp3",
    ),
    (
        "Illinois Street Lounge",
        "https://ice2.somafm.com/illstreet-128-mp3",
    ),
    (
        "Mission Control",
        "https://ice2.somafm.com/missioncontrol-128-mp3",
    ),
    ("Chillits Radio", "https://ice2.somafm.com/chillits-128-mp3"),
    ("Metal Detector", "https://ice2.somafm.com/metal-128-mp3"),
    ("Black Rock FM", "https://ice6.somafm.com/brfm-128-mp3"),
    ("Boot Liquor", "https://ice6.somafm.com/bootliquor-128-mp3"),
    (
        "Xmas in Frisko",
        "https://ice4.somafm.com/xmasinfrisko-128-mp3",
    ),
];

/// The app's own stations, ready for the window.
pub fn entries() -> Vec<Entry> {
    KNOWN
        .iter()
        .map(|(title, address)| Entry {
            title: (*title).to_string(),
            address: (*address).to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene;

    /// Scenario: the window opens on the app's own stations
    #[test]
    fn the_window_opens_on_the_apps_own_stations() {
        let entries = entries();

        assert_eq!(entries.len(), 27, "the app lost a station");
        for entry in &entries {
            assert!(!entry.title.is_empty());
            assert!(
                entry.address.starts_with("http"),
                "{} has no stream address",
                entry.title
            );
        }

        let mut addresses: Vec<&str> = entries.iter().map(|e| e.address.as_str()).collect();
        addresses.sort_unstable();
        addresses.dedup();
        assert_eq!(addresses.len(), entries.len(), "a station appears twice");
    }

    /// Every carried station has a cover of its own, not one derived from its
    /// address: the list and the cover table are keyed by the same streams.
    #[test]
    fn every_carried_station_has_a_cover_of_its_own() {
        for entry in entries() {
            let haystack = format!("{} {}", entry.title, entry.address).to_lowercase();
            assert!(
                scene::known()
                    .iter()
                    .any(|known| known.keys.iter().any(|key| haystack.contains(key))),
                "{} would get a derived cover",
                entry.title
            );
        }
    }
}
