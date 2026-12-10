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
- SomaFM answers 403 to a user agent with `radio` immediately followed by a
  digit: `radio2000`, `myradio2000`, `radio2001` and `radio2000x` were refused,
  while `radio-2000/0.0.0`, `foobar2000/2.26.3`, `VLC/3.0.21` and an empty one
  answered 200 (2026-12-09, ten user agents against
  `ice6.somafm.com/groovesalad-128-mp3`). The player sends `radio-2000/<version>`.
- AAC decode works with symphonia's `aac` feature (2026-12-09): Dance FM at
  `stream.zeno.fm/cygwwun7a5zuv` decodes as AAC-LC 44100 Hz stereo for six
  seconds, and 101.ru at `pub0102.101.ru:8443/stream/personal/aacp/64/261635`
  decodes as HE-AAC at 22050 Hz mono. The Opus fixture is refused with the
  sentence that names MP3 and AAC.
- `icy-metaint` differs per station: SomaFM Groove Salad sends 45000, CINEMIX
  32768, RadioBOSS 16000 (2026-12-09, response headers). The reader takes it from
  the header, so no constant in the code may assume one.

## Environment

- The window uses `rune` pinned to the git revision
  `33af7c2290fb32f2d79b39f0db40615820032426`, with the nine `[patch.crates-io]`
  entries at the same revision (2026-12-09, `cargo build` with no unused-patch
  warning). A bump moves the pin and the patch list together.
- The window renders without a screen inside `cargo test`: `rune::Runtime` runs
  the view and reports the frame's labels through its accessibility tree, so a
  test reads the text the window drew (2026-12-10, the library test
  `the_window_draws_the_line_it_was_given`). A debug build runs the twenty
  library tests, one of which renders a frame, in 0.10 s (2026-12-10,
  `cargo test --lib`).

- SomaFM's directory holds 51 channels and the import resolved all 51
  (2026-12-10, `radio2000 --import somafm` printed `wrote 51 of 51 stations`).
  The addresses it resolves to are `https://iceN.somafm.com/<id>-<rate>-mp3`, and
  the first, Beat Blender, played for three seconds at MP3 128 kbps 44100 Hz
  stereo with a now-playing title (2026-12-10, `--seconds 3 --wav`).
- `icy-genre` is not universal: CINEMIX sends `Soundtracks`, 101.ru `varios`,
  RadioBOSS `Other`, and Dance FM and freeCodeCamp Code Radio send none
  (2026-12-10, the command line's `genre:` line for each). SomaFM's
  `channels.json` carries a `genre` per channel, so an import fills all 51.
- `radio-browser.info` has a station record per stream URL with `tags`, served
  by `GET /json/stations/byurl?url=<encoded address>` on a directory host from
  `all.api.radio-browser.info`. On 2026-12-10 `de1` and `de2` answered `no
  available server` and `nl1` and `at1` answered nothing, so nothing may depend
  on it yet; the station-search change is where it belongs.

- `channels.json` is about 58 KB and its playlist addresses live on
  `api.somafm.com`. Each `.pls` lists four mirrors and `File1` is served, so the
  first one is enough (2026-12-10, fetched both documents by hand).

- Building the tests at cargo's default sixteen jobs peaks at 71.7 GB of commit
  against a 75.7 GB virtual-memory total, and `cargo test` then fails with
  `found invalid metadata files for crate rune` or `the paging file is too
  small`. Four jobs peak at 37.4 GB and take the same 75 s, eight jobs at
  51.1 GB and the same 75 s, sixteen at 156 s (2026-12-10, `cargo test --no-run`
  after `cargo clean -p radio2000`, a 250 ms commit sampler). `.cargo/config.toml`
  therefore caps the build at four jobs.

- The dev build carries line tables only, not full debug info: that halves the
  linking phase (`cargo test --no-run` 70 s to 32 s), drops the peak commit from
  37.6 GB to 30.2 GB, and takes the debug files in `target/debug` from 6.34 GB to
  1.79 GB with the largest `.pdb` at 339 MB instead of 700 MB. A cold rebuild
  with the new profile took 264 s and peaked at 31.0 GB (2026-12-10, four jobs,
  a 250 ms commit sampler). Panics still name `file:line`; a debugger has no
  local variables (2026-12-10, `rustc -C debuginfo=line-tables-only` on a
  three-line program with an out-of-bounds index).

- The GPU renderer costs about 50 MB of private bytes for this window: 69.3 MB
  with 26 stations against 19.6 MB on rune's CPU renderer, on the same build and
  playlist, and the row count barely moves either number (0 stations 56.1 MB,
  51 stations 69.2 MB). The audio path on its own costs 7.2 MB (2026-12-10,
  `Get-Process` private bytes sampled every 1.5 s).
- The app playing a station sits at 24.5 MB of private bytes and 49.2 MB of
  working set in a release build (debug: the same private bytes, 68.5 MB of
  working set), against foobar2000's 20.7 MB and 54.3 MB while it played radio
  (2026-12-10, the listener's Process Explorer window). The remaining gap is the
  HTTP and TLS stack and the decoder, not the window.

## Generated files

- `Cargo.lock` is written by cargo and committed on purpose: this is a binary,
  so the lock is the build record.
- `/target/` is build output and is ignored.
