# 0008. The app is a window and nothing else

- Status: Accepted
- Date: 2026-12-12

## Context

The program began as a command-line listener with a window added later. It still
parses a station address, `--seconds`, `--wav`, `--playlist`, `--import` and
`--help`, and carries the code behind them: a listener loop into the sound device
or a WAV file, a SomaFM directory importer, a playlist-file reader, and the
`serde_json` dependency the importer needs.

The release is now built as a Windows GUI program, so a listener who double-clicks
it gets the board and no console. That leaves those command-line modes with
nowhere to print: in the download they are arguments that silently do nothing.
The product is the board of 27 stations; the terminal was scaffolding that became
a second, half-alive interface.

## Decision

We will remove the command-line surface entirely. `main` opens the window on the
stations the app carries and takes no arguments. The SomaFM import, the
playlist-file reader, the terminal listen, the WAV writer and `serde_json` go with
it, as do their tests and fixtures.

Everything below the window stays: the stream reader and its ICY demux, the
decoder, the output sink, retry and stall handling, the player thread, the state
file, the cover table and the list.

## Consequences

Easier: one entry point, one interface, one dependency fewer; nothing can be
half-supported because it has no console. Harder: bringing a station list from
elsewhere becomes editing `src/stations.rs`, because the app no longer reads
`.m3u8`; the importer that filled such a file has to be run from history if it is
ever wanted again. Forbidden: adding an argument to this binary without a new
decision. The window's own controls are the interface.

## Alternatives

- Keep `--playlist` only: one useful argument, but still an interface with no
  visible feedback, and the parser and its tests stay.
- Keep the modes silent in the release: the current state, dead weight in the
  download.
- A second console binary for importing: two programs to build and explain, for a
  feature used once.
