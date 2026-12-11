# Tasks

- [x] 1.1 The play loop records that it stopped on the stop flag and calls
      `sink.flush()` before `sink.finish()` on that path only.
      Verify: `cargo test stopped_listen` with the new test below.
- [x] 1.2 A test in `tests/engine.rs` sets the stop flag from a progress
      callback and asserts the sink was flushed and closed.
      Verify: it fails against the loop as it is today.
- [x] 1.3 `CHANGELOG.md`, one entry under `## Unreleased`.
- [x] 1.4 `bash scripts/verify.sh` green, and the exact commands in the archive
      commit.
