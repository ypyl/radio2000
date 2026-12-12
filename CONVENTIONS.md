# Conventions

How the code is written here. One rule per heading, two lines each, and a rule
with no trigger is ignored. The ownership rule and how to add one are in
`AGENTS.md` under **Files**.

## Formatting and naming

`rustfmt` with its default settings, and `cargo fmt --check` is part of the gate.
Modules and files are `snake_case`, types are `UpperCamelCase`, and the crate is
`radio2000` in both cargo and code.

## Error handling and logging

A network or decode failure returns an error value, and the window turns it into
one sentence a listener can act on, never a panic or a debug dump. A failure a
listener must see reaches the card or the window title; `eprintln!` is only for
what no one can act on, such as the window icon, and a release build has no
console to show it.

## Testing

Unit tests live beside the module they prove, integration tests in `tests/`, and
a spec scenario title is the test name that carries it.
Anything that parses bytes (ICY metadata, an audio stream) ships a trimmed
fixture under `tests/fixtures/`, never a captured full stream.

## Dependencies

`Cargo.lock` is committed, because this is a binary and the lock is its build
record.
Nothing enters `Cargo.toml` without an L2 change that names what it replaces,
and std or an existing crate comes first.

## Rendering

The window renders on the CPU (`CpuFirst::Only`), and a change that wants the
GPU starts with an ADR that names what it buys (ADR 0006).
A view may use any rune effect; one that needs the GPU in a frame is the trigger
to revisit that ADR, because the CPU path refuses to paint it.

## Repository

Ignore build output by a path anchored at the repository root: `/target/`, never
`target/`. An unanchored pattern also matches a directory of that name deeper in
the tree, so a build can drop files a page loads and still succeed on the machine
that already has them.
Scratch files, captures and gate pages live in `.tmp/`; runtime data such as the
remembered station and volume belongs in the user's profile, never in the
repository.
