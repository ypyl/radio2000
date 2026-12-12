# The app is a window and nothing else (L2)

## Why

The binary still carries a whole second interface that has nowhere to run. Its
command line accepts a station address, `--seconds`, `--wav`, `--playlist`,
`--import` and `--help`; the release is a GUI program, so none of them can print
anything, and `--import` and `--playlist` are the only ones that still did a
visible thing. A download that silently ignores its own arguments is worse than a
download with no arguments.

Behind those flags sit a SomaFM directory importer, a playlist reader, a WAV
writer, a terminal listen loop, and the `serde_json` dependency the importer
needs. None of them is reachable by a listener who double-clicks the app.

The decision is `adr/0008-gui-only.md`.

## What Changes

- `radio2000.exe` takes no arguments. It opens the window on the 27 stations the
  app carries, and that is the whole program.
- The command line goes: a single-address listen, `--seconds`, `--wav`,
  `--playlist`, `--import` and `--help`, with the code behind them.
- Together with it: SomaFM's directory import, the playlist-file reader, the
  `serde_json` dependency, and the tests and fixtures that only those used.
- Everything the window uses stays: the stream reader and its ICY demux, the
  decoder, the output sink, retry and stall handling, the player thread, the
  state file, the cover table and the list.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:**

- `station-list`: "A station directory becomes a playlist" and "A station's own
  words cannot break the playlist" are removed, because there is no import and no
  playlist reader. "The window opens on a station list the app carries" becomes
  "The window opens on the stations the app carries", without the sentence about
  a playlist the listener names.
- `playback`: "A station address plays its audio" is replaced by "A station's
  audio plays" (the decode, without the address or the exit status). "The
  now-playing line follows the stream" and "Listening ends cleanly" are removed,
  because both were the terminal's.

## Impact

- `src/main.rs`: ten lines and no argument parsing.
- `src/somafm.rs`, `tests/import.rs`, `tests/playlist.rs`, and the SomaFM and
  playlist fixtures: deleted.
- `src/playlist.rs`: the entry type stays; reading files goes.
- `src/status.rs`: the format line and the terminal's title keeper go; the
  reconnect line and the one-line cleaner stay.
- `src/store.rs`: the bulk style write that only the import used goes.
- `Cargo.toml` and `Cargo.lock`: `serde_json` removed.
- `README.md` and `docs/index.html`: no arguments, no import, no playlist files.
- `ARCHITECTURE.md` and `adr/README.md`: the imported-playlist container and the
  new decision.
- `CHANGELOG.md`, one entry under `## Unreleased`.

## Routing

0. **Observable behavior.** Yes: the command line, the import and playlist files
   disappear. Requirements move, so the delta specs change.
1. **Undoable easily.** One commit; the listener's own files are untouched, and
   git restores every deleted module.
2. **Can a machine prove it correct.** Yes: the build has no argument parser to
   test, the remaining tests cover the pipeline and the window, and
   `cargo tree` shows `serde_json` gone.
3. **Does anything outside depend on it.** A dependency is removed and the
   interface narrows, which is why this is L2. The listener's playlist file in the
   profile stays on disk; the app simply no longer reads it.

Level **L2**, `x-level: L2`, two gates: the ADR, then the delta specs.

## Approval

- Gate: L2 ADR
- Approved by: Yauhen Pyl
- Approved at: 2026-12-12
- Artifact: adr/0008-gui-only.md sha256:0e9fbbdfd32d4d9cceb18d12719bfd6d86a35c3996baec1f133bee46a65030be
- Artifact: openspec/changes/gui-only/proposal.md sha256:455d9fa286099e00e3fc14ae73bcd3ec458cc14c121a71e61e33bd686b844c06
- Words: "(none)"

## Approval

- Gate: L2 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-12
- Artifact: openspec/changes/gui-only/specs/playback/spec.md sha256:3204f057e8b8237c7b02f13f14a7556f997fbf64ad968fb05999b95ce6e8522a
- Artifact: openspec/changes/gui-only/specs/station-list/spec.md sha256:b452a7fe234142e644557008418a8216d725ee652f7d501da74e850955282488
- Artifact: openspec/changes/gui-only/proposal.md sha256:455d9fa286099e00e3fc14ae73bcd3ec458cc14c121a71e61e33bd686b844c06
- Words: "(none)"