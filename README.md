# radio2000

[![CI](https://github.com/ypyl/radio2000/actions/workflows/ci.yml/badge.svg)](https://github.com/ypyl/radio2000/actions/workflows/ci.yml)

**Looking for the app rather than the code?**
[radio2000's page](https://ypyl.github.io/radio2000/) has the download, how to
start, and the station list.

A radio-stream player for Windows: one small window, a board of the stations you
listen to, and nothing else. No account, no telemetry, no library to index.

Not a port of foobar2000. foobar2000 is closed-source C++ licensed "all rights
reserved", so there is nothing to migrate. What this app copies is the shape of
the job: a playlist of stream addresses as the unit, one line of live information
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

Every station in a playlist is a card, five to a line, in the playlist's order. A
card is a small abstract cover drawn for that station, with the station's own name
in the middle and nothing else written on it.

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

The order is the board's: five to a line, left to right, then down. The list is in
`src/stations.rs`; each station's cover is keyed to the same stream, so a new
station added there needs a cover beside it.

## How to run

The window, on the stations the app carries:

```
cargo run
```

Or on another playlist:

```
cargo run -- --playlist tests/fixtures/radio-playlist.m3u8
```

A release build puts a single binary at `target\release\radio2000.exe`:

```
cargo build --release
```

Every published release carries `radio2000-<version>-windows-x64.zip` on the
[Releases page](https://github.com/ypyl/radio2000/releases): the binary, the
README and the changelog, built by the release workflow from the tag.

SomaFM's stations, with one command:

```
cargo run -- --import somafm
```

It reads SomaFM's channel directory, resolves every channel to a direct stream,
and writes `%APPDATA%\radio2000\somafm.m3u8`, which opens like any other playlist:

```
cargo run -- --playlist "$APPDATA/radio2000/somafm.m3u8"
```

One station, for ten seconds, on the command line:

```
cargo run -- "https://kathy.torontocast.com:1190/stream" --seconds 10
```

Leave out `--seconds` and it plays until the stream ends. `--wav out.wav` writes
what was decoded instead of playing it, which is how a run is checked on a machine
with no sound device.

The command line prints one line at a time: the station, its genre if it
announced one, `MP3 | 128 kbps | 44100 Hz | stereo`, and then a line for each
now-playing update. Those modes print in a development build (`cargo run`); a
release build is a Windows GUI program and opens the board, so run the release to
listen. The window shows the station and the track instead, in its title.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`
are the commands the gate runs.

## Where to start

The playlist opens in a window; a card plays its station, pauses it, and comes
back at live; the playing card is the highlighted one; the title follows the
station and its track; a stream that drops or goes silent is started again; the
window opens on the station and volume you left; and SomaFM's directory imports
into a playlist of its own.

That is the whole app. Search over a station directory, several playlists open at
once, favourites, a tray icon and keyboard transport were considered and are out
of scope: radio2000 stays a playlist player with one board. The UI framework was
chosen against the running pipeline, not before it; see
`adr/0001-rust-desktop-player.md`.

A station's style is still learned from its `icy-genre` header or from SomaFM's
directory and kept between sessions. No card writes it down: the cover carries the
station's character instead.

The test corpus is `tests/fixtures/radio-playlist.m3u8`: 26 live stations extracted
from the foobar2000 playlist this app replaces, in the original order. Its header
records what each entry proved when probed, including the ones that were
unreachable that day. The binary `.fpl` stays outside the repository, and the app
does not read it.

## Why this shape

foobar2000's playlist is a table whose columns are mostly empty for a live stream:
`Artist/album`, `Track no` and `Duration` have nothing to say, and the seek slider
has nothing to seek. The redesign starts from what a stream does know.

| foobar2000 | Here |
|---|---|
| `Title / track artist` | the station's own name, centred on its card |
| `Artist/album` (style) | the cover's colour and motif, one per station |
| `Now playing` | the window title, with the station's name |
| `Codec`, `Bitrate`, sample rate | the command line's status line |
| `#`, sortable columns | the playlist's order, five cards to a line |
| seek slider, elapsed time | not shown: a live stream cannot seek |

The board is the list. The station you are on is shown by the card that stands out,
not by a row highlight, an arrow in a corner, or a column.

## Scope

Keep:

- playlist files as the organising unit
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
| M0 (done) | one station address plays from the CLI, ICY metadata split from audio | the risky part: ICY demux, decode, audio out |
| M1 (done) | `.m3u8` load, a board of station cards, click-to-play and pause, the playing card highlighted | the UX shape |
| M2 (done) | window title, reconnect with backoff, stall detection, volume | survives reality |
| M3 (done) | SomaFM's directory imports into a playlist of its own | the app fills itself |

The list ends there. radio2000 is a playlist player, not a media library, and the
features beyond this point were dropped on purpose rather than deferred.

## Known hazards

- **ICY breaks naive pipelines.** The body interleaves `icy-metaint` audio bytes
  with length-prefixed metadata. Feed that to symphonia directly and it desyncs on
  the first metadata update. Demux first. `reqwest` passes `icy-metaint` through
  as a header.
- **`.m3u8` is ambiguous.** A station list and an HLS manifest look alike. Sniff
  for `#EXT-X-STREAM-INF` and segment URLs, or you will "play" two seconds and
  report success.
- **Reconnect is a feature.** Stations drop at random. Exponential backoff, a retry
  cap, and a line on the card that says what is happening.
- **HE-AAC/SBR support in symphonia is patchy.** Test the real SomaFM variants
  (`mp3-128`, `aac-64`, `aacp-64`) before promising them; keep an ffmpeg decode
  fallback behind a feature flag.
- **Playlist persistence as plain `.m3u8`** so the app and foobar2000 share files.

## Status

The board, playback, pause at live, the window title, the volume rail, the
reconnect and stall handling, and the SomaFM import all work. A release build is
one binary: `target\release\radio2000.exe`, no installer, no side files. GitHub
checks every push to `master` with `cargo fmt --check`, `cargo clippy` and `cargo
test`, and a `radio2000-v*` tag is built and published as a release. Nothing else
is planned; a defect in what is here is the only kind of change this app takes.
