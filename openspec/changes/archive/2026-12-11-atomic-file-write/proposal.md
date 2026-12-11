# A file the app keeps is written whole or not at all (L0)

## Why

`somafm::import` writes the playlist it builds with `std::fs::write`, straight
over the file the last import left. Its own comment says a bad day at the
directory must not empty a playlist that worked yesterday, and it guards the
empty case, but not the partial one: a disk that fills or a process that is
stopped mid-write leaves half a playlist where a good one was.

`Store::save` already writes the safe way, beside the target and renamed over it.
The import did not use it because the pattern was not available outside the
store.

## What Changes

- `store::write_atomically` becomes the one way the app writes a file it keeps:
  it creates the directory, writes a temporary file beside the target, renames
  it over the target, and removes what it wrote when either step fails.
- `Store::save` uses it, so the state file's failure path also stops leaving a
  temporary file behind.
- `somafm::import` uses it, so a write that cannot finish leaves the playlist
  that was already there.
- The text of both files, their names, their locations and their readers are
  unchanged.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. `station-list`'s "A station directory becomes a
playlist" already promises the listener's other files are left alone.

## Impact

- `src/store.rs`: the new `write_atomically`, and `save` on top of it.
- `src/somafm.rs`: the write at the end of `import`.
- `tests/import.rs`: one test that blocks the temporary file and asserts the old
  playlist survives, which fails against today's write.
- No dependency, no data shape, no view.

## Routing

0. **Observable behavior.** None for a write that succeeds. The file is either
   the old one or the new one, never half of either.
1. **Undoable easily.** One commit; both files mean what they meant.
2. **Can a machine prove it correct.** Yes: a test puts a directory where the
   temporary file goes, so the write fails, and asserts the import reports the
   failure and the old playlist is untouched. Today's code ignores that directory
   and overwrites the playlist, so the test fails.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
