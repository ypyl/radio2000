//! Scenario tests for the list the window shows.

use radio2000::list::{SortBy, StationList};
use radio2000::playlist::Entry;

fn three() -> StationList {
    StationList::new(vec![
        Entry {
            title: "Charlie".into(),
            address: "https://example.test/c".into(),
        },
        Entry {
            title: "Alpha".into(),
            address: "https://example.test/a".into(),
        },
        Entry {
            title: "Bravo".into(),
            address: "https://example.test/b".into(),
        },
    ])
}

fn titles(list: &StationList) -> Vec<String> {
    (0..list.len())
        .map(|row| list.at(row).unwrap().title.clone())
        .collect()
}

/// Scenario: selecting a station starts it.
#[test]
fn selecting_a_station_starts_it() {
    let mut list = three();
    let index = list.select_row(1).expect("row 1 exists");
    list.play(index, None);
    assert_eq!(list.selected().unwrap().title, "Alpha");
    assert!(list.is_playing(1));
    assert!(!list.is_playing(0));
}

/// Scenario: the playing mark moves.
#[test]
fn the_playing_mark_moves() {
    let mut list = three();
    let first = list.select_row(0).unwrap();
    list.play(first, None);
    let second = list.select_row(2).unwrap();
    list.play(second, None);
    assert!(!list.is_playing(0));
    assert!(list.is_playing(2));
}

/// Scenario: the playing row follows the station.
#[test]
fn the_playing_row_follows_the_station() {
    let mut list = three();
    let index = list.select_row(1).unwrap();
    list.play(index, None);
    assert!(list.set_title("Artist - Track"));
    assert_eq!(list.now_playing(), Some("Artist - Track"));
    assert!(list.is_playing(1));
    // An empty update keeps the last title.
    assert!(!list.set_title("  "));
    assert_eq!(list.now_playing(), Some("Artist - Track"));
}

/// Scenario: sorting reorders the list.
#[test]
fn sorting_reorders_the_list() {
    let mut list = three();
    let index = list.select_row(0).unwrap();
    list.play(index, None);
    list.sort(SortBy::Title, false);
    assert_eq!(titles(&list), vec!["Alpha", "Bravo", "Charlie"]);
    assert_eq!(list.selected().unwrap().title, "Charlie");
    assert_eq!(list.selected_row(), Some(2));

    list.sort(SortBy::Title, true);
    assert_eq!(titles(&list), vec!["Charlie", "Bravo", "Alpha"]);
    assert_eq!(list.selected_row(), Some(0));
}

/// Scenario: next starts the following station.
#[test]
fn next_starts_the_following_station() {
    let mut list = three();
    let first = list.select_row(0).unwrap();
    list.play(first, None);
    let next = list.step(true).expect("a next station");
    list.play(next, None);
    assert_eq!(list.selected().unwrap().title, "Alpha");
    assert!(list.is_playing(1));
}

#[test]
fn next_wraps_and_previous_wraps_back() {
    let mut list = three();
    let last = list.select_row(2).unwrap();
    list.play(last, None);
    let wrapped = list.step(true).unwrap();
    list.play(wrapped, None);
    assert_eq!(list.selected().unwrap().title, "Charlie");
    assert_eq!(list.selected_row(), Some(0));

    let back = list.step(false).unwrap();
    list.play(back, None);
    assert_eq!(list.selected().unwrap().title, "Bravo");
    assert_eq!(list.selected_row(), Some(2));
}

#[test]
fn names_sort_without_regard_to_case() {
    let mut list = StationList::new(vec![
        Entry {
            title: "CINEMIX Radio".into(),
            address: "https://example.test/a".into(),
        },
        Entry {
            title: "BAGeL Radio".into(),
            address: "https://example.test/b".into(),
        },
        Entry {
            title: "Chillits".into(),
            address: "https://example.test/c".into(),
        },
    ]);
    list.sort(SortBy::Title, false);
    assert_eq!(
        titles(&list),
        vec!["BAGeL Radio", "Chillits", "CINEMIX Radio"]
    );
}

#[test]
fn selecting_by_address_finds_the_station() {
    let mut list = three();
    assert_eq!(list.select_address("https://example.test/b"), Some(2));
    assert_eq!(list.selected().unwrap().title, "Bravo");

    // An address the list does not hold leaves the selection alone.
    assert_eq!(list.select_address("https://example.test/gone"), None);
    assert_eq!(list.selected().unwrap().title, "Bravo");
}

/// Scenario: sorting by style reorders the list.
#[test]
fn sorting_by_style_reorders_the_list() {
    let mut list = three();
    list.set_style("https://example.test/a", "Soundtracks");
    list.set_style("https://example.test/b", "ambient");
    // Alpha is "Soundtracks", Bravo is "ambient", Charlie has none.
    list.sort(SortBy::Style, false);
    assert_eq!(
        titles(&list),
        vec!["Bravo", "Alpha", "Charlie"],
        "styles sort by their words, and the station with none is last"
    );

    list.sort(SortBy::Style, true);
    assert_eq!(
        titles(&list),
        vec!["Alpha", "Bravo", "Charlie"],
        "backwards still puts the station with no style last"
    );
}

#[test]
fn a_style_is_shown_by_its_stations_address() {
    let mut list = three();
    assert_eq!(list.style_at(1), None);
    // Row 1 is Alpha, at https://example.test/a.
    list.set_style("https://example.test/a", "  Ambient  ");
    assert_eq!(list.style_at(1), Some("Ambient"));
    assert_eq!(list.style_at(0), None);
    // An empty style is not a style.
    list.set_style("https://example.test/a", "   ");
    assert_eq!(list.style_at(1), Some("Ambient"));
}

#[test]
fn a_sort_round_trips_through_its_column_name() {
    for sort in [SortBy::Playlist, SortBy::Title, SortBy::Style] {
        assert_eq!(SortBy::from_column(sort.column()), Some(sort));
    }
    assert_eq!(SortBy::from_column("colour"), None);
    assert_eq!(SortBy::default(), SortBy::Playlist);
}

#[test]
fn selecting_by_row_id_finds_the_station() {
    let mut list = three();
    let index = list.select_id("row-2").expect("row-2 exists");
    assert_eq!(index, 2);
    assert_eq!(list.selected().unwrap().title, "Bravo");
    assert!(list.select_id("nonsense").is_none());
    assert!(list.select_id("row-9").is_none());
}
