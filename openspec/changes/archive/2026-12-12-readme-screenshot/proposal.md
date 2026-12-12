# The README shows the app and lists its stations (L0)

## Why

The front page of a visual app has no picture of it. The only image it points at is
a screenshot of foobar2000, the program this replaces, so a visitor sees the old
workflow and not the new one.

The 27 stations the app carries are also invisible: a reader learns that the list
exists but not what is on it. And the thing that makes the list worth having, that
these stations play music without commercial breaks, is not said anywhere.

## What Changes

- `docs/screenshot.png`: the running release with the board on screen, `Groove
  Salad` playing and its track in the window title.
- The README shows that image under the introduction.
- A **Stations** section lists all 27 stations in board order, in a three-column
  table, and says every one plays music without commercial breaks.
- The section names `src/stations.rs` as the list and notes that a station added
  there needs a cover beside it.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No behavior changes. The requirement the prose
leaves intact is `station-list`'s "The window opens on a station list the app
carries".

## Impact

- `README.md` and `docs/screenshot.png`.
- No code, workflow, dependency or runtime data.

## Routing

0. **Observable behavior.** None.
1. **Undoable easily.** One commit, one document and one image.
2. **Can a machine prove it correct.** The station list is read against
   `src/stations.rs` and `cargo test` holds that list at 27 entries with a cover
   each. The image is the running binary; whether it flatters the app is a human
   judgement.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
