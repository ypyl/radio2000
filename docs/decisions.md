# Decisions

## Open

### D1: UI framework

Candidates, and what each costs.

| Option | Fit | Cost |
|---|---|---|
| `rune` (anomalyco) | native GPU, own renderer/text/layout; headless PNG render plus element-tree dump, so an agent can verify its own work | pre-release, git-rev pinned, workspace `[patch.crates-io]` forks of `winit`, `wgpu-hal`, `naga`, `parley_engine`, `accesskit_*`; company-run, no PRs; virtualised list support to be checked |
| `egui` | fastest path to a working table, immediate mode, mature | look is plain, retained-state bookkeeping is manual |
| `iced` | Elm-style, mature, good data-driven layouts | more boilerplate than egui, less polished than rune |
| `slint` | best fit for a dense desktop utility with a real table widget | extra DSL, licence nuance for commercial use |

The main widget of this app is a virtualised table. Verify that before adopting anything.

Decision: pending M0, so the framework is chosen against a running audio pipeline
instead of on screenshots.

### D2: decoding fallback

`symphonia` covers MP3, AAC-LC, Vorbis, Opus, FLAC. HE-AAC/SBR is patchy. Decide whether
`ffmpeg` (bindings or subprocess) is a feature flag or a first-class path after testing
the SomaFM `aacp` variants.

## Settled

- **Not a port of foobar2000.** Closed source, all rights reserved, C++, and no
  supported port target. `rust-anything` (record/replay/gate) needs an original to record
  against, so it has nothing to do here. It would fit only if an existing player of ours
  were being converted.
- **Playlists on disk as `.m3u8`**, shared with foobar2000 and VLC.
- **No library database.** A station list is a playlist, not an indexed collection.
- **No telemetry, no account, no network calls except station resolution and metadata.**
