# Design

The window's visual language. `src/app.rs` holds `chrome()`, which is where every
colour and the kit come from; this file says why they are those.

## Roles

| Role | Value | Used for |
|---|---|---|
| Window background | `tok::theme` `bg` (`#F0F1F4` light) | The whole window, and the list's surface |
| Control surface | `card` (white) | Standard buttons |
| Hairline | `card_border` (10% ink) | Standard buttons |
| Ink | `text` | Labels and station names |
| Muted ink | `text_muted` | Column headers, styles, addresses that are gone |
| Hover | `hover` (7% ink) | Any control under the pointer |
| Press | `press` (12% ink) | A control being pressed, and a selected row |
| Accent | the kit's accent blue | The one primary action, and the playing mark |

## Buttons

Two kinds, no others:

- **Primary**: the accent fill with white ink. Exactly one per screen, and it is
  the action the window exists for: `Pause` / `Play`.
- **Standard**: the control surface, a hairline border, ink text. Everything
  else: `Previous`, `Next`.

Both are 32 px tall, 6 px radius, 14 px of side padding, and carry a hover
overlay and a press overlay. Neither is ever a flat grey slab with no state: a
control that does not answer the pointer does not look like a control.

The label is the action, not the state: the button says `Pause` while the station
plays and `Play` while it is paused.

## The board

- Every station is a card, five to a line, in the playlist's order.
- A card is a cover, not a panel: a two-colour wash, one geometric motif at an
  edge, and the station's name centred on it. The middle of the card belongs to
  the name; the art stays at the edges and in the corners.
- The cover belongs to the station, not to its state. The 27 stations the app has
  been tested with have a hand-picked cover each, and a station outside that set
  gets one derived from its address, so a card is never a grey box. Covers are
  drawn in code from a table in `src/scene.rs`, not loaded as images.
- The playing card is the one card that stands out: it alone keeps its full
  strength, it carries a 3-point ring in its own ink, and every other card is
  drawn at 70 per cent. A board with nothing playing is even, and a paused station
  keeps the highlight because it is still the station the listener is on.
- The card carries one short line only when something is happening to it: `paused`,
  the reconnect message, or the failure sentence. The style, the now-playing
  title, the format line and the listening time are not written on a card.
- The name is 13 points, weight 600, at most two lines, in the cover's ink. The
  ink is part of the cover, chosen so the name clears 4.5:1 against every colour
  the cover can put behind it.
- Cards fill the window's width evenly, so the last line has the same card widths
  as the first. The board is a five-column grid: a cell is a fifth of the line
  whatever fills it, and a short last line leaves its cells empty rather than
  handing their width to the cards that are there.

## The volume

A vertical rail down the right edge of the window, as tall as the window's inner
height, with its level under it. The board is what the window is for and it takes
the room; the rail is one control beside it, where the eye is not reading. The
track is neutral, the part that is set is the accent, and the whole rail is the
target: click it or drag it. It is the only control in the window that is not a
card. The number is a position, not a share of the loudness: the rail spans 0.0009
at its first step to half amplitude at the top, divided by the square of the
position, so the quiet end is where a listener can use it at night and full
amplitude is out of reach.

## Rules

1. A cover's colours belong to its station, not to a state. The interface accent
   is the one colour that means "interactive": the level on the rail. The playing
   card is marked by its ring and by the rest of the board receding, never by a
   colour of its own.
2. Colour never carries a state on its own. A playing card keeps full strength and
   a ring; a paused card has a sentence; a failed card has a sentence.
3. States are instant on cards, so nothing trails the pointer.
4. A new surface or state colour comes from `chrome()` and is written into this
   file. Cover colours come from the cover table and are checked against the
   contrast floor, not against this list. Two controls disagreeing is a bug in
   this file, not in a widget.

## Sources

- [Color in Windows](https://learn.microsoft.com/en-us/windows/apps/design/style/color):
  accent used sparingly, for state and emphasis; colour is not the only
  differentiator (checked 2026-12-10).
- [Buttons](https://learn.microsoft.com/en-us/windows/apps/design/controls/buttons):
  one or two actions at a time, short verb labels, clear purpose and state
  (checked 2026-12-10).
- [Fluent 2](https://fluent2.microsoft.design/), the current Microsoft design
  system. Fluent 2's list views use a neutral selected surface with an accent
  indicator.
- Material sliders: the inactive track is neutral and only the passed part takes
  the emphasis colour.
