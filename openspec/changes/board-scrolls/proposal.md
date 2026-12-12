# The board keeps one card size and scrolls (L1)

## Why

The board's cards stretch with the window. The grid is five columns of equal
share, so a wider window draws wider cards, and the rows share the window's
spare height, so a taller window opens a gap between one line and the next that
is much bigger than the 8 points the gap asks for. At a maximised window the
cards are stretched wide and the lines are pushed far apart with nothing to show
in the space.

The window also grows with the playlist. It opens tall enough for six lines of
cards and refuses to be made shorter, so the height follows the number of
stations rather than the work. A longer list asks for a taller window even though
the listener can only look at one screenful at a time.

## What Changes

- Every card has one fixed width and one fixed height, whatever the size of the
  window, and the gap between cards is the same everywhere.
- The board holds as many cards on a line as the window's width allows, and
  wraps the rest onto the next line at their own size.
- The window opens at its own size whatever the length of the playlist, and has
  a fixed floor rather than one computed from the number of stations.
- When the cards do not fit the window, the board scrolls vertically and shows
  the window's scroll bar. Cards are never laid out under the window edge where
  they cannot be reached.
- The `## Unreleased` changelog entry that promised the window keeps every
  station on screen is replaced: that behavior is withdrawn before it ships.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `station-list`: the requirement "The window never hides a station" is removed,
  and two requirements take its place: every card keeps one size, and the board
  scrolls when it does not fit.

## Impact

- `src/app.rs`: the card size, the board, the window's opening size and floor,
  and the frame tests that read them.
- `openspec/specs/station-list/spec.md`: one requirement removed, two added.
- `DESIGN.md`: the board's rules say five to a line and cards filling the width.
- `README.md`: "five to a line" and the comparison table.
- `CHANGELOG.md`: the unreleased entry about the window's size is replaced.
- No dependency, no data, no file format, no playback path.

## Routing

0. **Observable behavior.** Yes. The `station-list` requirement "The window never
   hides a station" moves: today the window opens tall enough for every card and
   cannot be made shorter; afterwards it opens at its own size, cards keep one
   size, and a short window scrolls to the rest. A listener can see all three.
1. **Undoable easily.** One commit, nothing written anywhere, no published
   contract.
2. **Can a machine prove it correct.** Yes. A frame test reads the drawn rect of
   every card at two window widths and fails unless all have one width and one
   height; a second renders a long playlist in a short window and fails unless
   the board's scroll range is positive and a wheel brings the last card into
   the frame. Both fail against today's layout, and the size test replaces the
   current one, which passes on stretched cards.
3. **Does anything outside the change depend on it.** No. The contract is
   `station-list`, in this repository.

Level **L1**, `x-level: L1`, one gate: the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-12
- Artifact: openspec/changes/board-scrolls/specs/station-list/spec.md sha256:310c26bd00b3c05649d340c7faedc210444b28d565efa250748bb404f19c424f
- Artifact: openspec/changes/board-scrolls/proposal.md sha256:4f702d5a43033d5a8f9e378919a65e56ba7a42d9282948e9045f15faf769cda5
- Words: "(none)"
