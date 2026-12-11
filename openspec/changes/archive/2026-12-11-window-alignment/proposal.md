# The volume rail runs down the right edge, and every card is the same width (L0)

## Why

Two things in the window do not line up with the board they sit beside.

The volume rail is a short stub on the left, 220 points tall in a window 600 points
tall or more, so most of the column is empty and the pointer has to find a small
target in a large field. The board is what the window is for; the rail is a
control for it, and it belongs at the edge the reader's eye is not using.

The last line of the board carries cards wider than every other line. The line
pads itself with empty slots so its cards keep the width of a full line, but a
card's own padding and border count towards the space the line hands out and an
empty slot's do not. Two cards and three empty slots therefore split the line
into five unequal parts, and the two cards take the larger ones. In the reference
window (seven stations, three lines) the first two lines draw cards 171 points
wide and the third draws 181.

## What Changes

- The rail is the last thing in the window's row, so it sits on the right.
- The rail is as tall as the window's inner height, less its level underneath, so
  the whole left column is the target instead of a stub in the middle of it. The
  level is a fraction of the rail rather than a fixed number of points, because
  the rail's height is no longer a constant.
- The board is a five-column grid instead of five grown rows. A cell is a fifth
  of the line whatever fills it, so the last line's cards are the width of every
  other line's, and the empty-slot padding goes away with the rows it propped up.
- The card, its hover and its press states, the colours, the gaps between cards,
  the rail's colours and its drag are untouched.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No requirement describes where the rail sits, how
tall it is, or how wide a card is. The requirements this leaves intact are
`station-list`'s "The stations are cards on a board" — the same cards, in the
playlist's order, left to right and then down — and `playback`'s "The volume is
what the listener left it at", which the rail still shows and still sets.

## Impact

- `src/app.rs`: `board`, `volume_rail`, `view`, and two frame tests.
- `DESIGN.md`: the volume section says "on the left" today.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- No dependency, no data, no file format, no playback path.

## Routing

0. **Observable behavior.** None that a requirement names. The same cards in the
   same order, the same volume, the same drag. What moves is which edge of the
   window the rail is drawn on and how wide two cards are, and no requirement
   states either.
1. **Undoable easily.** One commit; nothing is written anywhere, so nothing
   outlives the revert.
2. **Can a machine prove it correct.** Yes. `Runtime::presented(key)` returns the
   drawn rect of a keyed element, so a test can assert that all seven cards of a
   seven-station playlist have one width, and that the rail's rect reaches the
   window's right edge and the height of its inner area. Both tests fail against
   today's code.
3. **Does anything outside depend on it.** Nothing. The layout is inside the one
   window.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
