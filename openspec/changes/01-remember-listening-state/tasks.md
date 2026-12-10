# Tasks

- [ ] 1.1 The store reads and writes the file the ADR describes.
  Verify: `cargo test store` round trips a station and a sort through a file
  under `.tmp/`.
- [ ] 1.2 A missing, unreadable or oversized file is the defaults.
  Verify: `cargo test store` covers each of the three, and none of them returns
  an error.
- [ ] 1.3 A save replaces the file instead of appending to it.
  Verify: `cargo test store` saves twice and reads one station back.

- [ ] 2.1 The list can select a station by its address.
  Verify: `cargo test --lib list` selects by address, and an address the list
  does not hold selects nothing.
- [ ] 2.2 The window opens on the last station, without starting it.
  Verify: `cargo test --lib app` restores a window from a written file and finds
  the station selected and `playing()` empty.
- [ ] 2.3 The window opens on the last sort, header included.
  Verify: the same test checks the row order and `TableState::sort`.
- [ ] 2.4 A remembered station that left the playlist leaves nothing selected and
  keeps the sort.
  Verify: `cargo test --lib app` covers it.
- [ ] 2.5 A state file that is not state opens the window at its defaults.
  Verify: `cargo test --lib app` covers it.

- [ ] 3.1 The app keeps the state in the profile and saves on change.
  Verify: `grep -n 'in_profile' src/app.rs` shows the startup path, and
  `cargo run -- --playlist tests/fixtures/radio-playlist.m3u8` writes
  `%APPDATA%\radio2000\state.conf` after a selection.

- [ ] 4.1 `ARCHITECTURE.md` shows the store in the container view.
  Verify: the diagram has the state file as a store, and the container table
  names `src/store.rs`.
- [ ] 4.2 The README and the changelog say what is remembered.
  Verify: `grep -n 'remember' README.md CHANGELOG.md` finds both.

- [ ] 5.1 Both gates green.
  Verify: `bash scripts/verify.sh` exits 0, and
  `node scripts/gate.mjs 01-remember-listening-state --verify` exits 0 after
  archive.
