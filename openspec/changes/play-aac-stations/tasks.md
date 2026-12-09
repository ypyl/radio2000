# Tasks

- [ ] 1.1 `symphonia` gains the `aac` feature.
  Verify: `grep symphonia Cargo.toml` shows `["mp3", "aac"]`, and `cargo build`
  finishes without a new crate.
- [ ] 1.2 An AAC stream decodes to playable samples.
  Verify: `cargo test --test aac` passes on `tests/fixtures/tone-1s.aac`.
- [ ] 1.3 An unsupported codec is reported in one sentence.
  Verify: `cargo test --test unsupported` passes on
  `tests/fixtures/tone-1s-opus.ogg`, and the message names MP3 and AAC.
- [ ] 1.4 A live AAC station plays, and the HE-AAC one reports its own rate.
  Verify: `cargo run -- "http://stream.zeno.fm/cygwwun7a5zuv" --seconds 6 --wav
  .tmp/aac.wav` writes 6 s of `pcm_s16le` 44100 stereo; the 101.ru address writes
  6 s at 22050 mono.
- [ ] 2.1 README and repo facts say which codecs play.
  Verify: `grep -n 'AAC' README.md REPO-FACTS.md` finds each.
- [ ] 2.2 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'AAC' CHANGELOG.md` finds one entry.
- [ ] 3.1 Whole gate green, archived and merged.
  Verify: `bash scripts/verify.sh` exits 0; `openspec list` shows no active
  change; `node scripts/gate.mjs play-aac-stations --verify` exits 0 after the
  move.
