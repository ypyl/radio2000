# Tasks

- [ ] 1.1 A station that sends nothing is given up on within the silence limit.
  Verify: `cargo test --test stall` passes, and the silent server's case ends
  with a stream error in under a second with a 300 ms limit.
- [ ] 1.2 A stream that keeps arriving slowly is not interrupted.
  Verify: `cargo test --test stall` plays the dribbled fixture to the end while
  the whole transfer takes longer than the limit.
- [ ] 1.3 The worker turns a stall into a reconnect, with no new event.
  Verify: `grep -n 'SILENCE' src/stream.rs` shows the constant, and
  `cargo test retry` covers the retry a dropped stream already gets.

- [ ] 2.1 The README says what a silent stream does, and stops claiming nothing
  notices it.
  Verify: `grep -n 'silent' README.md` finds the sentence.
- [ ] 2.2 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'silent' CHANGELOG.md` finds one entry.

- [ ] 3.1 Gate green.
  Verify: `bash scripts/verify.sh` exits 0, and
  `node scripts/gate.mjs detect-stalls --verify` exits 0 after archive.
