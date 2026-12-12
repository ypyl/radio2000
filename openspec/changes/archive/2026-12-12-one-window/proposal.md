# Opening the app leaves one window (L1)

## Why

Double-clicking `radio2000.exe` opens two windows: the board, and a console titled
with the file's path. The console stays for the whole session. It is not something
the app asks for; it is what Windows does for a program built with the console
subsystem, which the binary is because the same program also listens on the
command line.

A listener sees a terminal they cannot use and did not ask for, and closing it
kills the music.

## What Changes

- The release binary is built as a Windows GUI program, not a console program. It
  has no console window at all: nothing to release, nothing that flashes.
- A debug build keeps the console, so `cargo run`, `--help`, `--import`, `--wav`
  and a one-address listen still print their lines while the app is developed.
  A release opened from a terminal prints nothing; the release is the window.
- The console-release call from the first revision of this change is dropped: a
  GUI program has no console to release.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No requirement promises a console or forbids one;
the window itself is unchanged. The requirement the change leaves intact is
`station-list`'s "The window opens on a station list the app carries", and
`playback`'s "The window's title names what is playing".

## Impact

- `src/main.rs`: the Windows subsystem attribute, for release builds.
- `src/app.rs`: no console call.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- No dependency, no file format, no command-line parsing change.

## Routing

0. **Observable behavior.** Yes, for a person at the machine: a release opens the
   board and nothing else. No requirement moves, because nothing in the specs
   mentions a console.
1. **Undoable easily.** One commit, one attribute.
2. **Can a machine prove it correct.** Yes for the build: the subsystem is a field
   in the PE header, so `dumpbin /headers` on the release exe reads `Windows GUI`.
   That the board appears without a terminal is the same build's behaviour, checked
   once on the running app.
3. **Does anything outside depend on it.** Nothing. The command line keeps working
   in a debug build; the release is not advertised as a terminal tool.

Level **L1**, `x-level: L1`, `skip_specs: true`, one gate on the whole change.

## Approval

- Gate: L1 whole change
- Approved by: Yauhen Pyl
- Approved at: 2026-12-12
- Artifact: openspec/changes/one-window/proposal.md sha256:f0b947be63dc9fde954caff96a33b3b1fd9a424245c3db603bbf6abf018aee9e
- Words: "(none)"