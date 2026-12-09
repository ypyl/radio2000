# Changelog

One entry per user-facing change, newest first, under `## Unreleased`. The rules
are in `AGENTS.md` under **Versions and changelog**.

## Unreleased

- **SomaFM stations play.** The player named itself in a way that SomaFM refuses,
  so the stations that matter most answered with an error. They now play, and a
  test keeps the name out of the blocked shape.

- **One station plays from the command line.** Give the app a station address and
  it plays it, showing the station's name, codec, bitrate and sample rate, and
  replacing the now-playing line as the station announces new tracks. It stops at
  a duration you give it or when the stream ends, and an address that cannot be
  reached is reported in one line. There is no window yet.

- **The project is set up.** radio2000 now builds with cargo, and the repository
  records its stack, its commands and its conventions. Nothing plays audio yet:
  the first change adds the stream, decode and output path.
