# Design

The window's visual language. `src/app.rs` holds `chrome()`, which is where every
colour and the kit come from; this file says why they are those.

## Roles

| Role | Value | Used for |
|---|---|---|
| Window background | `tok::theme` `bg` (`#F0F1F4` light) | The whole window |
| Muted ink | `text_secondary` | The volume number under the rail |
| Hover | `hover` (7% ink) | A card under the pointer |
| Press | `press` (12% ink) | A card being pressed |
| Accent | the kit's accent blue | The volume level: the one colour that means "interactive" |

A card's name and its playing ring wear the cover's own ink, not a role above:
they have to clear the contrast floor against that cover, which the window
colours cannot promise.

## The board

- Every station is a card in the list's order.
- A card is one size: its width and height do not follow the window, and the gap
  between two cards is the same in both directions. A line holds as many cards as
  fit across the board, and the next card starts a new line at its own size.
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
  the reconnect message, or the failure sentence. The style and the now-playing
  title are not written on a card.
- The name is 13 points, weight 600, at most two lines, in the cover's ink. The
  ink is part of the cover, chosen so the name clears 4.5:1 against every colour
  the cover can put behind it.
- The board scrolls when the cards do not fit the window, and the window shows
  its scroll bar. A wide window leaves a margin to the right of the last card on
  a line and a tall one leaves one below the last line; it never stretches or
  spaces out the cards. The window opens at one size whatever the playlist holds.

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
- Material sliders: the inactive track is neutral and only the passed part takes
  the emphasis colour.
