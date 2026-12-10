# The list shows a station's style, not its address (L1)

## Why

The Address column takes the widest space on screen for a string the listener
never reads: `https://ice6.somafm.com/groove...`. What a listener wants to know
about a station next to its name is what it plays: ambient, soundtracks, dance,
talk. foobar2000's own playlist has no address column either.

The style is available from two places the app already touches, with no new
service:

- the `icy-genre` header every Icecast station may send, which the reader already
  parses into `Station::genre` and the command line already prints;
- SomaFM's `channels.json`, whose `genre` field the import already downloads and
  currently throws away.

Measured on 2026-12-10 across the corpus: CINEMIX announces `Soundtracks`, 101.ru
announces `varios`, RadioBOSS announces `Other`, and Dance FM and freeCodeCamp
Code Radio announce nothing.

## What Changes

- The Address column goes. The address stays in the model, because it is what a
  remembered station and a style are keyed by.
- A Style column takes its place, between Station and Now playing, and sorts like
  the others. Rows with no style sort last in both directions.
- A style is learned from the `icy-genre` header when a station starts, and from
  SomaFM's directory when a directory is imported. Both are written to the state
  file, so the column fills over time and survives a restart.
- A station nobody has told us about shows an empty cell until it plays.

## Research: where else a style could come from

`radio-browser.info` has a station record per stream URL with `tags`, and its
documented lookup is `GET /json/stations/byurl?url=<encoded address>` on a
directory server from `all.api.radio-browser.info`. Checked on 2026-12-10: the
directory answered `no available server` from `de1`, `de2`, and nothing from
`nl1` and `at1`, so a column that depended on it would be empty today. It stays
out of this change, and the endpoint is recorded in `REPO-FACTS.md` for the
station-search child of the goal.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** `station-list`, one requirement added (the list shows
each station's style) and one modified (the sort keys are station name and style,
not the address).

## Impact

- `src/store.rs`: styles in the state file, keyed by address.
- `src/list.rs`: the style of a row and sorting by it.
- `src/app.rs`: the column, the cell, and learning a style when a station starts.
- `src/player.rs` and `src/somafm.rs`: carrying the genre through.
- `src/main.rs`: an import also writes the styles it found.
- Scenario tests in the modules and the window, and the changelog.

## Routing

0. **Observable behavior.** Yes: a column changes, rows gain a style, and the
   sort by style is new. `station-list` gains one requirement and changes one.
1. **Undoable easily.** One commit; the state file's new keys are ignored by an
   older build.
2. **Can a machine prove it correct.** Yes: the list's style and order are state
   tests, the store round trip is a file test, the import's genres come from the
   trimmed fixture, and the window's frame test sees the new header.
3. **Does anything outside depend on it.** The state file is the one ADR 0004
   decided, and this adds a repeating key to it, which that ADR anticipates.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/station-style/specs/station-list/spec.md sha256:8fcc960445bce0e872d626b1c652adce7f2beb207e88f021a45705a253143a1d
- Artifact: openspec/changes/station-style/proposal.md sha256:11b0bf1384e1a82bb3b8b677de4785ab46536f278da22bcbd75327fc1026e38f
- Words: "(none)"
