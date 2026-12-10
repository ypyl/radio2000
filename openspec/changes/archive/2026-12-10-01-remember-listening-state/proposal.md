# The window remembers what you were on (L2)

Goal `daily-driver`, child 01 of 04. The goal is an app that opens where the
listener left it, holds the stations they keep, and fills itself from SomaFM and
radio-browser. This child adds the file the rest of the goal will read: the
selected station and the sort, kept in the user's profile between sessions.

ADR [0004](../../../adr/0004-listening-state.md) decides where it lives and what
shape it has.

## Why

The window is a daily driver in everything but memory. Start it, and the
selection is empty and the list is back in playlist order, even though the
listener sorted it by codec yesterday and was on the same station for an hour.
The app has no place of its own to keep anything, so every later M3 change
(imported stations, favourites, several playlists) would have nowhere to put its
state either.

## What Changes

- The app keeps the selected station and the sort in
  `%APPDATA%\radio2000\state.conf`, and opens on them: the station is selected
  and not started, the header shows the remembered sort.
- A remembered station that the playlist no longer holds leaves the selection
  empty and keeps the rest.
- A missing, unreadable or nonsense file is ignored, and the window opens at its
  defaults.
- Nothing else is remembered yet: not the playlist path, not the volume, not the
  window size.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** `station-list`, with two added requirements: the
window remembers the station and the sort, and unreadable state is ignored. No
existing requirement changes.

## Impact

- A new `src/store.rs` with the path, the line format, a tolerant reader and an
  atomic write.
- `src/app.rs` restores the selection and the sort at startup and saves on each
  change. `src/list.rs` gains selection by address, because rows move when the
  list is sorted.
- New `ARCHITECTURE.md`, because a store is a new element in the container view.
- `threat-model.md` for the store, `README.md`, and the changelog.

## Routing

0. **Observable behavior.** Yes: the window opens on the station from the last
   session, sorted the way it was. `station-list` gains two requirements.
1. **Undoable easily.** One commit, and deleting the file loses only a
   selection.
2. **Can a machine prove it correct.** Yes. The store is tested against a
   temporary directory, and the window's restore is a state test that reads a
   written file back.
3. **Does anything outside depend on it.** Yes: the file format is read by every
   later version of the app and by the other children of this goal. That is a
   durable contract, so this is L2 and the ADR comes first.

Level **L2**, `x-level: L2`, two gates: the ADR, then the delta spec.

## Approval

- Gate: L2 ADR
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: adr/0004-listening-state.md sha256:93ff7a34b33cd0fde0907cee3b65ce07b3f4f970030a120f9662a199f3854293
- Artifact: openspec/changes/01-remember-listening-state/proposal.md sha256:e39ff145af1983b8d0ebcf750e4d7010ce6e29f09e30700aa1604f32aad9adce
- Words: "(none)"

## Approval

- Gate: L2 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/01-remember-listening-state/specs/station-list/spec.md sha256:8ef70131b1a6add7b0994fff12f037778fb8e4986b5417a4eef0ad03ab50b4d8
- Artifact: openspec/changes/01-remember-listening-state/proposal.md sha256:e39ff145af1983b8d0ebcf750e4d7010ce6e29f09e30700aa1604f32aad9adce
- Words: "(none)"
