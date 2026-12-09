# Tasks

- [x] 1.1 A station name is drawn in the theme's ink.
  Verify: a light headless render measures the station text at 15:1 against its
  background, where the user's screenshot read about 1.7:1.
- [x] 1.2 The highlight stays on the station that is playing.
  Verify: `cargo test --test ui_style` passes; after `play(1)` the table's
  selection is `row-1`.
- [x] 1.3 The window still renders and the command line still plays.
  Verify: `cargo run -- --playlist tests/fixtures/radio-playlist.m3u8 --snap
  .tmp/rows.png` writes a PNG, and `cargo run -- <address> --seconds 3` plays.
- [x] 1.4 Whole gate green, archived and merged.
  Verify: `bash scripts/verify.sh` exits 0 twice; `openspec list` shows no active
  change; one merge in the graph.
