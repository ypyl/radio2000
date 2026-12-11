# The volume is written when the gesture ends, not on every pointer move (L0)

## Why

`AppState::set_volume` writes the state file. The volume rail calls it from
`on_drag`, and rune delivers every pointer move of a gesture to that handler, so
one drag rewrites `state.conf` sixty to a hundred and twenty times: each write
creates the file beside it, writes the whole state text and renames it over the
target, on the thread that draws the window.

The value the listener stops on is what has to be kept. The intermediate
positions of a drag are not state, and writing them costs the frame the pointer
is moving in.

## What Changes

- `set_volume` keeps the value in the window and hands it to the audio worker, and
  writes nothing.
- A drag that reaches its end commits the value once, by the new `commit_volume`.
- The rail is unchanged in look, in range and in how it follows the pointer.
  A plain press on the rail still sets the volume, and its release commits it.
- The state file, its shape and what it means between sessions are unchanged.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. `playback`'s "The volume is what the listener
left it at" still holds: the last position the listener chose is the one written
at the end of the gesture.

## Impact

- `src/app.rs`: `set_volume`, the new `commit_volume`, and the rail's drag
  handler, which commits on the up phase only.
- `src/app.rs` tests: the write test drives a real drag with two pointer moves
  and asserts the file is untouched until the release.
- No dependency, no data, no file format, no view.

## Routing

0. **Observable behavior.** None. The same volume is kept; only how often the
   same file is written changes.
1. **Undoable easily.** One commit; the file's meaning is untouched.
2. **Can a machine prove it correct.** Yes: `rune::Runtime` takes pointer events
   and reports the rail's rect, so a test presses the rail, moves it twice, and
   asserts the file does not exist yet and holds the final volume after the
   release. It fails against today's code, which writes on the press.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
