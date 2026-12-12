# The app opens on its own stations (L1)

## Why

Starting the app needs a playlist path. A listener who just wants the radio has
to keep a file somewhere and remember `--playlist`, and a fresh copy of the
binary opens nothing at all.

The build already knows these stations: the board has a hand-picked cover for each
of the 27, keyed by its stream. Keeping the addresses outside the build while the
covers are inside it is the odd part.

## What Changes

- The app carries the 27 stations it was made for: their own names and their
  stream addresses, in the order the board shows them.
- With no arguments, the window opens on those stations. No playlist file, no
  `%APPDATA%` entry, nothing to set up.
- `--playlist PATH` still wins: the window opens on that file's stations instead.
- A station address on the command line still listens to that one station, and
  `--import` still writes SomaFM's playlist.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** `station-list` gains one requirement: the window opens
on a list the app carries, and a given playlist replaces it.

## Impact

- `src/stations.rs`, new: the 27 stations, and the test that keeps them in step
  with the covers.
- `src/main.rs`: the choice between the named playlist, the carried list and one
  address; the usage text.
- `src/lib.rs`: the new module.
- `README.md`: how to start the app with no arguments.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- No state file, dependency or network call. The carried list is not written to
  disk.

## Routing

0. **Observable behavior.** Yes: running with no arguments opens a window on 27
   stations instead of printing usage. A requirement is added.
1. **Undoable easily.** One commit; no file, no state, nothing outside the app.
2. **Can a machine prove it correct.** Yes: the carried list is data, so a test
   reads 27 entries, unique addresses and a cover for each; and a test reads the
   command line's choice of playlist over the carried list, and of one address
   over a window.
3. **Does anything outside depend on it.** Nothing. The addresses are public
   streams; the playlist file format is untouched.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-12
- Artifact: openspec/changes/default-stations/specs/station-list/spec.md sha256:ff60ccd900c0ca600cf059d967b66d689d577cf2bd48f3d322156aa9bac046ad
- Artifact: openspec/changes/default-stations/proposal.md sha256:4cb13d31e5185a7cf6f4b2acadcff9ae73d0e1ac688bc4d8fa629a3e0501095d
- Words: "(none)"
