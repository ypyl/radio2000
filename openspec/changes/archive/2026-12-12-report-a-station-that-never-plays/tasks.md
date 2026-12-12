# Tasks

## 1. The classification

- [x] 1.1 In `src/player.rs`, record whether `Progress::Format` arrived during
      the attempt, and classify an error before it as `Refused` so the first
      attempt is reported instead of retried. Verified by
      `a_listen_that_never_played_is_not_retried`.
- [x] 1.2 Keep the retry for a listen that did play: `a_silent_stream_is_started_again`
      still passes.

## 2. The record

- [x] 2.1 `CHANGELOG.md`: one entry under `## Unreleased`.
- [x] 2.2 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test`: clean.
