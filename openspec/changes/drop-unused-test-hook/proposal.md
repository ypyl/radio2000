# The list's unused test hook goes (L0)

## Why

`AppState::select_for_test` moves the selection without starting anything. Nothing
calls it: not the window, not the tests, which select by pressing a card or by
calling `play`. It is a public method kept for a use that never arrived, and the
one behavior it exposes is already covered by `StationList::select_row`.

A method no caller and no test protects drifts silently.

## What Changes

- `AppState::select_for_test` is removed. Nothing else changes.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none.

## Impact

- `src/app.rs`: one method that nothing called.
- No behavior, no test, no dependency, no data, no view.

## Routing

0. **Observable behavior.** None; nothing called it.
1. **Undoable easily.** Three lines.
2. **Can a machine prove it correct.** Yes: the crate still compiles, and
   `cargo clippy --all-targets -D warnings` still passes with no dead code.
3. **Does anything outside depend on it.** Nothing; the crate is a binary and the
   method has no caller.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
