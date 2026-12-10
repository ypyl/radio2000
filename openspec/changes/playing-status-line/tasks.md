# Tasks

- [ ] 1.1 The line and the elapsed format are built from their parts.
  Verify: `cargo test status` passes, covering `MP3 | 128 kbps | 44100 Hz |
  stereo`, `bitrate unknown`, and `01:04:11`.
- [ ] 1.2 The play loop reports whole seconds as well as the format.
  Verify: `cargo test --test engine` still passes, and a new test sees at least
  one second mark after a one-second fixture plays to its end.
- [ ] 1.3 The window shows the line once a station starts, counts it up, and
  starts it again for the next station.
  Verify: `cargo test --test app` passes, and `cargo run -- --playlist
  tests/fixtures/radio-playlist.m3u8 --snap .tmp/status.png` shows the line.
- [ ] 1.4 A failed station still writes its sentence, and nothing is shown
  before a station starts.
  Verify: `cargo test --test app` covers both.

- [ ] 2.1 The README says what the bottom line shows.
  Verify: `grep -n 'status line' README.md` finds the sentence.
- [ ] 2.2 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'listening time' CHANGELOG.md` finds one entry.

- [ ] 3.1 The gate is green and `bash scripts/verify.sh` exits 0.
  Verify: the three commands in Project facts pass, and
  `node scripts/gate.mjs playing-status-line --verify` exits 0 after archive.
