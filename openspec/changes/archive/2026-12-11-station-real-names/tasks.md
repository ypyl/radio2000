# Tasks

## 1. The names

- [x] 1.1 Add `Entry::name()` to `src/playlist.rs`: the playlist's title, unless
      a table of address fragments knows the station's own name.
- [x] 1.2 Fill the table with the three stations: `atr1e8aswa5tv` is Size Radio,
      `brfm` (and the `bagel` title) is Black Rock FM, `261635` is Free Rock.
      Verify: a test names each of the three by address, and an unknown address
      keeps the title it was given.
- [x] 1.3 The card in `src/app.rs` shows the station's name. Verify: a frame test
      renders a card whose playlist title is `atr1e8aswa5tv (radiojar)` and reads
      `Size Radio` off it.
- [x] 1.4 Correct the cover comment in `src/scene.rs` that still calls Free Rock
      a directory channel. Verify: the comment names the station.

## 2. The record

- [x] 2.1 `CHANGELOG.md`: one entry under `## Unreleased`, in the listener's
      words.
- [x] 2.2 `cargo test`, `cargo fmt --check` and
      `cargo clippy --all-targets -- -D warnings` clean.
- [x] 2.3 `bash scripts/verify.sh` green, and the exact commands and results in
      the archive commit.
- [x] 2.4 `review-change` with no Must fix left.
