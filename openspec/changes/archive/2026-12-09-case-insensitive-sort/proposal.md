# Names sort the way a reader expects (L0)

## Why

Sorting by Station used byte order, so uppercase names came first regardless of
their letters: `BAGeL Radio` sat before `Boot Liquor`, and `Chillits` after
`CINEMIX`. A listener looking for a station by name reads that as broken sort.

## What Changes

- Station and address sorts compare case-insensitively.
- One test pins the mixed-case order.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The requirement this restores is
`station-list`'s "The list sorts by a column".

## Routing

0. **Observable behavior.** None moves; the order is still by the chosen column,
   ascending or descending, only compared the way a reader compares names.
1. **Undoable easily.** One commit.
2. **Can a machine prove it correct.** Yes: a test asserts the mixed-case order.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
