# Tasks

## 1. The range

- [x] 1.1 In `src/sink.rs`, give the taper its two ends: 0.0009 at the first step
      above silent and 0.5 at the top, square in between, zero silent. Verify:
      the sink test reads 0 at 0, 0.0009 at 1, a quarter of the top at 50, 0.5 at
      100, and 0.5 past it.

## 2. The record

- [x] 2.1 `DESIGN.md`: the volume section says the rail ends at half amplitude.
- [x] 2.2 `CHANGELOG.md`: one entry under `## Unreleased`.
- [x] 2.3 `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D
      warnings` and `bash scripts/verify.sh` clean.
- [x] 2.4 `review-change` with no Must fix left.
