//! The window's highlight follows the station that is playing.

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
fn the_table_highlight_follows_the_playing_station() {
    let mut state = AppState::for_test(entries(3));
    state.play(1);
    assert_eq!(state.table_selection().as_deref(), Some("row-1"));
    state.play(2);
    assert_eq!(state.table_selection().as_deref(), Some("row-2"));
    assert_eq!(state.list().playing(), Some(2));
}
