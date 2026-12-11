# Tasks

## 1. The title

- [ ] 1.1 Add `AppState::window_title()`: the playing station's own name, then
      the announced track after a middle dot when there is one, cleaned with the
      existing one-line cleaner and capped; `radio2000` while nothing plays.
      Verify: a test reads each case.
- [ ] 1.2 Hand the title to the window when a station starts, when a track
      arrives, and when a station stops. Verify: a handler test, or the frame
      state after each case.
- [ ] 1.3 An empty announcement keeps the last track in the title. Verify: the
      test asserts the last title survives.

## 2. The record

- [ ] 2.1 `CHANGELOG.md`: one entry under `## Unreleased`.
- [ ] 2.2 `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D
      warnings` and `bash scripts/verify.sh` clean.
- [ ] 2.3 `review-change` with no Must fix left.
