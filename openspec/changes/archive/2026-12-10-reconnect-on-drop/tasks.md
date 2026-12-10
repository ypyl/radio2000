# Tasks

- [x] 1.1 The wait doubles up to a ceiling and stops after five attempts.
  Verify: `cargo test retry` shows the sequence one, two, four, eight, sixteen
  seconds and then none.
- [x] 1.2 A dropped stream is started again, and a station that drops five times
  is given up on with its reason.
  Verify: `cargo test retry` covers both with scripted attempts, without a
  socket or a clock.
- [x] 1.3 A station that fails its first connection is reported at once.
  Verify: `cargo test retry` shows one attempt and no wait.
- [x] 1.4 The listener stopping a listen ends the retries.
  Verify: `cargo test retry` shows no further attempt after the stop flag is set.
- [x] 1.5 The worker reconnects the station it was told to play.
  Verify: `grep -n 'retry::reconnect' src/player.rs` shows the worker runs it,
  and `cargo test retry` proves the decision it makes. A station cannot be made
  to drop on cue, so the first live drop the listener meets is the live check.

- [x] 2.1 The window says a retry is waiting, and the format line returns when
  it plays again.
  Verify: `cargo test --lib` covers `reconnecting in 4s (attempt 3)` and its
  removal.
- [x] 2.2 The listening time survives a reconnect.
  Verify: `cargo test --lib` shows a count of 65 s before the drop and 66 s
  after the next play loop second.

- [x] 3.1 The README says a dropped station starts again.
  Verify: `grep -n 'reconnect' README.md` finds the sentence.
- [x] 3.2 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'drops' CHANGELOG.md` finds one entry.

- [x] 4.1 Gate green.
  Verify: `bash scripts/verify.sh` exits 0, and
  `node scripts/gate.mjs reconnect-on-drop --verify` exits 0 after archive.
