# Stop the sound, and make it quieter (L1)

## Why

The window has Previous and Next and nothing else. A listener who wants to stop
the sound has to close the app, and there is no way to turn it down: the output
plays at full volume and the only control is the system mixer. A radio player
without pause and without a volume is not a daily driver.

Pause is not the same thing as it is for a file: a live stream cannot be resumed
where it stopped. What the listener wants is silence now and the station again
when they come back, at whatever the station is playing then.

## What Changes

- A Pause button beside Previous and Next. Pausing stops the output and the
  listening time; playing again resumes at live, not at the moment it stopped.
- The station is still read while paused, so a pause does not drop the
  connection and does not wait for a reconnect.
- A volume slider, from silent to full, applied in the output device's callback.
  The choice is kept when another station starts, and is not kept between
  sessions.
- Starting another station while paused starts it playing, as it does today.

## Capabilities

**New Capabilities:** none. Both are part of playing a station, which `playback`
owns.

**Modified Capabilities:** `playback`, with two added requirements: the sound can
be paused and played again, and the sound has a volume.

## Impact

- The play loop takes a pause flag and drains the output while it is set, in
  `src/engine.rs`. The output sink applies the volume and can be emptied, in
  `src/sink.rs`.
- The audio worker owns the pause flag and the volume for the current listen, in
  `src/player.rs`.
- The window keeps the two controls and draws them, in `src/app.rs`.
- Scenario tests in the module beside the engine and in the window's own tests.
- The README and the changelog.

## Routing

0. **Observable behavior.** Yes: the sound stops and starts on demand, and its
   loudness follows a slider. `playback` gains two requirements.
1. **Undoable easily.** One commit. No stored data and no published contract.
2. **Can a machine prove it correct.** Yes. The play loop is driven with a
   reader that counts bytes and a sink that counts samples, so a pause is proven
   to stop the samples and keep the reader going; the volume is a pure function
   with tests.
3. **Does anything outside depend on it.** Nothing. No dependency, no store, no
   new contract.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/pause-and-volume/specs/playback/spec.md sha256:52a7aabb7fd46f45a83501f4b366462a9ca49162ce603a7353998d2a219852b8
- Artifact: openspec/changes/pause-and-volume/proposal.md sha256:6a49477d9d11d92959b56ac8e96fe736b9e696ee177dd8a640ef6d623b56cec9
- Words: "(none)"
