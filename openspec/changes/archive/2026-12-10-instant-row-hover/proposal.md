# Rows lose the hover trail (L0)

## Why

Sweeping the pointer down the station list leaves several rows tinted at once.
Each row animates its hover colour in and out, and the exit curve is long enough
that a fast pointer is already three rows further down while the first two are
still fading. It reads as if the selection moved with the mouse.

The table takes its hover curves from the kit (`k.motion.hover`, a spring pair),
and the kit's default is an eased exit. rune-kit has no switch to turn the row
hover off: the row's hover fill is painted inside the table's own row renderer,
and the `Table::row` handler that could have overridden it is not called.

## What Changes

- The kit the window builds carries instant hover curves, so a row tints and
  clears in the same frame the pointer enters or leaves it.
- The row under the pointer still tints. What is gone is the trail of rows behind
  it, and the buttons lose their hover fade by the same setting.
- No layout, no colour, no behavior beyond that transition.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No requirement describes the hover transition;
the requirement this leaves intact is `station-list`'s "One station is selected,
and selecting it plays it", which the instant curves do not touch.

## Impact

- `src/app.rs`, two lines.
- The changelog.

## Routing

0. **Observable behavior.** None that a requirement names: the same rows, the
   same tint on the row under the pointer, the same selection. The transition
   between them stops taking time.
1. **Undoable easily.** One commit, two lines.
2. **Can a machine prove it correct.** The frame tests still render and read the
   window; the transition itself is a moving pointer, which is the listener's
   eyes. The setting is a value in the kit, not a new mechanism.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
