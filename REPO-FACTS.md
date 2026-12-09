# Repo facts

Operational facts confirmed in this repository. Not instructions. A fact names
its evidence, and it is removed when the repository contradicts it.

Rules:

- A fact is recorded with the evidence that produced it: what was tried, what
  happened, and the date. One run is enough here. Two confirmations are needed
  before a fact becomes a rule, or moves to Project facts.
- A fact never overrides `AGENTS.md`, a spec, or a gate. If it would, it is a
  decision, not a fact.
- A stable command moves to `AGENTS.md` Project facts and leaves this file.
- Keep this file under about 80 lines. Prune before adding.

## Commands

The four build commands live in `AGENTS.md` Project facts. Nothing else is
confirmed yet.

## Environment

- Rust is stable 1.100.0 on `x86_64-pc-windows-msvc`, with rustfmt 1.11.0 and
  clippy 0.1.100 installed (2026-12-09, `rustc --version`, `cargo --version`).
- The test corpus `C:/Users/ypyl/mega/radio-playlist.fpl` holds 26 unique stream
  URLs, 18 of them SomaFM, plus 13 station homepages and an `example.com`
  placeholder (2026-12-09, extracted while writing
  `tests/fixtures/radio-playlist.m3u8`). The binary file stays outside the
  repository.
- CINEMIX Radio at `https://kathy.torontocast.com:1190/stream` answered 200 with
  `audio/mpeg`, `icy-br: 128`, `icy-metaint: 32768`, and played for four seconds
  on 2026-12-09. It is the station the manual check uses while SomaFM refuses
  this machine.
- The default output device is WASAPI at 48000 Hz stereo by default, and accepts
  a 44100 Hz two-channel `f32` stream, which is what the player asks for
  (2026-12-09, a cpal probe and a live three-second run).
- SomaFM's ice streams answered 403 to this machine while `somafm.com` answered
  200 (2026-12-09, curl request to `ice6.somafm.com/groovesalad-128-mp3`). The
  SomaFM entries are reachable in principle, not reachable from here today.

## Generated files

- `Cargo.lock` is written by cargo and committed on purpose: this is a binary,
  so the lock is the build record.
- `/target/` is build output and is ignored.
