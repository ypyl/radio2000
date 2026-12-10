# Remember the volume too (L1)

## Why

The station and the sort survive a restart; the volume does not. The listener
turns the slider down once per launch, and a daily driver should not ask twice.
ADR 0004 already describes the state file as a place that grows keys, so the
volume is a fourth line in a file that is already read and written on every
change.

## What Changes

- A `volume` key in the state file, from `0` to `100`, written whenever the
  slider moves.
- The window opens at that volume, on the slider and in the output.
- A file that carries a volume outside that range, or something that is not a
  number, opens at full and is replaced the next time the slider moves.
- Nothing else is remembered, and nothing else about the file changes.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** `playback`, with one added requirement: the volume is
what the listener left it at. The existing "the volume is kept for the next
station" is unchanged.

## Impact

- `src/store.rs`: the field, the key, and the tolerant read.
- `src/app.rs`: restore it on startup and write it when the slider moves.
- Scenario tests beside the store and in the window's tests, and a changelog
  entry.

## Routing

0. **Observable behavior.** Yes: a launch opens at the volume you chose.
   `playback` gains one requirement.
1. **Undoable easily.** One commit; the key is ignored by an older build and the
   default is full.
2. **Can a machine prove it correct.** Yes. A round trip through a file under
   `.tmp/`, a nonsense value, and a restored window whose slider and worker both
   carry the saved number.
3. **Does anything outside depend on it.** The file format is the one ADR 0004
   decided, and this adds a key to it, which that ADR already anticipates. No new
   store, no dependency, no contract change.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/remember-the-volume/specs/playback/spec.md sha256:cbdad75cccb84ae97ff379b886e6e1482e27fac0edf8e74c729b40ac209b8c25
- Artifact: openspec/changes/remember-the-volume/proposal.md sha256:d29ed4271acb8edea002ee3f40a8948eaedce067a6c553fe59a55d79d5e2c638
- Words: "(none)"
