# Tasks

## 1. The requirement

- [ ] 1.1 Replace "The window remembers the station" with the version that keeps
      the memory and drops the mark, carrying both of its scenarios. Verified by
      the delta spec merging into `openspec/specs/station-list/spec.md` at
      archive.
- [ ] 1.2 Extend `the_window_opens_on_the_last_station` in `src/app.rs`: render
      the restored window and assert every card is at full strength while nothing
      plays. The test name already carries the scenario title.

## 2. The record

- [ ] 2.1 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test`: clean.
