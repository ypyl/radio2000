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
