# The docs describe the window that exists (L0)

## Why

Three documents still describe the window before the cards and the last two
changes. `DESIGN.md` has a Buttons section with `Pause`/`Play` and
`Previous`/`Next`, puts the accent on "the playing mark" and muted ink on "column
headers"; the window has no buttons, no columns, and the playing card's ring is
its cover's own ink. `CONVENTIONS.md` sends user output "through the CLI or the
status line", and names playlist formats and HLS among the parsers that ship a
fixture; there is no CLI, and neither format is read. `README.md` calls stations
"in a playlist" and the app "a playlist player" three lines after saying playlist
files have left. This repository is followed through its documents rather than
its diffs, so a document that names the wrong shape sends the next change to the
wrong place.

## What Changes

- `DESIGN.md` keeps only the colour roles the window uses, names the cover ink as
  what the card's name and ring wear, and drops the Buttons section and the
  sources that only supported it.
- `CONVENTIONS.md`: a failure reaches the listener through the window; the
  fixtures are ICY metadata and an audio stream; runtime data is the remembered
  station and volume.
- `README.md`: the app carries a list, not a playlist; it is a station player,
  not a playlist player.
- No code changes and no product behavior moves.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The requirements this leaves intact are
`station-list`'s "Every station is a cover on the board" and `playback`'s "The
sound has a volume": the window shows the same cards, rail and ring.

## Impact

- `DESIGN.md`, `CONVENTIONS.md`, `README.md`. No source file, no test, no spec.

## Routing

0. **Observable behavior.** None.
1. **Undoable easily.** One commit, three documents.
2. **Can a machine prove it correct.** Yes: a search for the removed phrases
   (`Previous`, `Pause`/`Play` buttons, "column headers", "through the CLI",
   "playlist player", "playlist's order") returns nothing, and every control the
   documents name exists in the window.
3. **Does anything outside depend on it.** No.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
