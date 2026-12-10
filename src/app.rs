//! The window: a playlist, one selected station, and its now-playing line.

use rune::tok::{self, type_};
use rune::{App, AppHandle, AppSpec, Cx, El, Tx, col, el, row, text};
use rune_kit::{Cell, Kit, SortDir, Table, TableColumn, TableState};

use crate::engine::StreamFormat;
use crate::list::{SortBy, StationList, row_id};
use crate::player::{Event, Player};
use crate::playlist::Entry;
use crate::status;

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
        self.list.play(entry, None);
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
                sample_rate,
                channels,
                ..
            } => {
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
    let kit = Kit::neutral(dark);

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
        TableColumn::new("address", "Address")
            .flex(2.0)
            .min(150.0)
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
            "address" => Cell::text(s.list.address_at(row).unwrap_or_default()).muted(),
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
        let by = match column {
            "station" => SortBy::Title,
            "address" => SortBy::Address,
            _ => SortBy::Playlist,
        };
        s.list.sort(by, matches!(dir, SortDir::Descending));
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
                    button("◀ Previous", "prev", t)
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.step(false, tx)),
                )
                .child(
                    button("Next ▶", "next", t)
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.step(true, tx)),
                ),
        )
        .child(table.grow(1.0).min_h(0.0))
        .child(text(status).font(type_::LABEL).color(t.text_secondary))
}

/// Opens the window and runs it until it is closed.
pub fn open(entries: Vec<Entry>) {
    let spec = AppSpec::new("radio2000", (1000.0, 620.0), || unreachable!(), view);
    let app = App::new(spec);
    let handle = app.handle();
    app.init(move || AppState::new(entries, Some(handle.clone())))
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> AppState {
        let entries = (0..3)
            .map(|i| Entry {
                title: format!("Station {i}"),
                address: format!("https://example.test/{i}"),
            })
            .collect();
        let mut state = AppState::for_test(entries);
        state.play(0);
        state
    }

    /// The window has no handle here, so a listen keeps the request id it
    /// starts with: zero, which is what these events carry.
    fn started(state: &mut AppState) {
        state.apply(Event::Started {
            id: 0,
            name: Some("Station 0".into()),
            codec: Some("MP3".into()),
            bitrate: Some("128".into()),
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
