# 0004. Keep the listening state in the user's profile as a line file

- Status: Accepted
- Date: 2026-12-10

## Context

The window forgets everything when it closes: which station was selected, and
how the list was sorted. M3 makes the app a daily driver, and a daily driver
opens where it left off. `AGENTS.md` Project facts already say runtime data
belongs in the user's profile, never in the repository, so the location is
decided; what is not decided is the file and its shape, and every later M3
change reads that file.

The state is small: one station address, one sort column, one direction. The app
has no JSON dependency, and `serde` plus `serde_json` would be the largest
addition the project has made for the smallest file it has.

## Decision

We will keep the state in `%APPDATA%\radio2000\state.conf`, a UTF-8 file of
`key=value` lines, with `#` starting a comment. Today's keys are `station`,
`sort` and `direction`. A key the app does not know is ignored, and a key that is
missing takes its default, so an older or newer version reads the file without
an error. The whole file is written after each change, through a temporary file
in the same directory renamed over the old one, so a crash leaves either the old
state or the new one.

When `%APPDATA%` is not set, the app keeps no state and writes nothing.

A state file that cannot be read, or that holds nonsense, is treated as absent:
the window opens at its defaults. Nothing about the file stops the app.

## Consequences

- No dependency is added. The parser is a few lines and lives beside its tests.
- The file is readable and editable by hand, which is useful while the app is
  young, and it costs the user nothing if they break it.
- The file is the sharing point for the rest of M3: imported stations and
  favourites will be more keys in this file, or their own files, and either way
  the reader stays tolerant.
- The state is per user and per machine, which is what a desktop player wants.
  Moving a profile moves the state; nothing syncs it.
- The rename trick assumes the temporary file and the target are on the same
  volume, which they are because both live in the same directory.
- The sort is stored as a column id, so a remembered sort whose column no longer
  exists falls back to the playlist order. That decision is in the code and in
  a test, not in the file.

## Alternatives

- **JSON with `serde_json`.** The obvious choice for structured data and the one
  every Rust project reaches for. Rejected for this file because it is three
  fields, it is the app's own, and the dependency would be the biggest thing in
  the change. If the store grows into nested station records, the next ADR moves
  it to JSON and keeps a reader for this format.
- **The Windows registry.** No file to corrupt, and the platform's own place for
  settings. Rejected because it is invisible, awkward to inspect while the app is
  young, and harder to test without touching the user's real registry.
- **Beside the playlist file.** Portable, and it travels with the playlist.
  Rejected because it writes into the user's music folder, fails on a read-only
  folder, and would have to be repeated per playlist.
- **SQLite through `rusqlite`.** Justified only when there is history to query.
  Today there is nothing to query.
