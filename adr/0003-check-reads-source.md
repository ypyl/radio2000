# 0003. The invariant check reads source, not build output

- Status: Accepted
- Date: 2026-12-09

## Context

`scripts/check-change.sh` scans the working tree for `shortcut:` markers and
fails any marker without a comma and an upgrade trigger. It excluded `.git`,
`.tmp`, `node_modules` and the process directories, but not the build directory.

`rune`, added by ADR 0002, contains the word `shortcut:` in its own strings. Once
a debug build exists, the scan finds it inside `.pdb`, `.rlib`, `.rmeta` and
`.exe` files and reports 22 failures that no source line explains. The check runs
on every commit, so after the first build every commit fails.

## Decision

We will exclude `target` from the marker scan and tell `grep` to skip binary
files, so the check reads source and never a compiled artifact. The same two
flags go on the scan, not on the repository layout: build output stays where
Cargo puts it.

## Consequences

- The check keeps its meaning: a marker in a source file still fails without a
  trigger, and a marker in a binary is not a marker.
- A project that builds into another directory names it in the same list.
- The change is one line in a process file, so it is L2 even though it changes no
  behavior: a gate changed without a decision is the thing this record prevents.

## Alternatives

- **Build into `.tmp/target`.** Rejected: it hides real upgrades behind a second
  `cargo clean`, and rust-analyzer and every Cargo tool would need to be told.
- **Run `cargo clean` before every check.** Rejected: it turns a two-second check
  into a rebuild, and remembering it is not a fix.
- **Rename the marker.** Rejected: the marker is a contract readers rely on.
