# Tasks

## Decision

- [x] 1.1 ADR 0002 accepted at its gate, with the pin and the patch list written
  down.
  Verify: `adr/0002-rune-ui.md` is `Accepted`, `adr/README.md` has its row, and
  `node scripts/gate.mjs station-table --verify` exits 0.

## Dependencies

- [x] 2.1 `rune` and `rune-kit` build at one revision with all nine patches used.
  Verify: `cargo build` finishes with no `Patch ... was not used` warning, and
  `grep -c 'git = "https://github.com/anomalyco/rune"' Cargo.toml` prints 11.

## Playlist

- [x] 3.1 A `.m3u8` becomes a list of stations in file order, with its `#EXTINF`
  title.
  Verify: `cargo test --test playlist` lists the 26 corpus stations in order.
- [x] 3.2 A line that is not a station is skipped.
  Verify: `cargo test --test playlist` passes the broken-line case.

## Window

- [x] 4.1 Selecting a station starts it and moves the playing mark.
  Verify: `cargo test --test app` passes the selection and mark cases.
- [x] 4.2 The playing row shows the station's title updates and other rows do
  not change.
  Verify: `cargo test --test app` passes the title case.
- [x] 4.3 Sorting reorders the list and keeps the selection.
  Verify: `cargo test --test app` passes the sort case.
- [x] 4.4 Next and previous wrap at the ends.
  Verify: `cargo test --test app` passes both transport cases.
- [x] 4.5 The window renders headlessly with the playlist's rows.
  Verify: `cargo run -- --snap .tmp/table.png --playlist tests/fixtures/radio-playlist.m3u8`
  writes a PNG, and a runtime test finds the row keys.

## Finish

- [x] 5.1 The command-line mode still plays one address.
  Verify: `cargo run -- "http://ice6.somafm.com/groovesalad-128-mp3" --seconds 5`
  prints the station and stops with status 0.
- [x] 5.2 Whole gate green.
  Verify: `bash scripts/verify.sh` exits 0.
- [x] 5.3 Repo facts record the pin and the snapshot command.
  Verify: `grep -n 'rune' REPO-FACTS.md` finds the revision and the command.
- [x] 5.4 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'window' CHANGELOG.md` finds one entry.
- [x] 5.5 Reviewed, archived and merged without squash.
  Verify: `review-change` reports no Must fix; `openspec list` shows no active
  change; the merge keeps plan, feat and archive commits.
