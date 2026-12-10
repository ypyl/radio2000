# Design

The decision is in [ADR 0004](../../../adr/0004-listening-state.md). This is how
it lands in the code.

## The store

`src/store.rs` owns the file and nothing else. `Store::in_profile()` builds the
path from `%APPDATA%` and returns `None` when the variable is unset, so a
machine without a profile keeps no state instead of writing somewhere else.
`Store::at(path)` exists for tests.

`load` reads at most 64 KB, requires valid UTF-8, and parses `key=value` lines,
skipping blanks, comments and anything it does not recognise. Every key that is
missing or unreadable takes its default, so the reader cannot fail: the worst
outcome is the defaults.

`save` creates the directory, writes `state.conf.tmp` beside the target and
renames it over, so a reader sees the old file or the new one and never half of
either. A save that fails is not reported: the state is a convenience, and the
listener has no use for a message about a file in their profile.

## What is remembered

`station` holds the station's address, not its row. Rows move when the list is
sorted or the playlist is edited, and an address is the only thing that still
names the same station afterwards.

`sort` holds a column id and `direction` holds `asc` or `desc`. `SortBy` grows
`column()` and `from_column()` so the table's columns, the store and the sort
handler share one spelling instead of three.

## The window

`AppState::restored` takes a `Store`, loads it, and applies what it found before
the first frame: the sort on the list and on the table's header, the selection on
the list and on the table's highlight. It never starts a station, so the window
opens quiet.

The sort handler and `play` write through the store when they change something.
`AppState::for_test` keeps no store, so no test writes into a profile.

## Tests

Store tests work on a file under `.tmp/`, named per test so they can run in
parallel. The window tests build a `Store` at such a file, write it, restore a
window from it, and read the selection and the sort back. The bad-file case
writes bytes that are not state and asserts the defaults.
