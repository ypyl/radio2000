# One station plays from the command line (L1)

## Why

Nothing plays audio yet. The riskiest part of the product is one chain: a live
stream interleaves metadata bytes into its audio, and a player that does not
separate them desyncs on the first track change. Until that chain works, any UI,
playlist or station directory is a facade over an unproven floor.

## What Changes

- One station address on the command line plays through the default output
  device, and reports the station name, codec, bitrate and sample rate the stream
  announced.
- The now-playing title from inside the stream is shown, and replaced when the
  station reports a new one.
- Listening stops when a given duration expires or the stream ends, and closes
  the output first.
- A bad or unreachable address is reported in one sentence and exits with a
  failure status.
- `--wav <path>` writes what was decoded instead of playing it, so a run can be
  checked on a machine with no sound device.
- New capability `playback`.

## Capabilities

**New Capabilities:** `playback`: playing one live station from its address,
with the station's own now-playing text, and ending cleanly.

**Modified Capabilities:** none.

## Impact

- `openspec/specs/playback/spec.md` is the durable behavior once this archives.
- `Cargo.toml` gains `reqwest`, `symphonia` and `cpal`, the three libraries ADR
  0001 already chose. No new decision is taken here, only the first
  implementation of that one.
- `src/` grows the ICY reader, the decoder, the output sinks and the engine;
  `main.rs` becomes the command line.
- `tests/` gains the ICY, decode and stop tests, and one generated 1-second tone
  as `tests/fixtures/tone-1s.mp3` (a sine wave, no recording, no copyright).
- Contract another change can break: the sink boundary and the engine's stop
  rule. Both are recorded in `design.md`, not in the spec.
- CI and Deploy stay empty: still no remote, still local only.

## Routing

0. **Observable behavior.** Yes, the first the product has: a station plays, a
   title appears and changes, a stop is honored, a bad address is refused. The
   `playback` requirement set is new.
1. **Undoable easily.** Yes. One commit, no data, no published contract, no
   remote.
2. **Can a machine prove it correct.** Yes for the risky parts. The ICY framing,
   the rule that metadata never reaches the audio, the decoder's rate and channel
   count, and the stop deadline are all asserted from fixtures, with no network
   and no sound card. That the audio is audible is the human's confirmation, not
   the proof.
3. **Does anything outside depend on it.** Nothing published. The three
   libraries were decided in ADR 0001, which is Accepted, so this change adds
   implementation, not a decision. The new spec becomes the contract later
   changes read.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Out of scope

Playlists, more than one station, any window, AAC, HLS, reconnect, recording as a
feature, tray and media keys. `--wav` exists to make a run checkable, not to be
the recorder.

The manual check uses a station that answers from this machine today. The SomaFM
entries in the test corpus answered 403 here, so nothing in this change depends
on SomaFM.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-09
- Artifact: openspec/changes/play-one-station/specs/playback/spec.md sha256:ecd07faa3e4a501c5493b2caea739d752b21f4e331e829d2cfd5ff3fd3599d29
- Artifact: openspec/changes/play-one-station/proposal.md sha256:7436712354b7078b3d79d0318bcd01c207f299a68d2fa4ee35c84039d2ad110e
- Words: "(none)"
