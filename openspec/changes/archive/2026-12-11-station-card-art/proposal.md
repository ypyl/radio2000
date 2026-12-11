# Each card is the station's own cover, and the name is all it says (L1)

## Why

The board is 27 identical white rectangles. A card carries its station's name, a
style line, and, while that station plays, the track title, `MP3 | 128 kbps |
44100 Hz | stereo | 00:01:05`, and a reconnect or failure sentence. At 92 points
tall and about 180 wide, that is four lines of 12-point text in a box the size of
a business card: the reader scans a table, not a set of stations, and the line
that is meant to identify the station (its name) competes with three lines that
only repeat what the stream just said.

A station is a place with a sound. This change gives each of the 27 stations the
app was built with its own abstract cover, drawn from what that station actually
plays, and leaves the name alone on top of it. The look of a card then says which
station it is before the reader reads anything, which is what a cover is for.

## What Changes

- Every card is a small abstract cover: a two-colour wash with a quiet geometric
  motif, composed so the middle of the card stays calm.
- The 27 stations the app has been tested with get a hand-picked cover each:
  colour, motif, placement and ink. Every one is written down in `design.md`
  beside the reason it looks that way.
- A station outside that set still gets a card: its cover is derived from its
  address, so any playlist shows a board of covers and never a grey box.
- The name is the only text, centred on the cover, at most two lines.
- The playing card is marked with a ring and a mark in the top-right corner; a
  paused station shows the pause mark. A station that is paused, being retried,
  or that failed keeps one short line under its name. Everything else is gone
  from the card: the style line, the track title, the format line, the listening
  time.
- The window stops collecting what only the card showed: the per-second clock
  and the format facts. The command line still prints the station's title and
  format while it listens, exactly as it does today.
- The state file, the playlist format, the volume rail, the playback path and the
  station-list behaviour all stay as they are. No dependency is added; the covers
  are drawn in code, on the CPU path.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:**

- `station-list`: "The stations are cards on a board" becomes "Every station is a
  cover on the board" and now says what a card carries — the name over a cover of
  its own. "A card shows the station's style" is removed, because the cover
  carries the station's character instead. Two requirements are added: a card's
  name stays readable, and a card says what is happening to its station.
- `playback`: "The window shows the playing station's format" and "The listening
  time counts up while a station plays" are removed, and the pause requirement is
  restated as "The sound can be paused and resumed at live" without the clause
  that named the listening time. "The window shows a reconnect" loses the clause
  that named the format line. "The now-playing line follows the stream" is scoped
  to the command line, which is where it stays.

## Impact

- `src/scene.rs`, a new module: the 27 covers, the lookup by station, the
  fallback, and the drawing.
- `src/app.rs`: the card is a cover with a centred name, a corner mark and one
  status line; the clock and format state go.
- `src/player.rs`, `src/status.rs`: the per-second tick and the assembled
  "format | time" line go, since only the card used them.
- `src/lib.rs`: the new module.
- `DESIGN.md`: the card section describes the cover, the name and the states.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- Tests: the cover table, the contrast floor, the fallback, the frame, the status
  line, and the tests whose requirement is removed.

## Routing

0. **Observable behavior.** Yes. A card shows a cover and a name instead of four
   lines of facts, the playing mark moves, and two requirements leave the product
   (`station-list`'s style line, `playback`'s window format and listening time).
   A requirement moves, so this is not the `skip_specs` L1.
1. **Undoable easily.** One commit. Nothing is written to disk and nothing leaves
   the window, so a revert leaves no trace.
2. **Can a machine prove it correct.** Partly, and the part it cannot prove is
   the reason the human reads the spec. A machine can prove that every known
   station resolves to a cover, that no two known covers are the same, that every
   name clears a 4.5:1 contrast floor against its own cover, that an unknown
   station still gets one, and that the window draws the card, its name and its
   status line. Whether the covers look like the stations is a human judgement:
   the art was researched and shown before the gate, and the cover table is in
   `design.md`.
3. **Does anything outside depend on it.** Nothing. The covers are code inside
   the one window; no schema, API, permission or file format changes. The state
   file keeps its shape, because the style and title tracking stay.

Level **L1**, `x-level: L1`, one gate on the two delta specs.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-11
- Artifact: openspec/changes/station-card-art/specs/playback/spec.md sha256:e3ecb9b34c619e1848cb5403d49ad51bbe8c8abbebdbe82151e44d756d8133f5
- Artifact: openspec/changes/station-card-art/specs/station-list/spec.md sha256:67f20a931eddcbefa6568955c03abd0c763454381fb49773e4d508b040fcf145
- Artifact: openspec/changes/station-card-art/proposal.md sha256:9420a4ad54dff524fe1bd0f8b700269408da243b955506af82700bf09238845b
- Words: "(none)"
