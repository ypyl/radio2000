# GitHub checks every push and publishes versioned releases (L0)

## Why

The repository is public and has no automation: the gate is a local pre-commit
hook, and the only way to get the app is to install Rust and run `cargo build
--release` on a Windows machine. A listener cannot download and run it.

The pipeline blocks in `AGENTS.md` are empty, so the process the repository
describes has no commands behind two of its steps.

## What Changes

- `.github/workflows/ci.yml`: on every push to `master` and every pull request,
  a Windows runner pins Rust 1.100.0 and runs the project's own commands:
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- `.github/workflows/release.yml`: on a `radio2000-v*` tag, or by hand with a
  version, a Windows runner runs the tests, builds the release binary, packs
  `radio2000.exe` with the README and changelog into
  `radio2000-<version>-windows-x64.zip`, and publishes a GitHub release titled
  `radio2000 v<version>` whose body is that version's `CHANGELOG.md` section plus
  a line on how to run the zip.
- `AGENTS.md`: the CI and Deploy blocks are filled with the commands this project
  will run. Release is the release workflow, Deploy is `none` (a desktop binary
  has no server to ship to), Smoke reads the published assets, and Rollback
  deletes the release and its tag.
- `README.md`: one line saying releases carry a Windows zip.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No behavior changes: the binary, its arguments
and the window are untouched. The requirement the prose leaves intact is
`station-list`'s "The window opens on a station list the app carries".

## Impact

- `.github/workflows/ci.yml` and `.github/workflows/release.yml`, both new.
- `AGENTS.md`: the CI and Deploy blocks.
- `README.md`: the download line.
- No dependency, no product code, no state or file format.

## Routing

0. **Observable behavior.** None in the app. CI and the release pipeline are
   tooling around it.
1. **Undoable easily.** The workflows and the pipeline blocks are one commit to
   delete. A published release is a separate act the human asked for and is not
   undone by reverting this change.
2. **Can a machine prove it correct.** Yes: the first pushed run is the proof of
   the CI workflow, and a tag push is the proof of the release workflow. Both
   report their conclusion, and the release's assets are read back from GitHub.
3. **Does anything outside depend on it.** The GitHub repository and its Actions
   minutes. No product contract.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
