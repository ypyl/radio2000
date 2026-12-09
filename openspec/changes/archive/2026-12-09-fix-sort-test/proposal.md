# The sort test compiles (L0)

## Why

The test added by `case-insensitive-sort` carries its `#[test]` attribute twice,
so `cargo clippy --all-targets -D warnings` fails to compile the test binary. The
change's archive message says clippy was clean; that was true of the code before
this test, and it is wrong now.

## What Changes

- The duplicate attribute is removed. No behavior changes.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none.

## Routing

0. **Observable behavior.** None.
1. **Undoable easily.** One line.
2. **Can a machine prove it correct.** Yes: `cargo clippy --all-targets -D
   warnings` compiles the tests again.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
