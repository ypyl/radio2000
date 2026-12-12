# Design

## Context

See `proposal.md` for why. The board today is a grid of five equal-share columns
inside a window whose minimum height is computed from the number of stations.
The grid's implicit rows share the window's spare height, which is where the
large vertical gaps come from, and the columns share its width, which is where
the wide cards come from. The window has no scroll viewport.

The framework offers a vertical scroll viewport (`El::scroll`) that draws the
platform's own scroll bar and reports its scroll range to a test
(`Runtime::scroll_max_f64`), so the board does not need a hand-built bar.

## Goals / Non-Goals

**Goals:**

- One card size, one gap, whatever the window does.
- A window that opens at its own size and a board that scrolls inside it.
- Tests that fail on the stretched layout and pass on the fixed one.

**Non-Goals:**

- Changing a card's cover, name, states, or the volume rail.
- Horizontal scrolling, a custom scroll bar, or a fixed number of columns.

## Decisions

- **A card is 176 by 92 points.** 92 is the height a card already draws at, and
  176 is the width five cards had in the window the app opens with. Keeping that
  width leaves the opening window's board looking as it does apart from the even
  gaps.
- **The board is a wrapping row of fixed-size cards, not a column grid.** A grid
  needs a column count and gives every cell the same share; a wrapping row lets
  the window's width decide how many cards fit and keeps each one at its size.
  The alternative, a five-column grid of fixed tracks, wastes the width of a
  wider window and still needs the count.
- **The board sits in the framework's vertical scroll viewport, keyed so a test
  can read it.** The viewport draws the system scroll bar, follows the system's
  show/hide preference, and gets the wheel, trackpad and accessibility behavior
  for free. A hand-built bar would be a second control to keep in `DESIGN.md`.
- **The window opens at 1000 by 620 and may be made as small as 420 by 320.** The
  opening size no longer follows the station count. The floor is a fixed size
  that still shows a usable piece of the board and the volume rail; everything
  past it scrolls.
- **Spare space sits after the last card and after the last line.** Cards start
  at the board's top-left, so a wide window leaves a margin on the right and a
  tall one leaves a margin below, instead of spreading the cards apart.

## Risks / Trade-offs

- A window wider than a whole number of cards leaves a strip of empty board on
  the right → accepted; centring the line would move cards as the window resizes.
- With the system set to overlay scroll bars, the bar covers a few points of the
  last card in a line while it shows → accepted; the platform setting owns it.
- A card 176 points wide shows a two-line name; the longest station names already
  wrap within that width at the opening size → no change.

## Migration Plan

None. No stored state, no file, no published contract changes.
