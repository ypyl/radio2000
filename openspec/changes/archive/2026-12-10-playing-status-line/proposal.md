# The window shows what is playing (L1)

## Why

The window shows which station is playing and the title it has announced, and
nothing about the audio itself. The command line prints the foobar2000 shape
`MP3 | 128 kbps | 44100 Hz | stereo`, but a listener who uses the window never
sees the codec, the bitrate, the sample rate, the channel layout, or how long
they have been listening. The status line is the last empty part of the layout
the app copied, and it is M2 in `README.md`.

## What Changes

- The window's bottom line shows the playing station's codec, bitrate, sample
  rate and channel layout, then the listening time, counted up once per second
  and starting again at zero when another station starts.
- Nothing is shown on that line while no station plays, and a failure still
  writes its one sentence there.
- The window starts receiving the stream's sample rate and channel count, which
  the decoder already reports and the audio worker currently discards, and a
  once-a-second progress signal from the play loop.

## Capabilities

**New Capabilities:** none. `playback` owns what the app reports about the sound
it is playing, and the line is that report inside the window.

**Modified Capabilities:** `playback`, with two added requirements: the window
shows the format, and the listening time counts up. No existing requirement
changes.

## Impact

- The status line's text and the elapsed-time format, with unit tests beside
  them, in `src/status.rs`.
- The play loop reports progress as well as the format, and the audio worker
  turns both into window events, in `src/engine.rs`, `src/player.rs`,
  `src/main.rs`.
- The window keeps the format and the elapsed time and draws the line, in
  `src/app.rs`. The list keeps nothing new.
- Scenario tests in `tests/`, the README's description of the window, and a
  changelog entry.

## Routing

0. **Observable behavior.** Yes: a line appears under the list, names the audio
   that is playing, and counts up. `playback`'s requirement set grows by two.
1. **Undoable easily.** One commit. No stored data and no published contract.
2. **Can a machine prove it correct.** Yes. The line and the elapsed format are
   pure functions with tests, and a window-state test feeds a format and a tick
   and reads the line back. `cargo test` needs no sound device and no network.
3. **Does anything outside depend on it.** `playback` is the contract and the
   change extends it. ADR 0001 already requires reporting what the stream
   announces, so no decision moves.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/playing-status-line/specs/playback/spec.md sha256:1f24666cfaad5159ba5fdbb2f467c45c231efc7cbe72d0ace76a45b5af826140
- Artifact: openspec/changes/playing-status-line/proposal.md sha256:c6cb609bedd128285d00fb2b086fb3a4d57d13757d34db56da39b748b00f2258
- Words: "(none)"
