# Bootstrap the project on Rust for Windows (L2)

## Why

The repository holds a plan, a reference screenshot and no stack. Every later
change inherits the stack, the toolchain, the commands the gate runs, and the
conventions the code follows, and all four are expensive to reverse once code
exists. The machine half of the gate is also not runnable yet: there is nothing
for it to build, lint or test.

## What Changes

- Accept `adr/0001-rust-desktop-player.md`: Rust, Windows x64, local only,
  playlists on disk, UI toolkit deferred to the first rendering change.
- Fill Project facts: product slug, stack, toolchain, trunk, and the four
  commands the gate runs.
- Add the Rust scaffold so those commands are real: `Cargo.toml`, `Cargo.lock`,
  `src/main.rs` with no audio path, `.editorconfig`.
- Write the first `CONVENTIONS.md` entries: formatting, errors, testing,
  dependencies, repository.
- Add the test corpus: `tests/fixtures/radio-playlist.m3u8`, the 26 live stations
  from the human's foobar2000 playlist (`C:/Users/ypyl/mega/radio-playlist.fpl`),
  with the probe notes that make it usable as a fixture. The binary `.fpl` stays
  on the human's disk and is not committed.
- Point the plan at its new owners: `docs/decisions.md` moves into `adr/0001`,
  and `README.md` gains the run and start sections.
- Add the first `CHANGELOG.md` entry under `## Unreleased`.
- Leave the CI and Deploy blocks empty. There is no remote and no provider, so
  the project stays local.
- No product behavior ships: no audio, no window, no network call.

## Capabilities

**New Capabilities:** none. `skip_specs: true`, because the product has no
observable behavior yet; the first behavior arrives with the audio path.

**Modified Capabilities:** none.

## Impact

- `AGENTS.md` Project facts and `README.md`: the two files every later session
  reads first.
- `adr/0001-rust-desktop-player.md` and its row in `adr/README.md`.
- `CONVENTIONS.md`, `CHANGELOG.md`, `.editorconfig`, `Cargo.toml`, `Cargo.lock`,
  `src/main.rs`, `tests/fixtures/radio-playlist.m3u8`.
- `docs/decisions.md` is removed. Its settled parts become ADR 0001, and its two
  open questions become the ADR's deferred items. No open decision is lost.
- Process files are untouched: `.agents/skills/`, `scripts/`, `.githooks/`,
  `openspec/config.yaml`.
- Contract another change can break: the four command facts and ADR 0001. A
  change that adds a store, a service or a runtime links this ADR and writes its
  own.

## Routing

0. **Observable behavior.** None. The product does not exist yet; nothing a user
   can see or hear changes. The change moves the repository from template to
   project.
1. **Undoable easily.** Yes. One branch, no data, no published contract, no
   remote. Reverting it restores the template.
2. **Can a machine prove it correct.** Partly, and that is the point. The files
   and commands are checked by `scripts/check-change.sh`, `cargo fmt`, `clippy`,
   `build`, `test`, and the gate hashes. The stack choice is not machine
   provable: a human has to agree that Rust is the right cost. That is why the
   level is L2.
3. **Does anything outside depend on it.** Yes. `AGENTS.md` Project facts and
   `adr/0001-rust-desktop-player.md` become the contract every later change
   reads. This answer and the new runtime take the level to L2.

Level: **L2**, `x-level: L2`, `skip_specs: true`, one ADR gate.

## Answers

The ten interview topics, answered from the human's own words in the 2026-12-09
session and from the plan they wrote into `README.md`.

| # | Topic | Answer |
|---|---|---|
| 1 | What it does | "kind of port from sense of functionality of foobar to listen radio": a Windows player built around a playlist of live stations, foobar2000's information architecture, live per-row metadata, keyboard-first transport. |
| 2 | Who it is for | The human, first. One listener on one Windows machine who wants live stations and not a music library. |
| 3 | What it is not | "a lot of functionality related to offline music not needed at all". Not a port (closed source, all rights reserved). No library database, tag editor, ripper, converter, layout editor, component DLLs, account or telemetry. |
| 4 | Data | Station URLs and `.m3u8` playlists; optional listening history. No personal, financial or regulated data. Runtime files live in the user's profile, never in the repository. Metadata comes from public directories (SomaFM `channels.json`, radio-browser.info). Testing uses an extract of the human's own playlist, `C:/Users/ypyl/mega/radio-playlist.fpl`. |
| 5 | Load | One desktop user, one station at a time, playlists of a few hundred rows. No server and no per-user hosting, so there is no load curve to design for. |
| 6 | Platform | Windows desktop x64. The reference workflow is a foobar2000 window on Windows. |
| 7 | Stack preference | Rust, with `symphonia`, `cpal`, `reqwest` and `m3u8-rs` in the plan. For the UI: "for ui we can use https://github.com/anomalyco/rune". |
| 8 | Where it runs | This machine only. Local, no server, no cloud, no remote. |
| 9 | CI | None yet. No remote exists, so there is nothing for a provider to run against. |
| 10 | Secrets | None. SomaFM lists are public, and radio-browser.info needs no key, only a User-Agent. No `.env`, no CI secrets. |

## Assumptions

Taken instead of an answer, each with the trigger that reopens it.

- **UI toolkit deferred.** `rune` leads, but the first change that draws a window
  picks it against a running audio pipeline. Revisit: M0 plays a stream, or
  rune's pre-release patch set blocks a build.
- **Windows x64 only.** Revisit: the human asks for macOS or Linux, or a required
  crate is unavailable there.
- **Local only, no CI, no deploy.** Revisit: the human creates a remote or names
  a provider. Then the CI block is filled, and the first push runs over
  everything already merged.
- **One user, no accounts, no server.** Revisit: anyone else installs it.
- **Playlist files are the only persistence.** Revisit: favourites or history
  need a store. That is a new L2 decision, not a quiet JSON file.
- **Stable Rust 1.100.0 MSVC.** Revisit: a crate needs nightly, or MSVC is
  replaced by GNU.
- **No credentials for station metadata.** Revisit: a source adds an API key,
  which fills the Secrets fact and the CI secret store.

## Out of scope

Audio decoding and output (M0), any window, HLS, recording, tray and media keys,
packaging, an installer, CI, and every foobar2000 feature on the drop list. The
app does not read `.fpl` yet: the fixture is an extract made by hand, and a
binary-playlist importer would be a change of its own.

## Approval

- Gate: L2 ADR
- Approved by: Yauhen Pyl
- Approved at: 2026-12-09
- Artifact: adr/0001-rust-desktop-player.md sha256:61d45cc1c3d38fb99deeef46be0f335626f8d358736452fcdeeda83b8ac5fbcc
- Artifact: openspec/changes/bootstrap/proposal.md sha256:ab66c2ff4c9bc39789bf47476aa4efa9373f85269aa19cc87fcf15d5579f1878
- Words: "(none)"
