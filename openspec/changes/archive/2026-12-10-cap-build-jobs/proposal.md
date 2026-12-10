# Build with four jobs so linking fits this machine (L0)

## Why

A `cargo test` on this machine fails now and then with `found invalid metadata
files for crate rune` or `the paging file is too small for this operation to
complete`, and passes on the retry. The cause is cargo's default of sixteen
parallel jobs on a sixteen-core machine: the test binaries all link against the
`rune` tree at the same time, and the peak commit charge reaches the machine's
commit limit.

Measured on 2026-12-10 with a 250 ms sampler, `cargo test --no-run` after
`cargo clean -p radio2000`:

| jobs | wall clock | peak commit |
|---|---|---|
| 16 (default) | 156 s | 71.7 GB |
| 8 | 75 s | 51.1 GB |
| 4 | 75 s | 37.4 GB |

The default is both the slowest and the closest to the shutdown line. Four jobs
halve the peak with no time cost.

## What Changes

- A committed `.cargo/config.toml` caps the build at four jobs, so every build
  in this repository, including the ones `scripts/verify.sh` runs, stays inside
  the machine's memory.
- `REPO-FACTS.md` records the measurement, and Project facts name the cap.
- No product behavior changes, and no source file changes.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The requirement this leaves intact is
`playback`'s "A station address plays its audio": the binary the build produces
is the same.

## Impact

- `.cargo/config.toml` (new), `REPO-FACTS.md`, and the Toolchain line in
  `AGENTS.md` Project facts.

## Routing

0. **Observable behavior.** None. The app behaves exactly as it did; only the
   number of compiler processes changes.
1. **Undoable easily.** One commit, and deleting one file restores the default.
2. **Can a machine prove it correct.** Yes: the build and the whole gate pass
   with the cap, and the peak commit stays under half of the limit, which the
   measurement above records.
3. **Does anything outside depend on it.** Nothing. It is a repository build
   setting on the one machine this project runs on.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
