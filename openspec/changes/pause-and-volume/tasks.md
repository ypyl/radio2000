# Tasks

- [ ] 1.1 A paused listen writes nothing to the sink but keeps reading.
  Verify: `cargo test --test engine` plays a fixture with the pause flag set
  and finds the sink empty and the reader drained.
- [ ] 1.2 Pausing empties what the sink already buffered.
  Verify: the same test finds the sink's flush called while paused.
- [ ] 1.3 The listening time stops while paused.
  Verify: `cargo test --test engine` collects no second marks during a pause and
  finds them continuing after it.
- [ ] 1.4 The volume scales a sample.
  Verify: `cargo test sink` covers full, half and silent.

- [ ] 2.1 The pause flag and the volume reach the audio worker.
  Verify: `cargo test --lib player` or the window test shows the worker's pause
  flag flipping, and `grep -n 'with_volume' src/player.rs` shows the sink built
  with the player's volume.
- [ ] 2.2 The window has both controls and they say what they do.
  Verify: `cargo test --lib app` covers the label flipping between `Pause` and
  `Play`, and the volume being kept when another station starts.
- [ ] 2.3 The controls are drawn.
  Verify: `cargo run -- --playlist tests/fixtures/radio-playlist.m3u8` shows the
  button and the slider, and the frame test finds them.

- [ ] 3.1 The README says how to pause and how to set the volume.
  Verify: `grep -n 'pause\|volume' README.md` finds both.
- [ ] 3.2 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'pause' CHANGELOG.md` finds one entry.

- [ ] 4.1 Gate green.
  Verify: `bash scripts/verify.sh` exits 0, and
  `node scripts/gate.mjs pause-and-volume --verify` exits 0 after archive.
