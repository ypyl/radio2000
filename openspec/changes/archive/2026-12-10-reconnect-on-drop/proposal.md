# A dropped stream starts itself again (L1)

## Why

The window plays until the stream stops, and then it is over. A real station
drops during a session: the socket closes, the playlist changes, the server
restarts. Today that leaves an idle window with no mark, no line and no way back
except selecting the station again. `README.md` lists reconnect as M2, and
`REPO-FACTS.md` records that stations drop at random.

## What Changes

- A station that was playing and then dropped is started again after one second,
  then two, four, eight and sixteen, and after five failed attempts the app
  gives up and says why in one sentence.
- A station that fails its first connection is reported at once, as it is today:
  the wait is for a stream that was playing, not for a mistyped address.
- The window says `reconnecting in 4s (attempt 3)` in the status line while a
  retry waits, and the format line comes back when the station plays again.
- The listening time keeps counting across a reconnect instead of restarting.

## Capabilities

**New Capabilities:** none. Reconnecting is part of playing a station, which
`playback` owns.

**Modified Capabilities:** `playback`, with three added requirements: a dropped
stream is started again, a station that never plays is not retried, and the
window shows a reconnect. No existing requirement changes.

## Impact

- A retry policy and a driver that can be tested with no network, in
  `src/retry.rs`.
- The audio worker wraps its connect-and-play in that driver and reports the
  waits, in `src/player.rs`. The window draws the message and keeps the elapsed
  time across a reconnect, in `src/app.rs`.
- Scenario tests in the module beside the policy and in the window's own tests.
- `README.md` and the changelog.

## Routing

0. **Observable behavior.** Yes: a station that drops plays again without the
   listener, and the window says what is happening. `playback`'s requirement set
   grows by three.
1. **Undoable easily.** One commit. No stored data and no published contract.
2. **Can a machine prove it correct.** Yes. The wait policy and the retry
   decision are tested with injected attempts, waits and a stop flag, so the
   tests need neither a socket nor a clock; the window's message is tested
   through the events it receives.
3. **Does anything outside depend on it.** `playback` is the contract. No
   dependency, no store, no service, so no ADR.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/reconnect-on-drop/specs/playback/spec.md sha256:13f2607a454f4b02a8fe24cca88171ad92ee562bbf76ebc155185b4b13c7d94e
- Artifact: openspec/changes/reconnect-on-drop/proposal.md sha256:25c8576efbf9bcd4a63345f2e7a523fb7e80361c2394e111da17539dbbd61ac5
- Words: "(none)"
