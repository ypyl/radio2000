# The README points at the download and the pipeline (L0)

## Why

The README was written before the repository had CI and a published release. It
tells a reader how to build the app from source and how a release is packed, but
not that one can be downloaded and run: the Releases page, the zip name and the
CI badge are all missing. A visitor who does not have Rust has no obvious way in.

The status section also does not say that every push is checked and every tag is
published, which is the part of the project a contributor needs to know.

## What Changes

- A badge at the top links to the CI workflow.
- A **Download** section before "What it is": the latest release, the zip name,
  extract and run, Windows x64, opens on the carried stations.
- The release paragraph in "How to run" links to the Releases page and says the
  workflow builds it from the tag, instead of repeating the instructions.
- The status section names the two workflows.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No behavior changes. The requirement the prose
leaves intact is `station-list`'s "The window opens on a station list the app
carries".

## Impact

- `README.md`.
- No code, workflow, dependency or runtime data.

## Routing

0. **Observable behavior.** None.
1. **Undoable easily.** One commit, one file.
2. **Can a machine prove it correct.** The links and names are read against the
   workflows and the published release; the prose itself is reviewed.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
