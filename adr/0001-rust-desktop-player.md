# 0001. Rust desktop app for Windows, playlists on disk

- Status: Accepted
- Date: 2026-12-09

## Context

The starting point is a foobar2000 playlist of live radio streams, mostly
SomaFM, with a transport bar, a volume slider and a status line. foobar2000 is
closed-source C++ under an "all rights reserved" licence, so there is no source
to port and nothing to record against. What moves is the information
architecture: a playlist of stations, sortable columns, live per-row metadata,
keyboard-first transport, no account and no telemetry.

The person who asked for it wants a small native Windows tool, written in Rust,
with a UI an agent can verify without a human driving the window. The stack has
to be cheap to run on one developer machine, and every command at the gate has to
work there.

## Decision

We will build radio2000 as a single-binary Rust desktop application for Windows
x64 on the stable MSVC toolchain, decoding with `symphonia`, writing to the
sound device through `cpal`, streaming over HTTP with `reqwest`, and keeping
`.m3u8` playlist files on disk as the only persistence. No server, no database,
no account, no telemetry, no cloud. The UI toolkit is deliberately not chosen
here: the first change that draws a window picks it against a running audio
pipeline, with `rune` as the leading candidate.

## Consequences

- The gate runs on cargo: format, clippy, build and test need nothing but the
  Rust toolchain, so the machine half of the contract is fast and local.
- The risky part is isolated in the first change: ICY demuxing plus decode plus
  audio output, CLI only, before any UI exists.
- Windows x64 only for now. A second platform is a change of its own, not a flag.
- The UI decision is deferred once, with a trigger (M0 plays a stream), so it
  cannot drift into "we never decided".
- A store, a service or a new runtime is a new L2 decision. Playlist files are
  the boundary: favourites and history need their own ADR, because they add a
  store.
- Local only means no remote, no CI run and no deploy. The first push later runs
  over everything already merged.

## Alternatives

- **Port foobar2000 with rust-anything.** Rejected: closed-source C++, and C++
  is not a language the migration tool supports. There is no original behaviour
  to record or replay.
- **.NET 10 with WinUI or Avalonia.** Rejected: a fine stack, but the audio path
  becomes P/Invoke wrappers or an ffmpeg dependency, and the human asked for
  Rust.
- **TypeScript with Tauri.** Rejected: brings a webview and a second runtime to
  a tool whose point is a small native binary.
- **C++ with Qt.** Rejected: rebuilds the thing being replaced, and C++ is the
  wrong choice for agent-written, test-first code here.
- **Python with a toolkit binding.** Rejected: packaging and audio binding
  quality, for no gain over Rust.
- **UI toolkit at bootstrap.** Deferred. `rune` (native GPU, headless PNG render
  for agent verification, pre-release with a git pin and a workspace patch set
  for forked winit/wgpu crates), `egui` (mature, fastest to a table, plain look),
  `iced` (mature Elm-style, more boilerplate), `slint` (best fit for a dense
  table, extra DSL). None is chosen before there is audio to drive.
