# Tasks

Every item says how completion is verified. The commands run from the repository
root.

## Dependencies and scaffold

- [ ] 1.1 Add `reqwest` (blocking, rustls), `symphonia` (mp3) and `cpal`.
  Verify: `cargo build` finishes; `grep -E '^(reqwest|symphonia|cpal)' Cargo.toml`
  shows three lines, and `Cargo.lock` gains them.
- [ ] 1.2 Generate the tone fixture with ffmpeg, not a recording.
  Verify: `ffprobe tests/fixtures/tone-1s.mp3` reports `mp3`, `44100 Hz`,
  `2 channels`.

## ICY

- [ ] 2.1 `IcyReader` strips metadata blocks and reports titles.
  Verify: `cargo test --test icy` passes the framing and title tests.
- [ ] 2.2 The title line keeps the previous title on an empty update.
  Verify: `cargo test --test icy` passes the empty-update test.
- [ ] 2.3 Metadata never reaches the audio bytes
  Verify: `cargo test --test icy` passes the byte-exactness test.

## Decode and output

- [ ] 3.1 Decode an MP3 stream to interleaved f32 at its own rate and channels.
  Verify: `cargo test --test decode` passes and prints 44100 / 2.
- [ ] 3.2 `WavSink` writes a playable file with patched sizes.
  Verify: `cargo test --test engine` asserts a non-empty file, and `ffprobe` on
  the produced file reports `pcm_s16le`, 44100 Hz, stereo.
- [ ] 3.3 `CpalSink` opens the default device at the stream's rate.
  Verify: `cargo run -- https://kathy.torontocast.com:1190/stream --seconds 3`
  plays on this machine, or exits with a sentence naming the rate it could not
  use.

## Engine and command line

- [ ] 4.1 The engine stops at the duration and on EOF, both with success.
  Verify: `cargo test --test engine` passes both stop tests within their
  deadlines.
- [ ] 4.2 An unreachable address is one sentence, non-zero exit.
  Verify: `cargo test --test network` passes; `cargo run -- http://127.0.0.1:1/`
  prints one line containing the address and exits 1.
- [ ] 4.3 The status lines report name, codec, bitrate, rate and now-playing.
  Verify: a manual run prints `CINEMIX Radio`, `MP3`, `128 kbps`, `44100 Hz`,
  `stereo`, then one `now playing:` line per update.

## Finish

- [ ] 5.1 Full gate green.
  Verify: `bash scripts/verify.sh` exits 0.
- [ ] 5.2 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'station plays' CHANGELOG.md` finds the entry.
- [ ] 5.3 Reviewed before commit.
  Verify: `review-change` reports no Must fix; the security checklist's answers
  are recorded in `design.md` when something needed one.
- [ ] 5.4 Archived and merged without squash.
  Verify: `openspec list` shows no active change; `git log --oneline --graph`
  shows plan, feat and archive under one merge; `node scripts/gate.mjs
  play-one-station --verify` exits 0 after the move.
