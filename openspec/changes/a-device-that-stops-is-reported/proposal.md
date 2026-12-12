# A sound device that stops is reported (L1)

## Why

Writing to the sound device waits for the device to drain its queue with no
limit and no way to give up. When the device stops calling back — the headphones
are unplugged, the audio stream is reported lost — the queue stays full, the wait
runs forever, and the listen never returns. No failure reaches the window, the
card keeps saying the station is playing in silence, and each further station
leaves another thread stuck on the dead device.

## What Changes

- A write that waits too long for the device is an error instead of an endless
  wait.
- The play loop then ends as it does for a stream that dropped, so the station is
  retried under the existing reconnect rules and the card says so.
- The wait's ceiling is one named value, so the limit has a single place to
  change.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:**

- `playback`: a device that stops taking audio is a failure with a retry, not a
  silent hang.

## Impact

- `src/sink.rs`: the bounded wait and the error it returns.
- `src/sink.rs` tests: a full queue with nobody draining it fails the write.
- `openspec/specs/playback/spec.md`: one requirement with one scenario.
- `CHANGELOG.md`: one entry under `## Unreleased`.

## Routing

0. **Observable behavior.** Yes. Today the station appears to play forever with
   no sound and no message; afterwards the failure surfaces and the station is
   retried, so the playback capability moves.
1. **Undoable easily.** One commit, no data, no published contract.
2. **Can a machine prove it correct.** Yes: a unit test fills the queue with
   nobody draining it and checks that the write returns an error after its
   limit, and the retry tests cover what happens next.
3. **Does anything outside depend on it.** No. The contract is the `playback`
   spec in this repository.

Level **L1**, `x-level: L1`, one gate: the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-12
- Artifact: openspec/changes/a-device-that-stops-is-reported/specs/playback/spec.md sha256:304cfd3b77a594b35b7582e5a4e431552efc389ba92627c0b8d99b24855b7527
- Artifact: openspec/changes/a-device-that-stops-is-reported/proposal.md sha256:5de35f4a742bd97f09ae2ce7ed6d2afe2ac7e1922b12a151efab2a64f60d61a8
- Words: "(none)"
