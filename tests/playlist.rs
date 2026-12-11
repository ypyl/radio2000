//! Scenario tests for reading a playlist file.

use std::path::PathBuf;

use radio2000::playlist;

fn corpus() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("radio-playlist.m3u8")
}

/// Scenario: a playlist's stations are listed in its order.
#[test]
fn a_playlists_stations_are_listed_in_its_order() {
    let entries = playlist::load(corpus()).expect("the corpus is missing");
    assert_eq!(entries.len(), 26);
    assert_eq!(entries[0].title, "atr1e8aswa5tv (radiojar)");
    assert_eq!(entries[1].title, "CINEMIX Radio");
    assert!(
        entries[1]
            .address
            .starts_with("https://kathy.torontocast.com")
    );
    assert_eq!(entries[25].title, "Boot Liquor");

    let three = playlist::parse(
        "#EXTM3U\n#EXTINF:-1,One\nhttps://example.test/one\n#EXTINF:-1,Two\nhttp://example.test/two\nhttps://example.test/three\n",
    );
    assert_eq!(
        three
            .iter()
            .map(|entry| entry.title.as_str())
            .collect::<Vec<_>>(),
        vec!["One", "Two", "https://example.test/three"]
    );
}

/// Scenario: a station the playlist misnames shows its real name.
#[test]
fn a_station_the_playlist_misnames_shows_its_real_name() {
    let entries = playlist::parse(
        "#EXTM3U\n#EXTINF:-1,atr1e8aswa5tv (radiojar)\nhttp://n0d.radiojar.com/atr1e8aswa5tv\n#EXTINF:-1,BAGeL Radio\nhttps://ice6.somafm.com/brfm-128-mp3\n#EXTINF:-1,101.ru personal station\nhttps://pub0102.101.ru:8443/stream/personal/aacp/64/261635\n",
    );
    assert_eq!(
        entries.iter().map(|entry| entry.name()).collect::<Vec<_>>(),
        vec!["Size Radio", "Black Rock FM", "Free Rock"]
    );
}

/// Scenario: a station the app does not know keeps the playlist's title.
#[test]
fn a_station_the_app_does_not_know_keeps_the_playlists_title() {
    let entries =
        playlist::parse("#EXTM3U\n#EXTINF:-1,My Own Station\nhttps://example.test/live\n");
    assert_eq!(entries[0].name(), "My Own Station");
    assert_eq!(entries[0].title, "My Own Station");
}

/// Scenario: a broken line is skipped, not fatal.
#[test]
fn a_broken_line_is_skipped_not_fatal() {
    let entries = playlist::parse(
        "#EXTM3U\n#EXTINF:-1,Kept\nhttps://example.test/one\nthis line is not a station\nfile:///C:/music/local.mp3\n#EXTINF:-1,Also kept\nhttps://example.test/two\n",
    );
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].title, "Kept");
    assert_eq!(entries[1].title, "Also kept");
}
