# The README describes the window that exists (L0)

## Why

`README.md` still describes the app the board replaced. It says the stations are
a sortable table with columns, that the playing card carries a `▶` in its corner,
that the volume rail goes from silent to full, and that M1 delivered a table. Each
of those is false in the code: the table became a board of covers
(`station-card-art`), the corner mark became a highlighted card
(`station-playing-card`), the window title now carries the station and its track
(`window-title`), and the rail is a tapered setting that stops at half amplitude
(`volume-taper`, `volume-range`).

The roadmap is also larger than the product now is. M3 listed station search,
several playlists and favourites, and M4 listed a tray and media keys. The app is
deliberately going to stay a playlist player with one board, so those rows promise
work nobody intends to do.

`ARCHITECTURE.md` carries two leftovers of the same drift: the state table still
lists a sort, and the open questions call station search "M3 work".

## What Changes

- `README.md` describes what the app does today: the board of station cards, the
  playing card at full strength with the rest of the board held back, one status
  line under the name, the window title with the station and track, and the
  tapered volume rail. The foobar2000 column table becomes a mapping from those
  columns to what a card shows now.
- The milestones end at M3, which is the SomaFM import that shipped. M4 and the
  named next features are removed, and the scope says plainly that search, several
  playlists, favourites, a tray and keyboard transport are out of scope.
- The status section says what works instead of promising what comes next.
- `ARCHITECTURE.md` drops the sort from the state row, calls the window's board by
  its name, and says the removed features are out of scope rather than pending.
- Accepted ADRs are left alone, including the two that mention M3 as the reason a
  decision was made: an ADR is the record of the day it was written, not a
  roadmap.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No behavior changes. The requirements the changed
prose describes, and leaves intact, are `station-list`'s "Every station is a cover
on the board", `playback`'s "The window's title names what is playing" and "The
sound has a volume".

## Impact

- `README.md` and `ARCHITECTURE.md`.
- No code, test, dependency, file format or runtime data.

## Routing

0. **Observable behavior.** None. Two documents change; the app does not.
1. **Undoable easily.** One commit, two files.
2. **Can a machine prove it correct.** The claims are read against the code and
   the durable specs, and `scripts/check-change.sh` checks the document rules the
   repository enforces. The prose itself is reviewed, not run.
3. **Does anything outside depend on it.** Nothing. `README.md` is the product's
   front page; nothing parses it.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
