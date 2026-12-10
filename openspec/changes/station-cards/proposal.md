# The stations are cards, and the card is the transport (L1)

## Why

The window is a table because it started as a copy of foobar2000's playlist. But
this app has a fixed set of stations that the listener chose once: twenty-seven,
no scanning, no search, no thousands of rows. A table with column headers,
sorting and Previous/Next is a machine for navigating a large collection. Here it
adds chrome around a short list and puts the important part (what is playing)
in a status bar far from the station it describes.

## What Changes

- **Cards, five to a line, in playlist order.** Each card carries the station's
  name and style. The card of the station that is playing also carries the
  now-playing title and the line the status bar used to show: codec, bitrate,
  sample rate, channel layout and the listening time.
- **The card is the transport.** Pressing a card plays that station. Pressing the
  card of the playing station pauses it, and pressing it again plays at live.
  There is no Previous, no Next, no Pause button, no Play button.
- **The volume is a vertical rail on the left.** Drag it or click it; the level
  reads under it. It is the only control in the window that is not a card.
- **The header and the status bar are gone.** The title, the station count, the
  transport buttons and the bottom line all carried information that now lives on
  the cards.
- **Sorting goes with the columns**, and so does the remembered sort. The state
  file keeps the station, the volume and the styles; its old `sort` and
  `direction` keys are ignored by this build and by the next one.
- **`rune-kit` goes.** The board uses plain elements and one custom rail, so the
  widget dependency has nothing left to do. `rune` stays (ADR 0002, ADR 0006).

## Capabilities

**New Capabilities:** none. The board is how `station-list` shows the playlist.

**Modified Capabilities:** `station-list`, rewritten in this delta: four
requirements added (cards on a board, a card plays and pauses, a card shows the
style, the window remembers the station) and seven removed (the table, the
selection, the playing row, the sort, Previous/Next, the remembered sort, the
style column). `playback` is unchanged: its format line now appears on the card,
and `status::playing` draws it exactly as the spec words it.

## Impact

- `src/app.rs`: the board, the card, the volume rail, and the state behind them.
- `src/list.rs` and `src/store.rs`: the sort and its keys go.
- `Cargo.toml`: `rune-kit` removed; `rune` keeps its pin.
- `DESIGN.md` (new) and `README.md` describe the cards.
- Tests: the card, the press-to-play/pause, the volume rail and the frame;
  the sort and Next/Previous tests go with their requirements.

## Routing

0. **Observable behavior.** Yes: the station list becomes a card board, the
   transport moves onto the cards, and sorting and Previous/Next disappear.
   `station-list` is rewritten.
1. **Undoable easily.** One commit. The state file's old keys are ignored rather
   than migrated, so an older build still reads it.
2. **Can a machine prove it correct.** Yes: the board's layout and the rail are
   checked in a headless frame, pressing a card is a state test, and the card's
   facts reuse the tested format line.
3. **Does anything outside depend on it.** The state file's format is ADR 0004's;
   dropping keys is the tolerant read that ADR already promises. Removing
   `rune-kit` narrows ADR 0002's stack without changing its decision to use
   `rune`, so no new ADR.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/station-cards/specs/station-list/spec.md sha256:96c8107efd2f6387710a86b006831a3203b8f920a094570052ce6d68619c1024
- Artifact: openspec/changes/station-cards/proposal.md sha256:fea84abc8f9278ab680178018fa6a6fae39181f079198e1656b402b00de551f4
- Words: "(none)"
