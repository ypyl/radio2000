# Tasks

- [x] 1.1 The station request names itself as `radio-2000/0.0.0`.
  Verify: `grep -n 'USER_AGENT' src/stream.rs` shows the constant, and
  `cargo test --test network` passes.
- [x] 1.2 A test fails if the user agent matches the blocked shape again.
  Verify: temporarily changing the constant to `radio2000/0.0.0` makes the test
  fail; the shipped string passes.
- [x] 1.3 A SomaFM station plays from the corpus.
  Verify: `cargo run -- "http://ice6.somafm.com/groovesalad-128-mp3" --seconds 10`
  prints `SomaFM: Groove Salad` and stops with status 0.
- [x] 2.1 The wrong 403 explanation is gone from the corpus note and repo facts.
  Verify: `grep -n 'radio-2000' tests/fixtures/radio-playlist.m3u8 REPO-FACTS.md`
  finds the corrected text, and `grep -n 'answered 403 to this machine'` finds
  nothing.
- [x] 2.2 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'SomaFM' CHANGELOG.md` finds one entry.
- [x] 3.1 Whole gate green, one commit, merged without squash.
  Verify: `bash scripts/verify.sh` exits 0; `openspec list` shows no active
  change; `git log --oneline --graph` shows the change under one merge.
