# Tasks

- [x] 1.1 The duplicate `#[test]` is gone.
  Verify: `cargo clippy --all-targets -- -D warnings` finishes; `cargo test`
  passes 36.
- [x] 1.2 Whole gate green, archived and merged.
  Verify: `bash scripts/verify.sh` exits 0; `openspec list` shows no active
  change.
