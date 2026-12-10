//! The card of the playing station carries the accent mark.

use radio2000::app::AppState;
use radio2000::playlist::Entry;

fn entries(count: usize) -> Vec<Entry> {
    (0..count)
        .map(|i| Entry {
            title: format!("Station {i}"),
            address: format!("https://example.test/{i}"),
        })
        .collect()
}

/// Scenario: the playing mark moves.
#[test]
fn the_playing_mark_follows_the_station() {
    let mut state = AppState::for_test(entries(3));
    state.play(1);
    assert_eq!(state.list().playing(), Some(1));
    assert_eq!(state.list().selected_row(), Some(1));

    state.play(2);
    assert_eq!(state.list().playing(), Some(2));
    assert_eq!(state.list().selected_row(), Some(2));
    assert!(!state.list().is_playing(1));
}
