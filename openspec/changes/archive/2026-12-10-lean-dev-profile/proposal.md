# Keep line tables only in the dev build (L0)

## Why

The dev profile carries full debug info. With `rune` in the graph that means a
700 MB `.pdb` for the binary and half a gigabyte for each of the fourteen test
binaries: 6.34 GB of debug files in `target/debug`, and a linker peak that the
four-job cap only just holds down.

Measured on 2026-12-10 with a 250 ms commit sampler, `cargo test --no-run` after
`cargo clean -p radio2000`, four jobs:

| dev profile | link phase | peak commit | PDBs | largest PDB |
|---|---|---|---|---|
| full debug (today) | 70 s | 37.6 GB | 6.34 GB | 700 MB |
| line tables only | **32 s** | **30.2 GB** | **1.79 GB** | 339 MB |

A cold rebuild with the new profile, `rune` included, took 264 s and peaked at
31.0 GB, so the profile does not make the first build slower.

## What Changes

- `Cargo.toml` gains a `[profile.dev]` section with `debug = "line-tables-only"`.
- Panics and stack traces still name the file and the line. A debugger still
  stops and steps by source line. What is gone is the type and variable
  information: watch windows and `Locals` show nothing.
- No source file changes, and no product behavior changes.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The requirement this leaves intact is
`playback`'s "A station address plays its audio": the binary plays exactly what
it played before, with less paper trail.

## Impact

- `Cargo.toml`, `REPO-FACTS.md` (the measurement), and the Toolchain line in
  `AGENTS.md` Project facts.

## Routing

0. **Observable behavior.** None. Only what the compiler records about the code
   changes, not what the code does.
1. **Undoable easily.** One commit; deleting four lines restores the default.
2. **Can a machine prove it correct.** Yes: the whole gate passes on the new
   profile, and the peak commit, the link time and the PDB sizes are measured
   rather than asserted.
3. **Does anything outside depend on it.** Nothing. The debug files are build
   output, and `*.pdb` is already ignored.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
