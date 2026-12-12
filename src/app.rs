//! The window: a board of station cards, with the volume rail beside it.

use rune::tok::{self, type_};
use rune::{
    Align, App, AppHandle, AppSpec, Color, Cx, El, Phase, ScrollSpec, Tx, col, el, row, text,
};

use crate::list::{StationList, row_id};
use crate::player::{Event, Player};
use crate::playlist::Entry;
use crate::scene;
use crate::sink;
use crate::status;
use crate::store::Store;

/// The width of one card, in points.
const CARD_WIDTH: f32 = 176.0;
/// The height of one card, in points.
const CARD_HEIGHT: f32 = 92.0;
/// The gap between two cards on the board, in points.
const GAP: f32 = 8.0;
/// The margin around the window's content, and between the board and the rail,
/// in points.
const PAD: f32 = 14.0;
/// The width the window opens at, in points.
const WINDOW_WIDTH: f32 = 1000.0;
/// The narrowest the window may be made, in points.
const NARROWEST: f32 = 420.0;
/// The height the window opens at, in points.
const WINDOW_HEIGHT: f32 = 620.0;
/// The shortest the window may be made, in points. The board scrolls below the
/// height its cards need.
const SHORTEST: f32 = 320.0;
/// The board's scroll viewport, named so a test can read its scroll range.
const BOARD: &str = "board";
/// A card's corner radius, and the radius its cover is clipped to.
const RADIUS: f32 = 8.0;
/// How strongly every card that is not the playing one is drawn, so the one
/// that is stands out without the board losing its colours.
const RECEDED: f32 = 0.70;
/// The app's own name, which the window wears while nothing plays.
const APP_NAME: &str = "radio2000";
/// The most of a station's or track's text a window title carries.
const TITLE_LIMIT: usize = 120;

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
        self.list.play(entry);
        // A station starts playing, even when the one before it was paused.
        self.paused = false;
        self.failure = None;
        self.reconnecting = None;

        let Some(handle) = self.handle.clone() else {
            // No window attached (a test): the list state is all there is to set.
            return;
        };
        self.play_id = self.player.play(address, move |event| {
            let handle = handle.clone();
            handle.update_if(move |s: &mut AppState, tx| {
                let changed = s.apply(event);
                if changed {
                    s.sync_title(tx);
                }
                changed
            });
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
            | Event::Title { id, .. }
            | Event::Reconnecting { id, .. }
            | Event::Failed { id, .. } => *id,
        };
        if id != self.play_id {
            return false;
        }
        match event {
            Event::Started { genre, .. } => {
                if let Some(genre) = genre {
                    self.learn_style(&genre);
                }
                self.reconnecting = None;
                self.failure = None;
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
    ///
    /// The value is kept in the window and handed to the audio worker. It is not
    /// written here: a drag calls this on every pointer move, and the file is
    /// written once, by [`AppState::commit_volume`], when the gesture ends.
    pub fn set_volume(&mut self, percent: u32) {
        self.volume = percent.min(sink::FULL);
        self.player.set_volume(self.volume);
    }

    /// Writes the volume the window is at, for the next session.
    pub fn commit_volume(&mut self) {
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

    /// The line under a station's name: what is happening to it, if anything.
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
        String::new()
    }

    /// What the window calls itself: the station that is playing and, when the
    /// stream has announced one, the track it is playing. While nothing plays it
    /// is the app's own name.
    ///
    /// A track title is untrusted text from the network and this lands in an OS
    /// window title, so it is cleaned the way the status line cleans it.
    pub fn window_title(&self) -> String {
        let Some(row) = self.list.playing() else {
            return APP_NAME.to_string();
        };
        let Some(station) = self.list.at(row) else {
            return APP_NAME.to_string();
        };
        let title = match self.list.now_playing() {
            Some(track) if !track.is_empty() => format!("{} · {track}", station.name()),
            _ => station.name().to_string(),
        };
        status::one_line(&title, TITLE_LIMIT)
    }

    /// Hands the title to the window after a change that can move it.
    fn sync_title(&self, tx: &mut Tx) {
        tx.set_title(self.window_title());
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

/// One station's card: its cover, its name, and what is happening to it.
///
/// A card is a button in everything but name: it plays its station, and pressing
/// it again pauses or resumes it. The cover carries the station's character, so
/// the name is the only thing written on it.
fn card(s: &AppState, at: usize, c: &Chrome) -> El {
    let Some(entry) = s.list.entry_at(at) else {
        return el();
    };
    let Some(station) = s.list.at(entry) else {
        return el();
    };
    let cover = scene::for_station(&station.title, &station.address);
    let name = station.name();
    let playing = s.list.is_playing(at);
    let note = s.card_note(at);

    let mut body = col().w_full().min_w(0.0).gap(2.0).center().child(
        text(name)
            .font(type_::TITLE)
            .color(cover.ink)
            .align(Align::Center)
            .w_full()
            .max_lines(2),
    );
    if !note.is_empty() {
        body = body.child(
            text(note)
                .font(type_::LABEL)
                .color(cover.ink.alpha(0.8))
                .align(Align::Center)
                .w_full()
                .max_lines(1),
        );
    }

    el().key(row_id(entry))
        .w(CARD_WIDTH)
        .h(CARD_HEIGHT)
        .padding(10.0)
        .radius(RADIUS)
        .clip_rounded(RADIUS)
        .fill(cover.from)
        .linear_gradient(
            cover.angle.to_radians(),
            [(0.0, cover.from), (1.0, cover.to)],
        )
        .shape_with(move |size, _scale| scene::paint(cover, size))
        .border(
            if playing { 3.0 } else { 1.0 },
            if playing {
                cover.ink
            } else {
                cover.ink.alpha(0.12)
            },
        )
        // The board goes quiet around the one card the listener is on, and stays
        // even while nothing is playing.
        .opacity(if s.list.playing().is_some() && !playing {
            RECEDED
        } else {
            1.0
        })
        .hover(c.t.hover)
        .press(c.t.press)
        .on_press(move |s: &mut AppState, tx: &mut Tx| {
            s.press_row(at);
            s.sync_title(tx);
        })
        .child(body)
}

/// The stations, as cards, in the playlist's order, wrapped to the window's width.
///
/// Every card is the same size. A line holds as many cards as fit across the
/// board, and the next card starts a new line, so the window's width decides how
/// many are on a line rather than how wide they are. The viewport around them
/// scrolls when the cards are taller than the window and draws the window's own
/// scroll bar.
fn board(s: &AppState, c: &Chrome) -> El {
    let mut cards = row().w_full().min_w(0.0).flex_wrap().gap(GAP);
    for row in 0..s.list.len() {
        cards = cards.child(card(s, row, c));
    }
    col()
        .key(BOARD)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(cards)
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
                        // The gesture ends here: keep what the last move set and
                        // write it once. Reading the release point again would
                        // also move the volume when the gesture was cancelled.
                        if drag.phase == Phase::Up {
                            s.commit_volume();
                            return;
                        }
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
        .gap(PAD)
        .padding(PAD)
        .fill(c.t.bg)
        .child(board(s, &c))
        .child(volume_rail(s.volume, &c))
}

/// The window icon: a broadcast dot and two arcs, drawn by `assets/icon/make_icon.py`.
pub const ICON: &[u8] = include_bytes!("../assets/icon/radio2000-256.png");

/// The smallest window the listener can make, in points.
///
/// The board scrolls, so the floor no longer follows the number of stations: it
/// only has to leave a usable piece of the board and the volume rail in view.
fn minimum_size() -> (f32, f32) {
    (NARROWEST, SHORTEST)
}

/// The size the window opens at, in points. The board scrolls rather than the
/// window growing with the playlist.
fn opening_size() -> (f32, f32) {
    (WINDOW_WIDTH, WINDOW_HEIGHT)
}

/// The window the app runs: its opening size and the floor it may not go below.
fn window_spec() -> AppSpec<AppState> {
    AppSpec {
        min_size: Some(minimum_size()),
        ..AppSpec::new("radio2000", opening_size(), || unreachable!(), view)
    }
}

/// Opens the window and runs it until it is closed.
pub fn open(entries: Vec<Entry>) {
    // Before the window exists: each window takes the icon that is current when
    // it is created.
    if let Err(err) = rune::set_app_icon(ICON.to_vec()) {
        eprintln!("radio2000: {err}");
    }
    let spec = window_spec();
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
            genre: Some("Ambient".into()),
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

        // The remembered station is selected, not drawn: the board opens even.
        let mut rt = rune::Runtime::new(
            state,
            view,
            WINDOW,
            rune::Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        rt.frame(0.0);
        for row in 0..3 {
            assert_opacity(&rt, row, 1.0, "the remembered station is marked");
        }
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
        assert_eq!(
            state.list().selected().map(|entry| entry.address.as_str()),
            Some("https://example.test/2")
        );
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

    /// Scenario: a paused station says it is paused
    #[test]
    fn a_paused_station_says_it_is_paused() {
        let mut state = window();
        state.press_row(0);

        assert_eq!(state.card_note(0), "paused");
        assert_eq!(state.card_note(1), "", "another card picked up the note");
        assert_eq!(
            state.list().playing(),
            Some(0),
            "the board lost the station"
        );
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

    /// Scenario: a station being retried says so
    #[test]
    fn a_station_being_retried_says_so() {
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

    /// Scenario: a station that failed says why
    #[test]
    fn a_station_that_failed_says_why() {
        let mut state = window();
        assert!(state.apply(Event::Failed {
            id: 0,
            message: "the station answered 403".into(),
        }));
        assert_eq!(state.card_note(0), "the station answered 403");
        assert_eq!(state.list().playing(), None);
        assert_eq!(state.card_note(1), "", "another card picked up the note");
    }

    #[test]
    fn nothing_is_said_on_a_card_that_is_not_playing() {
        let state = AppState::for_test(entries(3));
        assert_eq!(state.card_note(0), "");
    }

    /// The style is still kept for the next session, even though the card no
    /// longer writes it down.
    #[test]
    fn a_style_a_station_announces_is_remembered() {
        let store = store("app-style.conf");
        let mut state = AppState::restored(entries(3), None, store);
        state.play(1);
        started(&mut state);

        assert_eq!(state.list().style_at(1), Some("Ambient"));

        let restored = AppState::restored(entries(3), None, Store::at(".tmp/app-style.conf"));
        assert_eq!(restored.list().style_at(1), Some("Ambient"));
    }

    #[test]
    fn a_station_that_announces_no_style_has_none() {
        let mut state = window();
        state.apply(Event::Started { id: 0, genre: None });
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

    /// The rail writes once, when the gesture ends, not on every pointer move.
    #[test]
    fn the_volume_is_written_when_the_drag_ends() {
        let path = ".tmp/app-volume-drag.conf";
        let _ = std::fs::remove_file(path);
        let state = AppState::restored(entries(3), None, Store::at(path));
        let mut rt = rune::Runtime::new(
            state,
            view,
            WINDOW,
            rune::Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        rt.frame(0.0);
        let [x, y, w, h] = rt
            .presented("volume")
            .expect("the rail is not in the frame")
            .0;
        let (mid, top, bottom) = (x + w / 2.0, y, y + h - 1.0);

        // A press at the bottom: silent, and nothing written yet.
        rt.pointer_down(mid, bottom);
        rt.frame(0.0);
        assert!(
            !std::path::Path::new(path).exists(),
            "the press wrote the file"
        );

        // A move to the middle: half, and still nothing written.
        rt.pointer_move(mid, top + h / 2.0);
        rt.frame(0.0);
        assert!(
            !std::path::Path::new(path).exists(),
            "a pointer move wrote the file"
        );

        // The release is the one write.
        rt.pointer_up(mid, top + h / 2.0);
        rt.frame(0.0);
        let mut read_back = Store::at(path);
        let volume = read_back.load().volume;
        assert!(
            (49..=51).contains(&volume),
            "the release wrote {volume}, not about half the rail"
        );
        let _ = std::fs::remove_file(path);
    }

    /// Scenario: the title names the station and the track
    #[test]
    fn the_title_names_the_station_and_the_track() {
        let mut state = window();
        assert_eq!(
            state.window_title(),
            "Station 0",
            "the station is not named"
        );

        assert!(state.apply(Event::Title {
            id: 0,
            title: "Bonobo - Kerala".into()
        }));
        assert_eq!(state.window_title(), "Station 0 · Bonobo - Kerala");
    }

    /// Scenario: a new track replaces the title
    #[test]
    fn a_new_track_replaces_the_title() {
        let mut state = window();
        state.apply(Event::Title {
            id: 0,
            title: "First Track".into(),
        });
        state.apply(Event::Title {
            id: 0,
            title: "Second Track".into(),
        });

        assert_eq!(state.window_title(), "Station 0 · Second Track");
    }

    #[test]
    fn an_empty_announcement_keeps_the_last_track_in_the_title() {
        let mut state = window();
        state.apply(Event::Title {
            id: 0,
            title: "First Track".into(),
        });
        state.apply(Event::Title {
            id: 0,
            title: "\u{7}\u{1b}".into(),
        });

        assert_eq!(state.window_title(), "Station 0 · First Track");
    }

    /// Scenario: a station that announces no track is still named
    #[test]
    fn a_station_that_announces_no_track_is_still_named() {
        let state = window();
        assert_eq!(state.window_title(), "Station 0");
    }

    /// Scenario: a window with nothing playing names the app
    #[test]
    fn a_window_with_nothing_playing_names_the_app() {
        let state = AppState::for_test(entries(3));
        assert_eq!(state.list().playing(), None);
        assert_eq!(state.window_title(), "radio2000");
    }

    #[test]
    fn a_control_character_never_reaches_the_window_title() {
        let mut state = window();
        state.apply(Event::Title {
            id: 0,
            title: "\u{7}Bad\u{7}\u{1b}Track".into(),
        });

        let title = state.window_title();
        assert!(
            !title.chars().any(char::is_control),
            "a control character reached the title: {title:?}"
        );
        assert!(title.ends_with("Bad Track"), "{title:?}");
    }

    #[test]
    fn the_window_title_uses_the_stations_real_name() {
        let entries = vec![Entry {
            title: "atr1e8aswa5tv (radiojar)".into(),
            address: "http://n0d.radiojar.com/atr1e8aswa5tv".into(),
        }];
        let mut state = AppState::for_test(entries);
        state.play(0);

        assert_eq!(state.window_title(), "Size Radio");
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

    /// Scenario: the window opens at its own size whatever the playlist
    #[test]
    fn the_window_opens_at_its_own_size_whatever_the_playlist() {
        // The opening size and the floor do not follow the station count, so a
        // longer playlist scrolls rather than asking for a taller window.
        assert_eq!(opening_size(), (1000.0, 620.0));
        assert_eq!(minimum_size(), (420.0, 320.0));

        // The window is handed those sizes, not only numbers computed beside them.
        let spec = window_spec();
        assert_eq!(spec.min_size, Some((420.0, 320.0)));
        assert_eq!(spec.size, (1000.0, 620.0));
    }

    /// The window the frame tests lay out: the app's own opening size.
    const WINDOW: (f32, f32) = (1000.0, 620.0);

    fn framed_at(count: usize, window: (f32, f32)) -> rune::Runtime<AppState> {
        let mut rt = rune::Runtime::new(
            AppState::for_test(entries(count)),
            view,
            window,
            rune::Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        rt.frame(0.0);
        rt
    }

    fn framed(count: usize) -> rune::Runtime<AppState> {
        framed_at(count, WINDOW)
    }

    /// Scenario: every card keeps one size
    #[test]
    fn every_card_keeps_one_size() {
        // Seven stations, at the opening width and at a width that fits fewer
        // cards to a line.
        for window in [(1000.0, 620.0), (800.0, 620.0)] {
            let rt = framed_at(7, window);
            let rects: Vec<[f32; 4]> = (0..7)
                .map(|row| {
                    rt.presented(&row_id(row))
                        .unwrap_or_else(|| panic!("card {row} is not in the frame"))
                        .0
                })
                .collect();
            for (row, rect) in rects.iter().enumerate() {
                assert!(
                    (rect[2] - CARD_WIDTH).abs() <= 1.0,
                    "card {row} is {} points wide, not {CARD_WIDTH}",
                    rect[2]
                );
                assert!(
                    (rect[3] - CARD_HEIGHT).abs() <= 1.0,
                    "card {row} is {} points tall, not {CARD_HEIGHT}",
                    rect[3]
                );
            }

            // The gap right of card 0 and the gap under it are the same, so the
            // spaces between cards are even in both directions.
            let sideways = rects[1][0] - (rects[0][0] + rects[0][2]);
            let down = rects[5][1] - (rects[0][1] + rects[0][3]);
            assert!(
                sideways > GAP - 1.0 && sideways <= GAP + 1.0,
                "the gap between cards in a line is {sideways}, not {GAP}"
            );
            assert!(
                down > GAP - 1.0 && down <= GAP + 1.0,
                "the gap between lines is {down}, not {GAP}"
            );
        }
    }

    /// Scenario: a long playlist scrolls in a short window
    #[test]
    fn a_long_playlist_scrolls_in_a_short_window() {
        // The whole board fits the opening window: nothing to scroll.
        let rt = framed(27);
        let (_, max) = rt
            .scroll_max_f64(BOARD)
            .expect("the board has no scroll viewport");
        assert!(max <= 0.5, "the board scrolls in the window it opens at");

        // A short window holds part of the board, and the last card is past its
        // bottom edge until the board is scrolled.
        let mut rt = framed_at(27, (1000.0, 400.0));
        let (_, max) = rt
            .scroll_max_f64(BOARD)
            .expect("the board has no scroll viewport");
        assert!(max > 0.0, "the board does not scroll in a short window");

        rt.wheel(500.0, 200.0, -10_000.0);
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let (_, offset) = rt
            .scroll_offset_f64(BOARD)
            .expect("the board has no scroll viewport");
        assert!(offset > 0.0, "the wheel did not move the board");

        let [_, y, _, h] = rt
            .presented(&row_id(26))
            .expect("the last card is not in the frame after scrolling")
            .0;
        assert!(
            y + h <= 400.0,
            "the last card ends at {}, the window at 400",
            y + h
        );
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

    /// Each card carries its station's name, and the cover is painted under it.
    #[test]
    fn every_card_carries_its_stations_name() {
        let rt = framed(27);
        let tree = rt.accessibility_tree();
        for row in 0..27 {
            assert!(
                rt.presented(&row_id(row)).is_some(),
                "card {row} is not in the frame"
            );
            let name = format!("Station {row}");
            assert!(
                tree.nodes
                    .iter()
                    .any(|(_, node)| node.value() == Some(name.as_str())),
                "card {row} does not show its name"
            );
        }
    }

    /// A card shows the station's own name, not the title the playlist gave it.
    #[test]
    fn a_card_shows_the_stations_real_name() {
        let entries = vec![
            Entry {
                title: "atr1e8aswa5tv (radiojar)".into(),
                address: "http://n0d.radiojar.com/atr1e8aswa5tv".into(),
            },
            Entry {
                title: "My Own Station".into(),
                address: "https://example.test/live".into(),
            },
        ];
        let mut rt = rune::Runtime::new(
            AppState::for_test(entries),
            view,
            WINDOW,
            rune::Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        rt.frame(0.0);
        let tree = rt.accessibility_tree();
        let values: Vec<&str> = tree
            .nodes
            .iter()
            .filter_map(|(_, node)| node.value())
            .collect();
        assert!(
            values.contains(&"Size Radio"),
            "the card does not show the station's name: {values:?}"
        );
        assert!(values.contains(&"My Own Station"));
        assert!(
            !values.contains(&"atr1e8aswa5tv (radiojar)"),
            "the card still shows the playlist's title"
        );
    }

    /// Scenario: the playing card stands out from the board
    #[test]
    fn the_playing_card_stands_out_from_the_board() {
        let rt = framed_playing(3, 1);

        assert_opacity(&rt, 1, 1.0, "the playing card is held back");
        for row in [0, 2] {
            assert_opacity(&rt, row, RECEDED, "a card that is not playing stands out");
        }
    }

    /// Scenario: a board with nothing playing is even
    #[test]
    fn a_board_with_nothing_playing_is_even() {
        let rt = framed(3);

        for row in 0..3 {
            assert_opacity(&rt, row, 1.0, "an idle card is held back");
        }
    }

    /// Scenario: a paused station is still the marked card
    #[test]
    fn a_paused_station_is_still_the_marked_card() {
        let mut state = AppState::for_test(entries(3));
        state.play(1);
        state.press_row(1);
        assert!(state.is_paused());

        let mut rt = rune::Runtime::new(
            state,
            view,
            WINDOW,
            rune::Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        rt.frame(0.0);

        assert_eq!(opacity(&rt, 1), 1.0, "the paused card lost the highlight");
        assert!(opacity(&rt, 0) < 1.0, "the board did not recede");
    }

    /// Asserts a card's presented opacity within a hundredth.
    fn assert_opacity(rt: &rune::Runtime<AppState>, row: usize, want: f32, what: &str) {
        let got = opacity(rt, row);
        assert!(
            (got - want).abs() < 0.01,
            "{what}: card {row} is at {got}, not {want}"
        );
    }

    /// The presented opacity of a card, 1.0 when nothing holds it back.
    fn opacity(rt: &rune::Runtime<AppState>, row: usize) -> f32 {
        rt.presented(&row_id(row))
            .unwrap_or_else(|| panic!("card {row} is not in the frame"))
            .1
    }

    /// A frame with one station playing.
    fn framed_playing(count: usize, playing: usize) -> rune::Runtime<AppState> {
        let mut state = AppState::for_test(entries(count));
        state.play(playing);
        let mut rt = rune::Runtime::new(
            state,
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
}
