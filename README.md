# radio2000

[![CI](https://github.com/ypyl/radio2000/actions/workflows/ci.yml/badge.svg)](https://github.com/ypyl/radio2000/actions/workflows/ci.yml)

**Looking for the app rather than the code?**
[radio2000's page](https://ypyl.github.io/radio2000/) has the download, how to
start, and the station list.

A radio-stream player for Windows: one small window, a board of the stations you
listen to, and nothing else. No account, no telemetry, no library to index.

Not a port of foobar2000. foobar2000 is closed-source C++ licensed "all rights
reserved", so there is nothing to migrate. What this app copies is the shape of
the job: a list of stream addresses as the unit, one line of live information
about what is playing, a volume control, and a small binary that starts at once.

Reference screenshot of the workflow this replaces:
`docs/reference/foobar2000-radio-playlist.png`.

![radio2000's board: 27 station cards, each an abstract cover, with Groove Salad highlighted and its track in the window title](docs/screenshot.png)

## Download

The latest release is on the
[Releases page](https://github.com/ypyl/radio2000/releases/latest). Take
`radio2000-<version>-windows-x64.zip`, extract it, and run `radio2000.exe`. It is
a Windows x64 binary; nothing else is needed, and it opens on the 27 stations it
carries.

## What it is

Every station the app carries is a card, in its list's order. Every card is the
same size: as many as fit sit on a line, the rest wrap to the next, and the
board scrolls when the window is too short for them. A card is a small abstract
cover drawn for that station, with the station's own name in the middle and
nothing else written on it.

Press a card to play that station, press it again to pause, and press once more to
come back at live. The card that is playing is the one card at full strength; the
rest of the board is drawn at 70 per cent and the playing card keeps a ring. A
station that is paused, being retried or has failed keeps one short line under
its name.

The window's title says what is playing: the station's name and the track the
stream announced, for example `Groove Salad · Bonobo - Kerala`. While nothing
plays it says `radio2000`, so the window is still recognisable in the taskbar.

The volume is a vertical rail down the right edge. Its number is a position on a
tapered scale, not a share of loudness: the first step plays at 0.0009 amplitude,
the top of the rail at half amplitude, and the positions between follow the
square. It stays where you leave it.

A station that drops is started again after a second, then with a longer wait each
time, up to five attempts; the card says `reconnecting in 4s (attempt 3)` while it
waits. A station that keeps its connection open and sends nothing for ten seconds
counts as dropped, so dead air becomes a retry instead of silence.

Pause silences the station without dropping it; Play comes back at live rather
than where it stopped.

A station that sends a rate or a channel count the sound device does not offer,
such as 101.ru's 22050 Hz mono, is converted to the device's own format instead of
being refused.

Close the app and open it again: the station you had selected is selected, still
silent, and the volume is where you left it. That is the whole of what it
remembers, in `%APPDATA%\radio2000\state.conf`.

The window's layout and its text are checked without a screen: the tests render a
frame and read what it drew, so `cargo test` covers the board. Its icon lives in
`assets/icon/`, with the script that draws it.

## Stations

The app carries 27 stations and opens on them with no arguments. Every one of them
plays music without commercial breaks.

| | | |
|---|---|---|
| Size Radio | CINEMIX Radio | Dance FM |
| freeCodeCamp.org Code Radio | Generation Dance Radio | Groove Salad |
| Dance Wave! | Free Rock | RadioBOSS Stream |
| Left Coast 70s | Deep Space One | Drone Zone |
| Space Station Soma | DEF CON Radio | ThistleRadio |
| Folk Forward | The Trip | Fluid |
| Suburbs of Goa | Heavyweight Reggae | Illinois Street Lounge |
| Mission Control | Chillits Radio | Metal Detector |
| Black Rock FM | Boot Liquor | Xmas in Frisko |

The order is the board's: left to right, then down. The list is in
`src/stations.rs`; each station's cover is keyed to the same stream, so a new
station added there needs a cover beside it.

## How to run

The window, on the stations the app carries:

```
cargo run
```

The app takes no arguments: it opens the board and that is the whole program.

A release build puts a single binary at `target\release\radio2000.exe`:

```
cargo build --release
```

Every published release carries `radio2000-<version>-windows-x64.zip` on the
[Releases page](https://github.com/ypyl/radio2000/releases): the binary, the
README and the changelog, built by the release workflow from the tag.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`
are the commands the gate runs.

## Where to start

The board opens in a window; a card plays its station, pauses it, and comes back at
live; the playing card is the highlighted one; the title follows the station and
its track; a stream that drops or goes silent is started again; the window opens on
the station and volume you left.

That is the whole app. Search over a station directory, several lists open at
once, favourites, a tray icon and keyboard transport were considered and are out of
scope: radio2000 is one board of the stations it carries. So are the command line,
the SomaFM import and playlist files, which have left the program; the list is
`src/stations.rs`. The UI framework was chosen against the running pipeline, not
before it; see `adr/0001-rust-desktop-player.md`.

A station's style is still learned from its `icy-genre` header and kept between
sessions. No card writes it down: the cover carries the station's character
instead.

The list was built from the foobar2000 playlist this app replaced, station by
station, and the addresses were checked against the streams. The binary `.fpl`
stays outside the repository.

## Why this shape

foobar2000's playlist is a table whose columns are mostly empty for a live stream:
`Artist/album`, `Track no` and `Duration` have nothing to say, and the seek slider
has nothing to seek. The redesign starts from what a stream does know.

| foobar2000 | Here |
|---|---|
| `Title / track artist` | the station's own name, centred on its card |
| `Artist/album` (style) | the cover's colour and motif, one per station |
| `Now playing` | the window title, with the station's name |
| `Codec`, `Bitrate`, sample rate | not shown: the card carries only the station's name |
| `#`, sortable columns | the list's order, one card size |
| seek slider, elapsed time | not shown: a live stream cannot seek |

The board is the list. The station you are on is shown by the card that stands out,
not by a row highlight, an arrow in a corner, or a column.

## Scope

Keep:

- a list of stations the app carries
- a board of station cards, each with its own cover
- live track information in the window title
- small binary, no installer ceremony, no telemetry

Drop:

- library database and scanner, tag editor, Properties dialog
- ripper, converter, File Operations, Encoder Pack
- ReplayGain (streams carry no gain tags), gapless engine
- full codec matrix: MP3, AAC/ADTS, Vorbis, Opus, FLAC-in-ogg only
- Layout Editing Mode and the theming engine: one good layout, not a UI toolkit
- component DLL model; replaced by a `StationSource` trait plus cargo features
- CD audio, Explorer integration, UPnP output (possible later extra)

## Architecture

`ARCHITECTURE.md` holds the C4 context and container views: what the app is made
of, what it talks to, and where each part lives. It is the map. `adr/` holds the
decisions behind it, and `openspec/specs/` holds what it promises. `DESIGN.md`
holds the window's visual language: the colour roles, the cover table, and the
rules the card states follow.

## Milestones

| Step | Deliverable | Proves |
|---|---|---|
| M0 (done) | one station's audio plays, ICY metadata split from the audio | the risky part: ICY demux, decode, audio out |
| M1 (done) | a board of station cards, click-to-play and pause, the playing card highlighted | the UX shape |
| M2 (done) | window title, reconnect with backoff, stall detection, volume | survives reality |

The list ends there. radio2000 is a station player, not a media library, and the
features beyond this point were dropped on purpose rather than deferred.

## Known hazards

- **ICY breaks naive pipelines.** The body interleaves `icy-metaint` audio bytes
  with length-prefixed metadata. Feed that to symphonia directly and it desyncs on
  the first metadata update. Demux first. `reqwest` passes `icy-metaint` through
  as a header.
- **Reconnect is a feature.** Stations drop at random. Exponential backoff, a retry
  cap, and a line on the card that says what is happening.
- **HE-AAC/SBR support in symphonia is patchy.** Test the real SomaFM variants
  (`mp3-128`, `aac-64`, `aacp-64`) before promising them; keep an ffmpeg decode
  fallback behind a feature flag.

## Status

The board, playback, pause at live, the window title, the volume rail, and the
reconnect and stall handling all work. A release build is one binary:
`target\release\radio2000.exe`, no installer, no side files, no console. GitHub
checks every push to `master` with `cargo fmt --check`, `cargo clippy` and `cargo
test`, and a `radio2000-v*` tag is built and published as a release. Nothing else
is planned; a defect in what is here is the only kind of change this app takes.
