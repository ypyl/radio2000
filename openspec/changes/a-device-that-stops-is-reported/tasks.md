# Tasks

## 1. The bounded wait

- [ ] 1.1 In `src/sink.rs`, replace the unbounded wait in `CpalSink::write` with
      a wait that returns `Error::Audio` after a named ceiling, keeping the
      queue cap. Verified by `a_device_that_stops_is_treated_as_dropped`.
- [ ] 1.2 The test fills a default sink's queue past its cap with nothing
      draining it, sets a short ceiling, and asserts that the write fails
      instead of hanging.

## 2. The record

- [ ] 2.1 `CHANGELOG.md`: one entry under `## Unreleased`.
- [ ] 2.2 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test`: clean.
