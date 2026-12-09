# The station table appears and plays (L2)

## Why

M0 plays one address typed on the command line. The product is a playlist: the
listener opens their own `.m3u8`, sees the stations, and plays one from there.
Without the list there is nothing to choose from, and the toolkit choice ADR
0001 deferred is still open, so every later window change waits behind it.

## What Changes

- Accept `adr/0002-rune-ui.md`: the window is built with `rune`, pinned to the
  `dev` revision and its `[patch.crates-io]` set, with `egui` as the recorded
  fallback.
- The window opens a playlist file and lists its stations, with a column for the
  playing mark, the station name and address, and a now-playing cell.
- Selecting a station starts it. Next and previous move through the list in its
  current order and wrap at the ends. Sorting by name or address reorders the
  list and keeps the selection on the same station.
- The audio engine moves beside the window on a worker thread; the command-line
  mode that plays one address with `--seconds` stays, because it is how the
  audio path is checked without a window.
- Add `rune` and `rune-kit` at one pinned revision, plus the nine
  `[patch.crates-io]` entries that pin carries.

## Capabilities

**New Capabilities:** `station-list`: opening a playlist, listing its stations,
selecting and playing one, following its now-playing title, sorting, and moving
between stations.

**Modified Capabilities:** none. `playback` already promises that a station
address plays; the window is another caller of it.

## Impact

- `Cargo.toml` gains the first dependencies that are not on crates.io, and a
  `[patch.crates-io]` block that must move with the pin.
- `src/playlist.rs` parses the playlist, `src/app.rs` holds the window state and
  view, `src/main.rs` chooses between the window and the command line.
- The engine is driven from a worker thread with a small controller, so the
  window never blocks on a read.
- Tests: the parser, the selection and sort state, the per-row title, and a
  headless rune runtime that lists the rows and moves the playing mark.
- `REPO-FACTS.md` records the pin and the headless snapshot command.
- CI and Deploy stay empty: still local only.

## Routing

0. **Observable behavior.** Yes. A window appears, lists the playlist, plays a
   selected station and follows its title. `station-list` is new.
1. **Undoable easily.** Yes. One branch, one commit, no data and no published
   contract.
2. **Can a machine prove it correct.** Yes. The playlist parser, the sort and
   selection rules and the per-row title are plain tests. The window renders
   headlessly to a PNG and the runtime is queried by key, so a broken list or a
   mark in the wrong row fails a test rather than needing a human at the screen.
   Whether it looks right is still the human's call, and that is not the proof.
3. **Does anything outside depend on it.** Yes. ADR 0002 becomes the contract for
   the UI and its pin, and `station-list` becomes the durable behavior every
   later window change reads.

Level **L2**: a new dependency and a toolkit decision, so the ADR is gated
before the delta spec.

## Approval

- Gate: L2 ADR
- Approved by: Yauhen Pyl
- Approved at: 2026-12-09
- Artifact: adr/0002-rune-ui.md sha256:7dcb70e58f362d1493a873ff17b99ceda423ce27bd9d781ac61801c05fc72d96
- Artifact: openspec/changes/station-table/proposal.md sha256:02efdef64b29714d5d5ea8ef3a1b959ba4804b602776bcc401dd44d163b40a8a
- Words: "(none)"

## Approval

- Gate: L2 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-09
- Artifact: openspec/changes/station-table/specs/station-list/spec.md sha256:f3786eec0056f0ec2d5480e322ed7239711b100032fda79f10b4a89fa2abf98f
- Artifact: openspec/changes/station-table/proposal.md sha256:02efdef64b29714d5d5ea8ef3a1b959ba4804b602776bcc401dd44d163b40a8a
- Words: "(none)"
