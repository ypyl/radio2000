# Import the SomaFM stations (L2)

Goal `daily-driver`, child 02 of 04. Child 01 landed the state file. This child
fills the app from a station directory instead of the listener's typing.

ADR [0005](../../../adr/0005-json-with-serde-json.md) decides how the app reads
the directory's JSON.

## Why

The playlist this app replaces was built by hand from SomaFM's channel pages.
The app itself cannot find a station: it opens whatever `.m3u8` it is handed.
SomaFM publishes the whole directory as JSON, so the app can write that playlist
itself, once, and keep it. This is also the first external integration after the
streams themselves, so it decides how the app talks to a directory.

## What Changes

- `radio2000 --import somafm` fetches SomaFM's channel directory, resolves each
  channel to a direct stream address, and writes the stations to
  `%APPDATA%\radio2000\somafm.m3u8`, which `--playlist` can open.
- The command says which file it wrote and how many stations are in it, and
  reports a directory it cannot reach in one sentence without writing a file.
- A second import replaces the file the first one wrote; the listener's own
  playlist is never touched.
- A station title cannot break the file it is written into: a title with a line
  break or a playlist directive stays one entry.

## Capabilities

**New Capabilities:** none. The list of stations a playlist holds is
`station-list`, and importing is how that list gets filled.

**Modified Capabilities:** `station-list`, with two added requirements: a
station directory becomes a playlist, and a station's own words cannot break
that playlist.

## Impact

- A new `src/somafm.rs`: the directory fetch, the JSON fields read, the `.pls`
  resolution, and the playlist text written.
- `Cargo.toml` gains `serde_json`, per ADR 0005. No other dependency.
- `src/main.rs` gains `--import somafm` and its usage text.
- `tests/fixtures` gains a trimmed `channels.json` and a `.pls`.
- `ARCHITECTURE.md` gains the directory as an external system and the imported
  playlist as a second store; `threat-model.md` covers the untrusted titles.
- `README.md`, `REPO-FACTS.md` (the live count), and the changelog.

## Routing

0. **Observable behavior.** Yes: a new command produces a playlist the app can
   open. `station-list` gains two requirements.
1. **Undoable easily.** One commit. The file it writes is its own, and deleting
   it changes nothing else.
2. **Can a machine prove it correct.** Yes. The JSON and `.pls` parsing run
   against trimmed fixtures, the playlist writer has a test for a hostile title,
   and the "cannot be reached" case is a local server that answers with an error.
3. **Does anything outside depend on it.** Yes: a new dependency (`serde_json`)
   and the shape of a file the app writes for the listener to keep. Both are
   durable, so this is L2 and the ADR comes first.

Level **L2**, `x-level: L2`, two gates: the ADR, then the delta spec.

## Approval

- Gate: L2 ADR
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: adr/0005-json-with-serde-json.md sha256:69e9c7d8d13a206585a3436cfc822500b2f26c0913c1d91b0b1380fa3bca9f19
- Artifact: openspec/changes/02-somafm-import/proposal.md sha256:5564dc73681ea1c2713c159b3614870826f2801b1e7722d2efb76165687c4a9b
- Words: "(none)"

## Approval

- Gate: L2 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/02-somafm-import/specs/station-list/spec.md sha256:89c68f1b070c64eebe442ab92a9968a5417f5ae6af914963c1b681ce8a3ac727
- Artifact: openspec/changes/02-somafm-import/proposal.md sha256:5564dc73681ea1c2713c159b3614870826f2801b1e7722d2efb76165687c4a9b
- Words: "(none)"
