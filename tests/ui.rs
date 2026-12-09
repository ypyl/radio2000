//! The window renders the playlist's rows, checked without a screen.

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

/// Scenario: a playlist's stations are listed in its order.
#[test]
fn the_window_lists_the_playlists_stations_in_order() {
    let env = rune::Env {
        system_dark: true,
        scale: 1.0,
    };
    let mut rt = rune::Runtime::new(AppState::for_test(entries(3)), view, (900.0, 500.0), env);
    rt.frame(0.0);
    let y = |rt: &rune::Runtime<AppState>, key: &str| {
        rt.presented(key)
            .unwrap_or_else(|| panic!("{key} is not in the tree"))
            .0[1]
    };
    let first = y(&rt, "row-0");
    let second = y(&rt, "row-1");
    let third = y(&rt, "row-2");
    assert!(first < second && second < third, "{first} {second} {third}");
    assert!(rt.presented("row-3").is_none(), "a fourth row appeared");
}
