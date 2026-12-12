# Tasks

## 1. The floor

- [ ] 1.1 In `src/app.rs`, derive the window's opening size and its minimum from
      the number of stations, and hand the minimum to the window. Verified by a
      test that the opening size for 27 stations is 1000 by 620 and the minimum
      is 420 by 620.
- [ ] 1.2 Render the board at that minimum for 27 and 31 stations and assert the
      last card's rectangle ends inside the frame. The test is named
      `a_short_window_still_reaches_every_station`, after the scenario.

## 2. The record

- [ ] 2.1 `CHANGELOG.md`: one entry under `## Unreleased`.
- [ ] 2.2 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test`: clean.
