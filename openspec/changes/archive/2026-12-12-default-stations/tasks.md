# Tasks

## 1. The carried list

- [x] 1.1 Add `src/stations.rs` with the 27 stations: the names they use and their
      stream addresses, in board order.
- [x] 1.2 Test the list: 27 entries, no duplicate address, and every station
      resolving to a hand-picked cover rather than a derived one.
- [x] 1.3 In `src/main.rs`, choose the source: the named playlist, else the
      carried list when no arguments are given, else a one-address listen.
      Verify: a test reads a playlist's 26 stations over the carried 27, and an
      address produces no window.
- [x] 1.4 Update the usage text.

## 2. The record

- [x] 2.1 `README.md`: starting the app with no arguments.
- [x] 2.2 `CHANGELOG.md`: one entry under `## Unreleased`.
- [x] 2.3 `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D
      warnings` and `bash scripts/verify.sh` clean.
- [x] 2.4 `review-change` with no Must fix left.
