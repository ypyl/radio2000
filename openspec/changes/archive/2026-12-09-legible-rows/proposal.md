# The rows are legible and the highlight follows the station (L0)

## Why

Two defects in `station-list`, both seen in the running window:

- Station names were drawn with an unset ink, so they came out light grey on the
  white background: about 1.7:1 contrast, below the 4.5:1 a reader needs. The
  address column is muted on purpose; the name is not.
- The table keeps its own highlight, and Next and Previous moved the playing
  station without moving it. The window then showed the old row selected and
  another row playing: two different answers to "which station is this".

## What Changes

- The station cell's text takes the theme's ink, so it is black on light and
  near-white on dark.
- Starting a station also selects its row in the table, so the highlight and the
  playing mark name the same station after Next, Previous, or a sort.
- One test fails if the highlight and the playing station drift apart again.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The requirements this restores are
`station-list`'s "The window lists the stations of a playlist" and "One station is
selected, and selecting it plays it".

## Routing

0. **Observable behavior.** None moves. The list, its order, its selection rules
   and its mark are unchanged; the rendering was unreadable and the highlight
   lagged.
1. **Undoable easily.** One commit.
2. **Can a machine prove it correct.** Yes: the highlight test compares the
   table's selected id with the playing entry, and a headless render measures the
   text's contrast against its background (15.1:1 after, 1.7:1 before).
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
