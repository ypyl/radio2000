//! The window: a playlist, one selected station, and its now-playing line.

use rune::tok::{self, type_};
use rune::{App, AppHandle, AppSpec, Cx, El, Tx, col, el, row, text};
use rune_kit::{Cell, Kit, Slider, SortDir, Table, TableColumn, TableState};

use crate::engine::StreamFormat;
use crate::list::{SortBy, StationList, row_id};
use crate::player::{Event, Player};
use crate::playlist::Entry;
use crate::sink;
use crate::status;
use crate::store::Store;

/// Everything the window reads and changes.
pub struct AppState {
    list: StationList,
    table: TableState,
    player: Player,
    handle: Option<AppHandle<AppState>>,
    play_id: u64,
    status: Option<String>,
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
            table: TableState::new().key("stations"),
            player: Player::new(),
            handle,
            play_id: 0,
            status: None,
            format: None,
            base: 0,
            elapsed: 0,
            store: None,
            paused: false,
            volume: sink::FULL,
        }
    }

    /// A window that opens on what the last session left behind.
    ///
    /// The station is selected and not started, and the sort is the one the
    /// listener last chose, on the list and on the table's header.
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
        app.list.sort(state.sort, state.descending);
        if state.sort == SortBy::Playlist {
            app.table.clear_sort();
        } else {
            let dir = if state.descending {
                SortDir::Descending
            } else {
                SortDir::Ascending
            };
            app.table.set_sort(state.sort.column(), dir);
        }

        if let Some(address) = &state.station
            && let Some(entry) = app.list.select_address(address)
        {
            app.table.select(row_id(entry));
        }
        app
    }

    /// Keeps the style a station announced, on its row and for the next session.
    fn learn_style(&mut self, style: &str) {
        let Some(address) = self.list.playing_address().map(str::to_string) else {
            return;
        };
        self.list.set_style(&address, style);
        if let Some(store) = &mut self.store {
            store.remember_style(&address, style);
        }
    }

    /// Stops or resumes the sound, and says which the button will do next.
    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        self.player.set_paused(self.paused);
    }

    /// Whether the sound is stopped.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// What the transport button offers: the action, not the state.
    pub fn pause_label(&self) -> &'static str {
        if self.paused {
            "▶ Play"
        } else {
            "❚❚ Pause"
        }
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

    /// Sorts the list and remembers the sort.
    pub fn sort(&mut self, by: SortBy, descending: bool) {
        self.list.sort(by, descending);
        if let Some(store) = &mut self.store {
            store.remember_sort(by, descending);
        }
    }

    /// A window state that starts nothing, for tests.
    pub fn for_test(entries: Vec<Entry>) -> Self {
        Self::new(entries, None)
    }

    fn step(&mut self, forward: bool, tx: &mut Tx) {
        if let Some(entry) = self.list.step(forward) {
            self.play(entry);
            // The next station can be outside the visible rows; bring it in, or
            // the buttons look like they did nothing.
            self.table.reveal(row_id(entry), tx);
        }
    }

    /// Starts a station and points the window's updates at its events.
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
        // The table keeps its own highlight; point it at the station that is
        // playing, so Next and Previous do not leave it on an older row.
        self.table.select(row_id(entry));
        self.status = None;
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
                self.status = None;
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
                self.status = Some(status::reconnecting(attempt, seconds));
                true
            }
            Event::Failed { message, .. } => {
                self.list.stop();
                self.format = None;
                self.base = 0;
                self.elapsed = 0;
                self.status = Some(message);
                true
            }
        }
    }

    /// The line under the list: a failure, or what is playing and for how long.
    pub fn line_text(&self) -> String {
        if let Some(status) = &self.status {
            return status.clone();
        }
        match self.format {
            Some(format) => status::playing(
                self.list.codec(),
                self.list.bitrate(),
                format.sample_rate,
                format.channels,
                self.elapsed,
            ),
            None => String::new(),
        }
    }

    /// Moves the selection without starting anything, for the headless test.
    pub fn select_for_test(&mut self, row: usize) -> Option<usize> {
        self.list.select_row(row)
    }

    /// The list, read-only.
    pub fn list(&self) -> &StationList {
        &self.list
    }

    /// The id the table shows as selected, for tests.
    pub fn table_selection(&self) -> Option<String> {
        self.table.selected().next().map(str::to_string)
    }

    /// The volume the audio worker holds, for tests.
    pub fn player_volume(&self) -> u32 {
        self.player.volume()
    }

    /// The sort the table's header shows, for tests.
    pub fn table_sort(&self) -> Option<(String, bool)> {
        self.table
            .sort()
            .map(|(column, dir)| (column.to_string(), matches!(dir, SortDir::Descending)))
    }
}

fn button(label: &str, key: &str, t: tok::Theme) -> El {
    el().key(key)
        .h(34.0)
        .px(14.0)
        .center()
        .radius(8.0)
        .fill(t.control_off)
        .child(text(label).font(type_::LABEL).color(t.text))
}

/// Builds the window from the list.
pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);
    let mut kit = Kit::neutral(dark);
    // Hovering must not leave a trail: with the kit's eased exit curve, a fast
    // pointer down the list leaves several rows tinted at once. rune-kit paints
    // the row's hover fill itself and has no switch, so the curves are what we
    // own here. Instant in both directions, so only the row under the pointer
    // is ever tinted.
    kit.motion.hover = Some((rune::Anim::INSTANT, rune::Anim::INSTANT));

    let table = Table::new(
        |s: &AppState| &s.table,
        |s: &mut AppState| &mut s.table,
        |s: &AppState| s.list.len(),
        |s: &AppState, row: usize| row_id(s.list.entry_at(row).unwrap_or_default()).into(),
    )
    .column(TableColumn::new("playing", "").width(26.0))
    .column(
        TableColumn::new("station", "Station")
            .flex(2.0)
            .min(170.0)
            .sortable(),
    )
    .column(
        TableColumn::new("style", "Style")
            .flex(1.0)
            .min(100.0)
            .sortable(),
    )
    .column(TableColumn::new("now", "Now playing").flex(3.0).min(200.0))
    .column(TableColumn::new("codec", "Codec").width(84.0))
    .column(TableColumn::new("kbps", "Bitrate").width(84.0))
    .cell(move |s: &AppState, row: usize, column: &str| {
        let playing = s.list.is_playing(row);
        match column {
            "playing" => Cell::text(if playing { "▶" } else { "" }),
            "station" => match s.list.entry_at(row) {
                Some(entry) => Cell::el(el().key(row_id(entry)).child(
                    text(s.list.title_at(row).unwrap_or_default()).color(tok::theme(dark).text),
                )),
                None => Cell::text(""),
            },
            "style" => Cell::text(s.list.style_at(row).unwrap_or_default()).muted(),
            "now" if playing => Cell::text(s.list.now_playing().unwrap_or_default()),
            "codec" if playing => Cell::text(s.list.codec().unwrap_or_default()).mono(),
            "kbps" if playing => Cell::text(
                s.list
                    .bitrate()
                    .map(|kbps| format!("{kbps} kbps"))
                    .unwrap_or_default(),
            )
            .mono(),
            _ => Cell::text(""),
        }
    })
    .on_select(|s: &mut AppState, id: &str, _tx| {
        if let Some(entry) = s.list.select_id(id) {
            s.play(entry);
        }
    })
    .on_sort(|s: &mut AppState, column: &str, dir: SortDir, _tx| {
        let by = SortBy::from_column(column).unwrap_or(SortBy::Playlist);
        s.sort(by, matches!(dir, SortDir::Descending));
    })
    .build(s, &kit);

    let status = s.line_text();
    let sub = text(format!("{} stations", s.list.len()))
        .font(type_::LABEL)
        .color(t.text_secondary);

    col()
        .w_full()
        .h_full()
        .min_h(0.0)
        .gap(10.0)
        .padding(14.0)
        .fill(t.bg)
        .child(
            row()
                .w_full()
                .gap(10.0)
                .child(text("radio2000").font(type_::TITLE).color(t.text))
                .child(sub)
                .child(el().grow(1.0))
                .child(
                    button(s.pause_label(), "pause", t)
                        .on_press(|s: &mut AppState, _tx: &mut Tx| s.toggle_pause()),
                )
                .child(
                    button("◀ Previous", "prev", t)
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.step(false, tx)),
                )
                .child(
                    button("Next ▶", "next", t)
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.step(true, tx)),
                )
                .child(
                    Slider::new("volume", s.volume as f32)
                        .range(0.0..=100.0)
                        .step(1.0)
                        .label("Volume")
                        .value_text(format!("{}%", s.volume))
                        .width(120.0)
                        .on_change(|s: &mut AppState, value, _done| {
                            s.set_volume(value.round() as u32);
                        })
                        .build(&kit),
                ),
        )
        .child(table.grow(1.0).min_h(0.0))
        .child(text(status).font(type_::LABEL).color(t.text_secondary))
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
        assert_eq!(state.table_selection().as_deref(), Some("row-1"));
    }

    /// Scenario: the last sort is the sort on screen.
    #[test]
    fn the_last_sort_is_the_sort_on_screen() {
        let mut store = store("app-restore-sort.conf");
        store.remember_sort(SortBy::Title, true);

        let state = AppState::restored(entries(3), None, store);

        let titles: Vec<String> = (0..state.list().len())
            .map(|row| state.list().at(row).unwrap().title.clone())
            .collect();
        assert_eq!(titles, vec!["Station 2", "Station 1", "Station 0"]);
        assert_eq!(state.list().sort_key(), (SortBy::Title, true));
        assert_eq!(state.table_sort(), Some(("station".to_string(), true)));
    }

    /// Scenario: a station that left the playlist leaves nothing selected.
    #[test]
    fn a_station_that_left_the_playlist_leaves_nothing_selected() {
        let mut store = store("app-restore-missing.conf");
        store.remember_station("https://example.test/gone");
        store.remember_sort(SortBy::Style, false);

        let state = AppState::restored(entries(3), None, store);

        assert!(state.list().selected().is_none());
        assert_eq!(state.table_selection(), None);
        assert_eq!(state.list().sort_key(), (SortBy::Style, false));
    }

    /// Scenario: an unreadable state file opens the window at its defaults.
    #[test]
    fn an_unreadable_state_file_opens_the_window_at_its_defaults() {
        std::fs::create_dir_all(".tmp").expect("cannot make .tmp");
        let path = PathBuf::from(".tmp").join("app-restore-junk.conf");
        std::fs::write(&path, [0xff, 0xfe, 0x00, 0x01]).expect("cannot write");

        let state = AppState::restored(entries(3), None, Store::at(&path));

        assert!(state.list().selected().is_none());
        assert_eq!(state.list().sort_key(), (SortBy::Playlist, false));
        assert!(state.table_sort().is_none());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_sort_choice_is_written_where_the_next_session_reads_it() {
        let store = store("app-remember-sort.conf");
        let mut state = AppState::restored(entries(3), None, store);
        state.sort(SortBy::Style, true);

        let mut read_back = Store::at(".tmp/app-remember-sort.conf");
        let saved = read_back.load();
        assert_eq!(saved.sort, SortBy::Style);
        assert!(saved.descending);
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

    /// Scenario: the status line names the playing station's format.
    #[test]
    fn the_window_shows_the_format_of_the_playing_station() {
        let mut state = window();
        started(&mut state);
        assert_eq!(
            state.line_text(),
            "MP3 | 128 kbps | 44100 Hz | stereo | 00:00:00"
        );
    }

    /// Scenario: the listening time starts again with a new station.
    #[test]
    fn the_listening_time_starts_again_with_a_new_station() {
        let mut state = window();
        started(&mut state);
        assert!(state.apply(Event::Tick { id: 0, seconds: 65 }));
        assert!(state.line_text().ends_with("00:01:05"));

        state.play(1);
        started(&mut state);
        assert!(state.line_text().ends_with("00:00:00"));
    }

    /// Scenario: a paused station goes silent (the window's share: it says so).
    #[test]
    fn the_pause_button_says_what_it_does() {
        let mut state = window();
        assert!(!state.is_paused());
        assert_eq!(state.pause_label(), "❚❚ Pause");

        state.toggle_pause();
        assert!(state.is_paused());
        assert_eq!(state.pause_label(), "▶ Play");

        state.toggle_pause();
        assert!(!state.is_paused());
        assert_eq!(state.pause_label(), "❚❚ Pause");
    }

    #[test]
    fn a_new_station_plays_even_when_the_last_one_was_paused() {
        let mut state = window();
        state.toggle_pause();
        assert!(state.is_paused());

        state.play(1);

        assert!(!state.is_paused(), "the new station started paused");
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

    #[test]
    fn moving_the_slider_writes_the_volume() {
        let store = store("app-remember-volume.conf");
        let mut state = AppState::restored(entries(3), None, store);
        state.set_volume(30);

        let mut read_back = Store::at(".tmp/app-remember-volume.conf");
        assert_eq!(read_back.load().volume, 30);
    }

    /// Scenario: a style a station announces appears in its row.
    #[test]
    fn a_style_a_station_announces_appears_in_its_row() {
        let store = store("app-style.conf");
        let mut state = AppState::restored(entries(3), None, store);
        state.play(1);

        started(&mut state);

        assert_eq!(state.list().style_at(1), Some("Ambient"));
        assert_eq!(state.list().style_at(0), None);

        // A fresh window on the same file sees it too.
        let restored = AppState::restored(entries(3), None, Store::at(".tmp/app-style.conf"));
        assert_eq!(restored.list().style_at(1), Some("Ambient"));
    }

    /// Scenario: a station with no known style shows nothing.
    #[test]
    fn a_station_with_no_known_style_shows_nothing() {
        let mut state = window();
        state.apply(Event::Started {
            id: 0,
            name: Some("Station 0".into()),
            codec: Some("MP3".into()),
            bitrate: Some("128".into()),
            genre: None,
            sample_rate: 44_100,
            channels: 2,
        });
        assert_eq!(state.list().style_at(0), None);
        assert!(
            state.list().playing().is_some(),
            "the station stopped playing"
        );
    }

    /// Scenario: the volume is kept for the next station.
    #[test]
    fn the_volume_is_kept_for_the_next_station() {
        let mut state = window();
        state.set_volume(40);
        assert_eq!(state.volume(), 40);

        state.play(1);

        assert_eq!(state.volume(), 40);
        assert_eq!(state.player_volume(), 40, "the worker did not hear it");
    }

    #[test]
    fn the_volume_stops_at_full_and_at_silent() {
        let mut state = window();
        state.set_volume(500);
        assert_eq!(state.volume(), 100);
        state.set_volume(0);
        assert_eq!(state.volume(), 0);
    }

    /// Scenario: the window says the station is reconnecting.
    #[test]
    fn the_window_says_the_station_is_reconnecting() {
        let mut state = window();
        started(&mut state);
        assert!(state.apply(Event::Reconnecting {
            id: 0,
            attempt: 3,
            seconds: 4
        }));
        assert_eq!(state.line_text(), "reconnecting in 4s (attempt 3)");
    }

    /// Scenario: playing again clears the message.
    #[test]
    fn playing_again_clears_the_reconnect_message() {
        let mut state = window();
        started(&mut state);
        assert!(state.apply(Event::Reconnecting {
            id: 0,
            attempt: 1,
            seconds: 1
        }));
        assert_eq!(
            state.line_text(),
            "reconnecting in 1s (attempt 1)",
            "the message is not showing"
        );

        started(&mut state);
        assert_eq!(
            state.line_text(),
            "MP3 | 128 kbps | 44100 Hz | stereo | 00:00:00"
        );
    }

    #[test]
    fn the_listening_time_survives_a_reconnect() {
        let mut state = window();
        started(&mut state);
        assert!(state.apply(Event::Tick { id: 0, seconds: 65 }));
        assert!(state.line_text().ends_with("00:01:05"));

        assert!(state.apply(Event::Reconnecting {
            id: 0,
            attempt: 1,
            seconds: 1
        }));
        started(&mut state);
        // The play loop starts its count again after the new connection.
        assert!(state.apply(Event::Tick { id: 0, seconds: 1 }));
        assert!(
            state.line_text().ends_with("00:01:06"),
            "the time fell back: {}",
            state.line_text()
        );
    }

    #[test]
    fn nothing_is_shown_before_a_station_starts() {
        let state = AppState::for_test(Vec::new());
        assert_eq!(state.line_text(), "");
    }

    #[test]
    fn a_failure_takes_the_line_and_a_later_tick_does_not_replace_it() {
        let mut state = window();
        assert!(state.apply(Event::Failed {
            id: 0,
            message: "the station answered 403".into(),
        }));
        assert_eq!(state.line_text(), "the station answered 403");
        assert!(!state.apply(Event::Tick { id: 0, seconds: 3 }));
        assert_eq!(state.line_text(), "the station answered 403");
    }

    /// The line reaches the frame, not only the state: the window's last label
    /// carries it. A screenshot is not available headlessly, so the frame's own
    /// text is what the check reads.
    #[test]
    fn the_window_draws_the_line_it_was_given() {
        let mut state = window();
        started(&mut state);
        let mut rt = rune::Runtime::new(
            state,
            view,
            (900.0, 500.0),
            rune::Env {
                system_dark: true,
                scale: 1.0,
            },
        );
        rt.frame(0.0);
        let tree = rt.accessibility_tree();
        let drawn = tree
            .nodes
            .iter()
            .filter_map(|(_, node)| node.value())
            .any(|value| value == "MP3 | 128 kbps | 44100 Hz | stereo | 00:00:00");
        assert!(drawn, "the status line is not in the frame");
    }

    #[test]
    fn the_transport_and_the_volume_reach_the_frame() {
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
        let tree = rt.accessibility_tree();
        let drawn = |needle: &str| {
            tree.nodes.iter().any(|(_, node)| {
                node.label().is_some_and(|text| text.contains(needle))
                    || node.value().is_some_and(|text| text.contains(needle))
            })
        };
        assert!(drawn("Pause"), "the pause button is not in the frame");
        assert!(drawn("Volume"), "the volume slider is not in the frame");
        assert!(drawn("Style"), "the style column is not in the frame");
        assert!(!drawn("Address"), "the address column is still there");
    }

    #[test]
    fn a_tick_from_a_replaced_listen_is_ignored() {
        let mut state = window();
        started(&mut state);
        assert!(!state.apply(Event::Tick { id: 7, seconds: 3 }));
        assert_eq!(
            state.line_text(),
            "MP3 | 128 kbps | 44100 Hz | stereo | 00:00:00"
        );
    }
}
