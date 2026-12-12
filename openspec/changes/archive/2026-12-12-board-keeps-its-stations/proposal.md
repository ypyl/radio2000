# The board keeps its stations (L1)

## Why

The window opens at a size where all 27 cards fit, and nothing stops the
listener from making it shorter than that. The board is not scrollable, so the
last rows stay laid out below the window and cannot be pressed. The station-list
spec says the window shows each station as a card; at a smaller size it does not.

## What Changes

- The window opens at a size that shows every station the app carries, even when
  the carried list grows.
- The window cannot be made smaller than the size at which the last card is on
  screen.
- The floor follows the number of stations, so a longer list opens tall enough
  and keeps the same guarantee.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:**

- `station-list`: the board is whole at every window size the app allows, not
  only at the size it opens with.

## Impact

- `src/app.rs`: the opening size and the window's minimum.
- `openspec/specs/station-list/spec.md`: one requirement with one scenario.
- `tests` and the app's own tests: the rendered board at the floor.
- `CHANGELOG.md`: one entry under `## Unreleased`.

## Routing

0. **Observable behavior.** Yes. Today, dragging the window shorter hides the
   last rows with no way to reach them. Afterwards every station's card is on
   screen at every size the window allows, so the station-list capability moves.
1. **Undoable easily.** One commit, no listener data, no published contract.
2. **Can a machine prove it correct.** Yes. A test reads the opening size and the
   floor the app hands the window, and renders the board at the floor to check
   the last card ends inside the frame. It fails if the floor stops following the
   station count or if a card leaves the frame.
3. **Does anything outside the change depend on it.** No. The contract is the
   `station-list` spec in this repository.

Level **L1**, `x-level: L1`, one gate: the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-12
- Artifact: openspec/changes/board-keeps-its-stations/specs/station-list/spec.md sha256:45bdb8280b352b1d47861c8df59bfecd68c973462a4f548bb850a979d87cbf62
- Artifact: openspec/changes/board-keeps-its-stations/proposal.md sha256:d0e7d04f087dd1a1ae70f9eceb66ae15f6c139d94fefc43f77f56c6d5ce4b6bd
- Words: "(none)"
