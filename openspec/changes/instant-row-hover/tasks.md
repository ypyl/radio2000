# Tasks

- [x] 1.1 The window's kit carries instant hover curves.
  Verify: `grep -n 'motion.hover' src/app.rs` finds the setting, and
  `cargo build` passes.
- [x] 1.2 The window still draws and reads the same.
  Verify: `cargo test --lib app` passes, including the frame tests.
- [x] 1.3 A fast pointer leaves one row tinted, not a trail.
  Verify: the listener sweeps the pointer down the list and sees one tint.

- [x] 2.1 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'hover' CHANGELOG.md` finds it.
