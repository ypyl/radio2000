# Tasks

- [ ] 1.1 The converter passes a matching stream through untouched.
  Verify: `cargo test resample` returns the same samples for the same format.
- [ ] 1.2 A mono stream reaches a stereo device, and the reverse.
  Verify: `cargo test resample` covers both, and the average is exact.
- [ ] 1.3 A 22050 Hz stream becomes 48000 Hz, one second to one second.
  Verify: `cargo test resample` converts one second of a constant and finds
  48000 frames of that constant, within four frames.
- [ ] 1.4 The sink opens the device at its own format when nothing matches.
  Verify: `grep -n 'f32_format' src/sink.rs` shows the fallback, and
  `cargo run -- "https://pub0102.101.ru:8443/stream/personal/aacp/64/261635"
  --seconds 3` plays instead of reporting the device format.
- [ ] 1.5 A station that already matched still plays without conversion.
  Verify: `cargo run -- "https://kathy.torontocast.com:1190/stream" --seconds 3`
  plays, and `cargo test` passes.

- [ ] 2.1 The ceiling is written down.
  Verify: `grep -n 'shortcut:' src/sink.rs` names linear interpolation and an
  upgrade trigger, and `bash scripts/check-change.sh` accepts the marker.
- [ ] 2.2 Changelog entry under `## Unreleased`.
  Verify: `grep -n '22050' CHANGELOG.md` finds the entry.

- [ ] 3.1 The gate is green.
  Verify: `bash scripts/verify.sh` exits 0.
