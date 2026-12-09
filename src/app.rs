//! The window: a playlist, one selected station, and its now-playing line.

use rune::tok::{self, type_};
use rune::{App, AppHandle, AppSpec, Cx, El, Tx, col, el, row, text};
use rune_kit::{Cell, Kit, SortDir, Table, TableColumn, TableState};

use crate::list::{SortBy, StationList, row_id};
use crate::player::{Event, Player};
use crate::playlist::Entry;

/// Everything the window reads and changes.
pub struct AppState {
    list: StationList,
    table: TableState,
    player: Player,
    handle: Option<AppHandle<AppState>>,
    play_id: u64,
    status: Option<String>,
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
            | Event::Title { id, .. }
            | Event::Ended { id }
            | Event::Failed { id, .. } => *id,
        };
        if id != self.play_id {
            return false;
        }
        match event {
            Event::Started { codec, bitrate, .. } => {
                self.list.set_format(codec, bitrate);
                true
            }
            Event::Title { title, .. } => self.list.set_title(&title),
            Event::Ended { .. } => {
                self.list.stop();
                true
            }
            Event::Failed { message, .. } => {
                self.list.stop();
                self.status = Some(message);
                true
            }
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

    let status = s.status.clone().unwrap_or_default();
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
