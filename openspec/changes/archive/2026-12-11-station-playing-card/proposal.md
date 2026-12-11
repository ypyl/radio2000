# The playing card stands out, and every other card recedes (L1)

## Why

On a board of 27 coloured covers, the playing card is marked only by a 2-point
ring in its own ink and, until now, by a `▶` about nine points high in its
top-right corner. The ring is the same near-white as the station names, and the
arrow is too small and too far from the name to find without scanning. Asked to
animate the cover instead, the first attempt moved the motif in a six-second
loop: it cost a full CPU core to redraw and did not stand out either, so it was
dropped before it shipped. What is left is the thing that does read at a glance:
one card at full strength, every other card held back.

## What Changes

- The `▶` / `❚❚` mark in the corner goes, with the empty text slot it left on
  every other card.
- A card that is not the playing one is drawn at 62 per cent, so the board goes
  quiet and the playing card is the only one at full strength.
- The playing card keeps its 2-point ring in its own ink, now raised to three
  points, so the one bright card is also framed.
- A paused station is still the highlighted card, because it is still the station
  the listener is on; its one-line `paused` note says why it is silent.
- A board with nothing playing is even: every card at full strength, as today.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** `station-list`. "Every station is a cover on the board"
now says the playing card is the one card that stands out and that every other
card recedes. It gains two scenarios: the playing card stands out from the board,
and a board with nothing playing is even.

## Impact

- `src/app.rs`: the corner mark goes, the card takes an opacity, and the playing
  card's ring gets wider.
- `DESIGN.md`: the playing card is marked by a ring and by the board receding.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- No animation, no per-frame work, no new state, no dependency, no file format.
  Nothing is added to memory or to the idle CPU.

## Routing

0. **Observable behavior.** Yes: the corner mark disappears, and the playing card
   becomes the only card drawn at full strength. A requirement moves, because the
   window now says which card stands out and what the rest look like.
1. **Undoable easily.** One commit, nothing written, nothing outside the window.
2. **Can a machine prove it correct.** Yes. The runtime reports each card's
   presented opacity, so a frame test can assert the playing card is at 1.0 and
   every other card is lower, that a paused card still stands out, and that a
   board with nothing playing is even. Whether 62 per cent looks right is a
   judgement the human makes on the running window.
3. **Does anything outside depend on it.** Nothing. The cards' geometry, colours,
   covers and names are untouched.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-11
- Artifact: openspec/changes/station-playing-card/specs/station-list/spec.md sha256:b2e737597c87dffa24210447dfc5b7955e037961e3906593dea4fd059241da18
- Artifact: openspec/changes/station-playing-card/proposal.md sha256:f799c8b3c469e863052199d54ac7bd4a30f5485b5a521510fb02bf3a962a3f66
- Words: "(none)"
