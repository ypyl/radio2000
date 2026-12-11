//! The window: a board of station cards, with the volume rail beside it.

use rune::tok::{self, type_};
use rune::{App, AppHandle, AppSpec, Color, Cx, El, GridTrack, Tx, col, el, row, text};

use crate::engine::StreamFormat;
use crate::list::{StationList, row_id};
use crate::player::{Event, Player};
use crate::playlist::Entry;
use crate::sink;
use crate::status;
use crate::store::Store;

/// How many cards fit on one line of the board.
const COLUMNS: usize = 5;
/// The height of one card, in points.
const CARD: f32 = 92.0;

/// Everything the window reads and changes.
pub struct AppState {
    list: StationList,
    player: Player,
    handle: Option<AppHandle<AppState>>,
    play_id: u64,
    /// The sentence to show on a card whose station failed, by entry.
    failure: Option<(usize, String)>,
    /// The reconnect message, shown on the playing card.
    reconnecting: Option<String>,
    format: Option<StreamFormat>,
    /// Seconds played before the current connection started.
    base: u64,
    elapsed: u64,
    /// Where the last session is kept, when the app has a profile.
    store: Option<Store>,
    /// Whether the playing station's sound is stopped.
    paused: bool,
    /// The output volume, as a percentage.
    volume: u32,
}

impl AppState {
    /// Opens a window on these stations.
    pub fn new(entries: Vec<Entry>, handle: Option<AppHandle<AppState>>) -> Self {
        AppState {
            list: StationList::new(entries),
            player: Player::new(),
            handle,
            play_id: 0,
            failure: None,
            reconnecting: None,
            format: None,
            base: 0,
            elapsed: 0,
            store: None,
            paused: false,
            volume: sink::FULL,
        }
    }

    /// A window that opens on what the last session left behind: the station
    /// it was on, the volume, and every style it had learned.
    pub fn restored(
        entries: Vec<Entry>,
        handle: Option<AppHandle<AppState>>,
        mut store: Store,
    ) -> Self {
        let state = store.load();
        let mut app = AppState::new(entries, handle);
        app.store = Some(store);
        // Set directly, so opening the window does not write the file back.
        app.volume = state.volume.min(sink::FULL);
        app.player.set_volume(app.volume);
        for (address, style) in &state.styles {
            app.list.set_style(address, style);
        }
        if let Some(address) = &state.station {
            app.list.select_address(address);
        }
        app
    }

    /// A window state that starts nothing, for tests.
    pub fn for_test(entries: Vec<Entry>) -> Self {
        Self::new(entries, None)
    }

    /// Starts a station.
    pub fn play(&mut self, entry: usize) {
        let Some(address) = self.list.address_at_entry(entry).map(str::to_string) else {
            return;
        };
        if let Some(store) = &mut self.store {
            store.remember_station(&address);
        }
        self.list.play(entry, None);
        // A station starts playing, even when the one before it was paused.
        self.paused = false;
        self.failure = None;
        self.reconnecting = None;
        self.format = None;
        self.base = 0;
        self.elapsed = 0;

        let Some(handle) = self.handle.clone() else {
            // No window attached (a test): the list state is all there is to set.
            return;
        };
        self.play_id = self.player.play(address, move |event| {
            let handle = handle.clone();
            handle.update_if(move |s: &mut AppState, _tx| s.apply(event));
        });
    }

    /// What a click on a card does: play that station, or stop and resume it
    /// when it is the one already playing.
    pub fn press_row(&mut self, row: usize) {
        let Some(entry) = self.list.entry_at(row) else {
            return;
        };
        if self.list.playing() == Some(entry) {
            self.toggle_pause();
        } else {
            self.play(entry);
        }
    }

    /// Applies one worker event, ignoring a listen that was already replaced.
    fn apply(&mut self, event: Event) -> bool {
        let id = match &event {
            Event::Started { id, .. }
            | Event::Tick { id, .. }
            | Event::Title { id, .. }
            | Event::Reconnecting { id, .. }
            | Event::Failed { id, .. } => *id,
        };
        if id != self.play_id {
            return false;
        }
        match event {
            Event::Started {
                codec,
                bitrate,
                genre,
                sample_rate,
                channels,
                ..
            } => {
                if let Some(genre) = genre {
                    self.learn_style(&genre);
                }
                self.list.set_format(codec, bitrate);
                self.format = Some(StreamFormat {
                    sample_rate,
                    channels,
                });
                // A reconnect starts the play loop's count again at one, so the
                // time already listened is carried into the new count.
                self.base = self.elapsed;
                self.reconnecting = None;
                self.failure = None;
                true
            }
            Event::Tick { seconds, .. } => {
                if self.format.is_none() {
                    return false;
                }
                self.elapsed = self.base + seconds;
                true
            }
            Event::Title { title, .. } => self.list.set_title(&title),
            Event::Reconnecting {
                attempt, seconds, ..
            } => {
                self.reconnecting = Some(status::reconnecting(attempt, seconds));
                true
            }
            Event::Failed { message, .. } => {
                let entry = self.list.playing();
                self.list.stop();
                self.format = None;
                self.base = 0;
                self.elapsed = 0;
                self.reconnecting = None;
                self.failure = entry.map(|entry| (entry, message));
                true
            }
        }
    }

    /// Keeps the style a station announced, on its card and for the next session.
    fn learn_style(&mut self, style: &str) {
        let Some(address) = self.list.playing_address().map(str::to_string) else {
            return;
        };
        self.list.set_style(&address, style);
        if let Some(store) = &mut self.store {
            store.remember_style(&address, style);
        }
    }

    /// Stops or resumes the sound.
    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        self.player.set_paused(self.paused);
    }

    /// Whether the sound is stopped.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Sets the output volume, as a percentage.
    pub fn set_volume(&mut self, percent: u32) {
        self.volume = percent.min(sink::FULL);
        self.player.set_volume(self.volume);
        if let Some(store) = &mut self.store {
            store.remember_volume(self.volume);
        }
    }

    /// The output volume, as a percentage.
    pub fn volume(&self) -> u32 {
        self.volume
    }

    /// The volume the audio worker holds, for tests.
    pub fn player_volume(&self) -> u32 {
        self.player.volume()
    }

    /// The third line of a card: what is happening to its station, if anything.
    pub fn card_note(&self, row: usize) -> String {
        let Some(entry) = self.list.entry_at(row) else {
            return String::new();
        };
        if let Some((failed, message)) = &self.failure
            && *failed == entry
        {
            return message.clone();
        }
        if !self.list.is_playing(row) {
            return String::new();
        }
        if let Some(message) = &self.reconnecting {
            return message.clone();
        }
        if self.paused {
            return "paused".to_string();
        }
        self.list.now_playing().unwrap_or_default().to_string()
    }

    /// The fourth line of a playing card: its format and the listening time.
    pub fn card_facts(&self, row: usize) -> String {
        if !self.list.is_playing(row) {
            return String::new();
        }
        let Some(format) = self.format else {
            return String::new();
        };
        status::playing(
            self.list.codec(),
            self.list.bitrate(),
            format.sample_rate,
            format.channels,
            self.elapsed,
        )
    }

    /// Moves the selection without starting anything, for the headless test.
    pub fn select_for_test(&mut self, row: usize) -> Option<usize> {
        self.list.select_row(row)
    }

    /// The list, read-only.
    pub fn list(&self) -> &StationList {
        &self.list
    }
}

/// The window's colours and the kit its controls are built from.
///
/// Every surface, ink and state colour the window uses comes from here, so two
/// controls cannot disagree. The rules live in `DESIGN.md`.
struct Chrome {
    t: tok::Theme,
    /// The one colour that means "interactive": the playing mark and the volume
    /// level.
    accent: Color,
}

fn chrome(dark: bool) -> Chrome {
    Chrome {
        t: tok::theme(dark),
        accent: tok::accent(0, dark),
    }
}

/// One station's card.
///
/// A card is a button in everything but name: it plays its station, and pressing
/// it again pauses or resumes it. It carries that station's own facts, because
/// this window has no other place to put them.
fn card(s: &AppState, at: usize, c: &Chrome) -> El {
    let Some(entry) = s.list.entry_at(at) else {
        return el();
    };
    let playing = s.list.is_playing(at);
    let fill = if playing { c.t.press } else { c.t.card };
    let border = if playing { c.accent } else { c.t.card_border };
    let mark = if playing {
        if s.is_paused() { "❚❚" } else { "▶" }
    } else {
        ""
    };
    let note = s.card_note(at);
    let facts = s.card_facts(at);

    let mut body = col()
        .w_full()
        .min_w(0.0)
        .gap(1.0)
        .child(
            row()
                .w_full()
                .gap(6.0)
                .center_y()
                .child(
                    text(s.list.title_at(at).unwrap_or_default())
                        .font(type_::LABEL)
                        .color(c.t.text)
                        .truncate()
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(text(mark).font(type_::LABEL).color(c.accent)),
        )
        .child(
            text(s.list.style_at(at).unwrap_or_default())
                .font(type_::LABEL)
                .color(c.t.text_secondary)
                .truncate(),
        );
    if !note.is_empty() {
        body = body.child(text(note).font(type_::LABEL).color(c.t.text).truncate());
    }
    if !facts.is_empty() {
        body = body.child(
            text(facts)
                .font(type_::LABEL)
                .color(c.t.text_secondary)
                .truncate(),
        );
    }

    el().key(row_id(entry))
        .w_full()
        .min_w(0.0)
        .h(CARD)
        .padding(10.0)
        .radius(8.0)
        .fill(fill)
        .border(if playing { 1.5 } else { 1.0 }, border)
        .hover(c.t.hover)
        .press(c.t.press)
        .on_press(move |s: &mut AppState, _tx: &mut Tx| s.press_row(at))
        .child(body)
}

/// The stations, as cards, in the playlist's order, five to a line.
///
/// A grid, not five grown rows: a cell is a fifth of the line whatever fills it,
/// so the last line's cards are the width of every other line's.
fn board(s: &AppState, c: &Chrome) -> El {
    let mut board = col()
        .w_full()
        .min_h(0.0)
        .gap(8.0)
        .grid_columns(&[GridTrack::new(0.0, 1.0); COLUMNS]);
    for row in 0..s.list.len() {
        board = board.child(card(s, row, c));
    }
    board
}

/// The volume, as a vertical rail down the right edge of the window.
fn volume_rail(volume: u32, c: &Chrome) -> El {
    const WIDTH: f32 = 10.0;
    const COLUMN: f32 = 34.0;
    let level = volume as f32 / 100.0;
    el().w(COLUMN).h_full().min_h(0.0).center().child(
        col()
            .h_full()
            .min_h(0.0)
            .gap(8.0)
            .center()
            .child(
                col()
                    .key("volume")
                    .w(WIDTH)
                    .grow(1.0)
                    .min_h(0.0)
                    .radius(WIDTH / 2.0)
                    .fill(c.t.control_track)
                    .role("slider")
                    .label("Volume")
                    .range_value(f64::from(volume), 0.0, 100.0)
                    .on_drag(move |s: &mut AppState, drag, _tx| {
                        if drag.h <= 0.0 {
                            return;
                        }
                        // The top of the rail is full volume.
                        let level = (1.0 - drag.y / drag.h).clamp(0.0, 1.0);
                        s.set_volume((level * 100.0).round() as u32);
                    })
                    .justify_end()
                    .child(
                        el().w(WIDTH)
                            .h_frac(level)
                            .radius(WIDTH / 2.0)
                            .fill(c.accent),
                    ),
            )
            .child(
                text(format!("{volume}%"))
                    .font(type_::LABEL)
                    .color(c.t.text_secondary),
            ),
    )
}

/// Builds the window.
pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let c = chrome(cx.system_dark());
    row()
        .w_full()
        .h_full()
        .min_h(0.0)
        .gap(14.0)
        .padding(14.0)
        .fill(c.t.bg)
        .child(board(s, &c).grow(1.0).min_h(0.0))
        .child(volume_rail(s.volume, &c))
}

/// The window icon: a broadcast dot and two arcs, drawn by `assets/icon/make_icon.py`.
pub const ICON: &[u8] = include_bytes!("../assets/icon/radio2000-256.png");

/// Opens the window and runs it until it is closed.
pub fn open(entries: Vec<Entry>) {
    // Before the window exists: each window takes the icon that is current when
    // it is created.
    if let Err(err) = rune::set_app_icon(ICON.to_vec()) {
        eprintln!("radio2000: {err}");
    }
    let spec = AppSpec::new("radio2000", (1000.0, 620.0), || unreachable!(), view);
    // Painted on the CPU, never on the GPU: ADR 0006. The device alone costs
    // about 50 MB of private bytes for a window that uses no GPU feature.
    let app = App::new(spec).cpu_first(rune::CpuFirst::Only);
    let handle = app.handle();
    app.init(move || match Store::in_profile() {
        Some(store) => AppState::restored(entries, Some(handle.clone()), store),
        None => AppState::new(entries, Some(handle.clone())),
    })
    .run();
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn entries(count: usize) -> Vec<Entry> {
        (0..count)
            .map(|i| Entry {
                title: format!("Station {i}"),
                address: format!("https://example.test/{i}"),
            })
            .collect()
    }

    fn window() -> AppState {
        let mut state = AppState::for_test(entries(3));
        state.play(0);
        state
    }

    fn store(name: &str) -> Store {
        std::fs::create_dir_all(".tmp").expect("cannot make .tmp");
        let path = PathBuf::from(".tmp").join(name);
        let _ = std::fs::remove_file(&path);
        Store::at(path)
    }

    /// The window has no handle here, so a listen keeps the request id it
    /// starts with: zero, which is what these events carry.
    fn started(state: &mut AppState) {
        state.apply(Event::Started {
            id: 0,
            name: Some("Station 0".into()),
            codec: Some("MP3".into()),
            bitrate: Some("128".into()),
            genre: Some("Ambient".into()),
            sample_rate: 44_100,
            channels: 2,
        });
    }

    /// Scenario: the window opens on the last station.
    #[test]
    fn the_window_opens_on_the_last_station() {
        let mut store = store("app-restore-station.conf");
        store.remember_station("https://example.test/1");

        let state = AppState::restored(entries(3), None, store);

        assert_eq!(
            state.list().selected().map(|entry| entry.address.as_str()),
            Some("https://example.test/1")
        );
        assert_eq!(state.list().playing(), None, "the station started itself");
    }

    /// Scenario: a station that left the playlist leaves nothing selected.
    #[test]
    fn a_station_that_left_the_playlist_leaves_nothing_selected() {
        let mut store = store("app-restore-missing.conf");
        store.remember_station("https://example.test/gone");

        let state = AppState::restored(entries(3), None, store);

        assert!(state.list().selected().is_none());
    }

    /// Scenario: an unreadable state file opens the window at its defaults.
    #[test]
    fn an_unreadable_state_file_opens_the_window_at_its_defaults() {
        std::fs::create_dir_all(".tmp").expect("cannot make .tmp");
        let path = PathBuf::from(".tmp").join("app-restore-junk.conf");
        std::fs::write(&path, [0xff, 0xfe, 0x00, 0x01]).expect("cannot write");

        let state = AppState::restored(entries(3), None, Store::at(&path));

        assert!(state.list().selected().is_none());
        assert_eq!(state.volume(), 100);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_chosen_station_is_written_where_the_next_session_reads_it() {
        let store = store("app-remember-station.conf");
        let mut state = AppState::restored(entries(3), None, store);
        state.play(2);

        let mut read_back = Store::at(".tmp/app-remember-station.conf");
        assert_eq!(
            read_back.load().station.as_deref(),
            Some("https://example.test/2")
        );
    }

    /// Scenario: pressing a card plays that station.
    #[test]
    fn clicking_a_card_plays_it() {
        let mut state = window();
        assert_eq!(state.list().playing(), Some(0));

        state.press_row(2);

        assert_eq!(state.list().playing(), Some(2));
        assert_eq!(state.list().selected_row(), Some(2));
    }

    /// Scenario: pressing the playing card pauses and plays it again.
    #[test]
    fn clicking_the_playing_card_pauses_and_resumes_it() {
        let mut state = window();
        assert!(!state.is_paused());

        state.press_row(0);
        assert!(state.is_paused(), "the second press did not pause");
        assert_eq!(state.card_note(0), "paused");

        state.press_row(0);
        assert!(!state.is_paused(), "the third press did not resume");
    }

    #[test]
    fn a_new_station_plays_even_when_the_last_one_was_paused() {
        let mut state = window();
        state.press_row(0);
        assert!(state.is_paused());

        state.press_row(1);

        assert!(!state.is_paused(), "the new station started paused");
        assert_eq!(state.list().playing(), Some(1));
    }

    /// Scenario: the playing card says what is playing.
    #[test]
    fn the_playing_card_shows_the_format_and_the_time() {
        let mut state = window();
        started(&mut state);

        assert_eq!(
            state.card_facts(0),
            "MP3 | 128 kbps | 44100 Hz | stereo | 00:00:00"
        );
        assert_eq!(state.card_facts(1), "");
    }

    /// Scenario: the listening time starts again with a new station.
    #[test]
    fn the_listening_time_starts_again_with_a_new_station() {
        let mut state = window();
        started(&mut state);
        assert!(state.apply(Event::Tick { id: 0, seconds: 65 }));
        assert!(state.card_facts(0).ends_with("00:01:05"));

        state.play(1);
        started(&mut state);
        assert!(state.card_facts(1).ends_with("00:00:00"));
        assert_eq!(state.card_facts(0), "");
    }

    #[test]
    fn the_listening_time_survives_a_reconnect() {
        let mut state = window();
        started(&mut state);
        assert!(state.apply(Event::Tick { id: 0, seconds: 65 }));

        assert!(state.apply(Event::Reconnecting {
            id: 0,
            attempt: 1,
            seconds: 1
        }));
        started(&mut state);
        assert!(state.apply(Event::Tick { id: 0, seconds: 1 }));
        assert!(
            state.card_facts(0).ends_with("00:01:06"),
            "the time fell back: {}",
            state.card_facts(0)
        );
    }

    #[test]
    fn the_card_says_when_the_station_is_reconnecting() {
        let mut state = window();
        started(&mut state);
        assert!(state.apply(Event::Reconnecting {
            id: 0,
            attempt: 3,
            seconds: 4
        }));
        assert_eq!(state.card_note(0), "reconnecting in 4s (attempt 3)");
    }

    /// Scenario: playing again clears the message.
    #[test]
    fn playing_again_clears_the_reconnect_message() {
        let mut state = window();
        started(&mut state);
        state.apply(Event::Reconnecting {
            id: 0,
            attempt: 1,
            seconds: 1,
        });
        started(&mut state);
        assert_eq!(state.card_note(0), "", "the message is still there");
    }

    #[test]
    fn a_failure_is_reported_on_the_stations_card() {
        let mut state = window();
        assert!(state.apply(Event::Failed {
            id: 0,
            message: "the station answered 403".into(),
        }));
        assert_eq!(state.card_note(0), "the station answered 403");
        assert_eq!(state.list().playing(), None);
        assert!(!state.apply(Event::Tick { id: 0, seconds: 3 }));
    }

    #[test]
    fn nothing_is_said_on_a_card_that_is_not_playing() {
        let state = AppState::for_test(entries(3));
        assert_eq!(state.card_note(0), "");
        assert_eq!(state.card_facts(0), "");
    }

    #[test]
    fn a_tick_from_a_replaced_listen_is_ignored() {
        let mut state = window();
        started(&mut state);
        assert!(!state.apply(Event::Tick { id: 7, seconds: 3 }));
        assert!(state.card_facts(0).ends_with("00:00:00"));
    }

    /// Scenario: a style a station announces appears on its card.
    #[test]
    fn a_style_a_station_announces_appears_on_its_card() {
        let store = store("app-style.conf");
        let mut state = AppState::restored(entries(3), None, store);
        state.play(1);
        started(&mut state);

        assert_eq!(state.list().style_at(1), Some("Ambient"));

        let restored = AppState::restored(entries(3), None, Store::at(".tmp/app-style.conf"));
        assert_eq!(restored.list().style_at(1), Some("Ambient"));
    }

    /// Scenario: a station with no known style shows nothing.
    #[test]
    fn a_station_with_no_known_style_shows_nothing() {
        let mut state = window();
        state.apply(Event::Started {
            id: 0,
            name: None,
            codec: Some("MP3".into()),
            bitrate: Some("128".into()),
            genre: None,
            sample_rate: 44_100,
            channels: 2,
        });
        assert_eq!(state.list().style_at(0), None);
        assert_eq!(state.list().playing(), Some(0));
    }

    /// Scenario: the window opens at the volume you left it.
    #[test]
    fn the_window_opens_at_the_volume_you_left_it() {
        let mut store = store("app-restore-volume.conf");
        store.remember_volume(35);

        let state = AppState::restored(entries(3), None, store);

        assert_eq!(state.volume(), 35);
        assert_eq!(state.player_volume(), 35, "the worker was left at full");
    }

    /// Scenario: the volume is kept for the next station.
    #[test]
    fn the_volume_is_kept_for_the_next_station() {
        let mut state = window();
        state.set_volume(40);
        state.play(1);
        assert_eq!(state.volume(), 40);
        assert_eq!(state.player_volume(), 40);
    }

    #[test]
    fn the_volume_stops_at_full_and_at_silent() {
        let mut state = window();
        state.set_volume(500);
        assert_eq!(state.volume(), 100);
        state.set_volume(0);
        assert_eq!(state.volume(), 0);
    }

    #[test]
    fn moving_the_volume_writes_it() {
        let store = store("app-remember-volume.conf");
        let mut state = AppState::restored(entries(3), None, store);
        state.set_volume(30);

        let mut read_back = Store::at(".tmp/app-remember-volume.conf");
        assert_eq!(read_back.load().volume, 30);
    }

    #[test]
    fn the_board_and_the_volume_rail_reach_the_frame() {
        let state = window();
        let mut rt = rune::Runtime::new(
            state,
            view,
            (1000.0, 620.0),
            rune::Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        rt.frame(0.0);

        for row in 0..3 {
            let key = row_id(row);
            assert!(
                rt.presented(&key).is_some(),
                "card {key} is not in the frame"
            );
        }
        let tree = rt.accessibility_tree();
        assert!(
            tree.nodes
                .iter()
                .any(|(_, node)| node.label() == Some("Volume")),
            "the volume rail is not in the frame"
        );
    }

    /// The window the frame tests lay out: the app's own opening size.
    const WINDOW: (f32, f32) = (1000.0, 620.0);

    fn framed(count: usize) -> rune::Runtime<AppState> {
        let mut rt = rune::Runtime::new(
            AppState::for_test(entries(count)),
            view,
            WINDOW,
            rune::Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        rt.frame(0.0);
        rt
    }

    /// The board is a grid, so a cell is a fifth of the line whatever fills it and
    /// the last line's two cards are the width of the first line's five.
    #[test]
    fn every_card_on_the_board_is_the_same_width() {
        // Seven stations: a full line, a full line, and two cards on the last.
        let rt = framed(7);
        let widths: Vec<(usize, f32)> = (0..7)
            .map(|row| {
                let (rect, _) = rt
                    .presented(&row_id(row))
                    .unwrap_or_else(|| panic!("card {row} is not in the frame"));
                (row, rect[2])
            })
            .collect();
        let first = widths[0].1;
        for (row, width) in &widths {
            assert!(
                (width - first).abs() <= 1.0,
                "card {row} is {width} points wide, card 0 is {first}"
            );
        }
    }

    /// The rail is the last thing in the window's row and as tall as the window's
    /// inner height, less the level under it.
    #[test]
    fn the_volume_rail_is_the_right_edge_of_the_window() {
        let rt = framed(7);
        let (rect, _) = rt
            .presented("volume")
            .expect("the rail is not in the frame");
        let [x, y, w, h] = rect;
        let (window_w, window_h) = WINDOW;
        assert!(
            x > window_w - 60.0,
            "the rail is not on the right edge: x = {x}, the window is {window_w} wide"
        );
        assert!(
            (y - 14.0).abs() <= 1.0,
            "the rail does not start at the top of the window: y = {y}"
        );
        assert!(
            h > 0.9 * (window_h - 28.0) - 20.0,
            "the rail is {} points tall, not the height of the window ({window_h})",
            h
        );
        assert!(w > 0.0, "the rail has no width");
    }
}
