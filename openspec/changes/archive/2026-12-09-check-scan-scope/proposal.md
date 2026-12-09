# The invariant check stops reading build output (L2)

## Why

`scripts/check-change.sh` scans the tree for `shortcut:` markers. It excludes
`.git`, `.tmp`, `node_modules` and the process directories, but not `target`.
`rune` contains the word `shortcut:`, so once a debug build exists the scan reads
it out of `.pdb`, `.rlib` and `.exe` files and fails with 22 findings that no
source line explains. The check runs in the pre-commit hook, so after the first
build every commit fails.

## What Changes

- The marker scan excludes `target` and tells `grep` to skip binary files.
- ADR 0003 records why the check reads source and leaves the build directory
  where Cargo puts it.
- No behavior, no spec, no new dependency.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. `skip_specs: true`: the product does not change.

## Impact

- `scripts/check-change.sh`, one grep invocation.
- `adr/0003-check-reads-source.md` and its index row.
- Every later commit stops failing on its own build output.

## Routing

0. **Observable behavior.** None. The product is untouched.
1. **Undoable easily.** One commit.
2. **Can a machine prove it correct.** Yes: after `cargo build` with `rune` in
   the tree, `bash scripts/check-change.sh` passes, and a planted `shortcut:`
   line without a comma in a source file still fails.
3. **Does anything outside depend on it.** The check is the machine half of the
   gates; changing it is the reason this is L2 with an ADR rather than a quiet
   edit.

## Approval

- Gate: L2 ADR
- Approved by: Yauhen Pyl
- Approved at: 2026-12-09
- Artifact: adr/0003-check-reads-source.md sha256:2dae7f77d754f0b57c19d461c02b6c7bb761753f2b4199531665b5db9748c09f
- Artifact: openspec/changes/check-scan-scope/proposal.md sha256:62297fd52b9760add72f81e958b7108fe3cb31fa9961536f02a9ffaae89d1c1d
- Words: "(none)"
