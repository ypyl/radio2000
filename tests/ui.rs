//! The window renders the playlist's stations as cards, checked without a screen.

use radio2000::app::{AppState, view};
use radio2000::playlist::Entry;

fn entries(count: usize) -> Vec<Entry> {
    (0..count)
        .map(|i| Entry {
            title: format!("Station {i}"),
            address: format!("https://example.test/{i}"),
        })
        .collect()
}

/// Scenario: a playlist's stations are cards in its order.
#[test]
fn the_window_lists_the_playlists_stations_in_order() {
    let env = rune::Env {
        system_dark: true,
        scale: 1.0,
    };
    let mut rt = rune::Runtime::new(AppState::for_test(entries(7)), view, (900.0, 500.0), env);
    rt.frame(0.0);
    let at = |rt: &rune::Runtime<AppState>, key: &str| {
        rt.presented(key)
            .unwrap_or_else(|| panic!("{key} is not in the tree"))
            .0
    };
    let first = at(&rt, "row-0");
    let second = at(&rt, "row-1");
    let sixth = at(&rt, "row-5");
    // The board runs left to right, then down.
    assert!(first[0] < second[0], "{} {}", first[0], second[0]);
    assert_eq!(first[1], second[1], "the first line is not level");
    assert!(sixth[1] > first[1], "the sixth card is not on a lower line");
    assert!(rt.presented("row-7").is_none(), "an eighth card appeared");
}
