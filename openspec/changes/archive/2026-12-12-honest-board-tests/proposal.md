# The board tests say what they check (L0)

## Why

Two assertions in `src/app.rs` ask whether an element keyed `mark-0` or `mark-1`
is present. Nothing in the program ever creates a key beginning `mark-`, so both
assertions are always true and would stay true if the card lost every mark it
has. They read as coverage of "the playing card carries a ring" and prove
nothing.

## What Changes

- The two assertions that check a nonexistent element are removed.
- The opacity assertions they sit beside stay: they are what proves the board
  recedes, and they fail when it stops.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No behavior changes; the tests stop claiming
what they do not check.

## Impact

- `src/app.rs`: two assertions in two tests.

## Routing

0. **Observable behavior.** None.
1. **Undoable easily.** One commit, no data.
2. **Can a machine prove it correct.** Yes: the same tests keep their opacity
   assertions, which fail when the board stops receding; the deleted lines could
   never fail at all.
3. **Does anything outside depend on it.** No.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
