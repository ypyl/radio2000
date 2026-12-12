# A station that never plays is reported at once (L0)

## Why

`retry::reconnect` reports a first attempt at once only when that attempt is
`Refused`. The player builds `Refused` only when opening the stream fails, and
returns `Dropped` for every failure from the play loop. So a stream that opens
but cannot be decoded, or a sound device that will not open, is treated as a
drop: six attempts and 31 seconds of "reconnecting" before the card gives the
real reason. The playback spec has promised since `reconnect-on-drop` that a
station that never plays is not retried.

## What Changes

- An attempt that ends before any audio reached the sink is a refusal, whichever
  layer reported it.
- That half-minute of retrying becomes one sentence, shown at once.
- A stream that did play and then dropped is still retried exactly as it is today.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The change restores "A station that never plays
is not retried" in `playback`; no requirement moves.

## Impact

- `src/player.rs`: the attempt's result is classified with whether audio started.
- `src/player.rs` tests: one case for a listen that never played.
- `CHANGELOG.md`: one entry under `## Unreleased`.

## Routing

0. **Observable behavior.** None moves. The defect makes the app do what the
   `playback` requirement "A station that never plays is not retried" already
   promises.
1. **Undoable easily.** One commit, no data, no published contract.
2. **Can a machine prove it correct.** Yes: a unit test in `player` shows that an
   error before the first audio is a refusal, and `retry` already proves that a
   first refusal is reported without waiting.
3. **Does anything outside depend on it.** No.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
