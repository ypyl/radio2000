# The code behind the removed flags is gone (L0)

## Why

`gui-only` removed the command line, the SomaFM import and playlist files, and
said the code behind them went with them. Some of it did not: the WAV writer, the
listen-with-a-duration entry point, the station headers nothing shows, a handful
of list helpers from the table, two store accessors, and a player stop that no
one calls are all still compiled and still sit in `src/`. Every one of them is
reachable only from a test. A reader cannot tell what the app runs from what it
merely compiles, and every dead path is a place a real break can hide.

## What Changes

- Remove the WAV sink and its header writer, with the tests that only existed for
  them.
- Remove the duration limit and the `engine::play` convenience around it; the
  play loop is reached through `play_until` with a stop flag, which is what the
  window uses.
- Remove the station's `icy-name`, `icy-br` and `content-type` reads; no surface
  shows them. Keep `icy-genre`, which feeds the style the app remembers.
- Remove the list's row selection, id selection and emptiness helpers, and the
  title argument of `play`, which every caller passes as `None`.
- Remove the store's `path` and `state` accessors and the player's `stop`, which
  nothing calls.
- Delete `tests/ui_style.rs`, which repeats the list-state test already in
  `tests/app.rs` and describes an accent mark the card does not carry.
- No behavior changes. The playback and station-list requirements stay as they
  are.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. Nothing reachable by the listener changes.

## Impact

- `src/sink.rs`, `src/engine.rs`, `src/stream.rs`, `src/list.rs`, `src/store.rs`,
  `src/player.rs`, `src/app.rs`.
- `tests/engine.rs`, `tests/decode.rs`, `tests/aac.rs`, `tests/unsupported.rs`,
  `tests/app.rs`; `tests/ui_style.rs` deleted.

## Routing

0. **Observable behavior.** None. Every removed item has no production caller.
1. **Undoable easily.** One commit, no data, no published contract.
2. **Can a machine prove it correct.** Yes: the compiler fails if any removed
   item still has a caller, and the whole test suite still has to pass, including
   every scenario named in the durable specs.
3. **Does anything outside depend on it.** No.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
