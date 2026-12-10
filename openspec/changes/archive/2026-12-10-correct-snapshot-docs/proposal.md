# The docs stop claiming a snapshot flag that does not exist (L0)

## Why

`README.md` and `REPO-FACTS.md` tell a reader that the window renders to a PNG
with `cargo run -- --playlist <file> --snap out.png`. The app does not parse that
flag. With `--playlist` present, `src/main.rs` returns before it reads the rest
of the command line, so the flag is dropped in silence and a window opens. The
documented check never ran. The headless check that does exist is the tests,
which render a frame through `rune::Runtime` and read the rows and labels out of
it.

## What Changes

- The README says how the window is actually checked: the tests render a frame
  without a screen and read its rows and text.
- `REPO-FACTS.md` drops the invented `--snap` command and records the headless
  render the tests use, with its evidence and date.
- No code changes, and no product behavior moves. ADR 0002 is history and stays
  as it was written.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The requirement this leaves intact is
`station-list`'s "The window lists the stations of a playlist": the window shows
the same rows, and only the sentence about how that is checked changes.

## Impact

- `README.md` and `REPO-FACTS.md`. No source file, no test, no spec.

## Routing

0. **Observable behavior.** None. The app's behavior is unchanged; two documents
   stop describing a command that never existed.
1. **Undoable easily.** One commit, two files.
2. **Can a machine prove it correct.** Yes. The check fails if the string
   `--snap` comes back, and it passes with the tests the README now names.
3. **Does anything outside depend on it.** Nothing. ADR 0002 cites a snapshot
   once, in its evidence for choosing `rune`; an accepted ADR is a record of the
   decision as it was made and is not rewritten.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
