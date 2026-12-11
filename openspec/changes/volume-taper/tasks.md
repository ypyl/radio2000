# Tasks

## 1. The taper

- [ ] 1.1 In `src/sink.rs`, make `scale` apply the square of the volume's
      fraction of full. Verify: half the rail plays a quarter of the amplitude, a
      tenth plays a hundredth, silent plays nothing and full is unchanged.
- [ ] 1.2 Keep the rail, its number and the stored volume as positions, so a
      stored setting means the same thing across the change.

## 2. The record

- [ ] 2.1 `CHANGELOG.md`: one entry under `## Unreleased`.
- [ ] 2.2 `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D
      warnings` and `bash scripts/verify.sh` clean.
- [ ] 2.3 `review-change` with no Must fix left.
