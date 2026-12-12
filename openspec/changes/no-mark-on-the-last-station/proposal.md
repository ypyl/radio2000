# The last station is not marked (L1)

## Why

The station-list spec says the window opens with the station from the last
session highlighted, and its scenario says that station's card is marked. The
window has no selected style: its only mark is the playing card's ring and full
strength, and the board is even while nothing plays. The app has therefore never
kept that promise, and the test only checked the list state, not the card.

The decision is to keep remembering the station and stop promising a mark,
rather than inventing a second mark for a station that is not playing.

## What Changes

- The requirement keeps the memory: the station from the last session is
  selected, and nothing starts by itself.
- It drops the mark: while nothing plays, every card is drawn the same, and the
  remembered station is not drawn differently from the others.
- Its scenario says so, and the frame test proves the board is even after a
  restore.
- Nothing else moves: the requirement's wording about where the station came from
  stays as it is.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:**

- `station-list`: "The window remembers the station" keeps the memory and stops
  promising that the card is marked.

## Impact

- `openspec/specs/station-list/spec.md`: one requirement and one scenario.
- `src/app.rs` test `the_window_opens_on_the_last_station`: it renders the
  restored window and checks every card.
- No source change, and no changelog entry: the window never drew the mark, so no
  listener sees a difference.

## Routing

0. **Observable behavior.** The requirement moves. The app already behaves this
   way, but the spec promises a mark it does not draw, and the promise is what
   this change removes.
1. **Undoable easily.** One commit, no data, no published contract.
2. **Can a machine prove it correct.** Yes: the restored window is rendered in a
   test and every card is asserted at full strength with nothing playing.
3. **Does anything outside depend on it.** No. The contract is the `station-list`
   spec in this repository.

Level **L1**, `x-level: L1`, one gate: the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-12
- Artifact: openspec/changes/no-mark-on-the-last-station/specs/station-list/spec.md sha256:ffbdcd10e973958ea0d94aac3bc5718700956303e6bca41e9479c435265e81bd
- Artifact: openspec/changes/no-mark-on-the-last-station/proposal.md sha256:7462160e00b963e92cc6eb95be23238faf5cef841cf104def4d389392e5cd146
- Words: "(none)"
