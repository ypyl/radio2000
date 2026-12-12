# The window's changelog entry is back (L0)

## Why

`board-keeps-its-stations` added an entry under `## Unreleased` for the window
that no longer hides stations. The next change's edit replaced that block while
adding its own entry, so the code and the spec for the window fix are on `master`
and its release note is not. A reader of the changelog would not know the window
changed.

## What Changes

- The entry returns under `## Unreleased`, in the order the changes landed.
- No code, no behavior, no spec.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none.

## Impact

- `CHANGELOG.md`.

## Routing

0. **Observable behavior.** None.
1. **Undoable easily.** One line.
2. **Can a machine prove it correct.** Yes: a search for the entry's title finds
   it, and `scripts/check-change.sh` still accepts the changelog.
3. **Does anything outside depend on it.** No.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
