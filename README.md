# radio2000

A radio-stream player for Windows that keeps the parts of foobar2000 that matter for
listening to live streams, and drops everything else.

Not a port. foobar2000 is closed-source C++ licensed "all rights reserved", so there is
nothing to migrate. This is a new app whose *information architecture* is copied: a
playlist-centric list of stations, columns you can sort, live per-row metadata,
keyboard-first transport, small footprint, no account, no telemetry.

Reference screenshot: `docs/reference/foobar2000-radio-playlist.png`.

## How to run

The window, on a playlist:

```
cargo run -- --playlist tests/fixtures/radio-playlist.m3u8
```

The stations are cards, five to a line, each with an abstract cover of its own and
the station's name alone in the middle. Press a card to play that station; press
it again to pause, and once more to come back at live. The playing card carries a
ring and a `▶`; a paused, reconnecting or failed station keeps one short line
under its name. The volume is the vertical rail on the right: click it or drag
it. A station's style is still learned from its `icy-genre` header or its
directory and kept between sessions, though no card writes it down.

A station that drops is started again after a second, then with a longer wait
each time, up to five attempts; the line says `reconnecting in 4s (attempt 3)`
while it waits. A station that keeps its connection open and sends nothing for
ten seconds counts as dropped, so dead air becomes a retry instead of silence.

Pause silences the station without dropping it; Play comes back at live rather
than where it stopped. The rail sets the volume from silent to full, and the
volume stays when you change station and when you start the app again.

A station that sends a rate or a channel count the sound device does not offer,
such as 101.ru's 22050 Hz mono, is converted to the device's own format instead
of being refused.

Close the app and open it again and the station you had selected is selected,
still silent. That is the whole of what it remembers, in
`%APPDATA%\radio2000\state.conf`.

The window's layout and its text are checked without a screen: the tests render
a frame and read the rows and the labels out of it, so `cargo test` covers the
window. Its icon lives in `assets/icon/`, with the script that draws it.

SomaFM's stations, with one command:

```
cargo run -- --import somafm
```

It reads SomaFM's channel directory, resolves every channel to a direct stream,
and writes `%APPDATA%\radio2000\somafm.m3u8`, which opens like any other
playlist:

```
cargo run -- --playlist "$APPDATA/radio2000/somafm.m3u8"
```

One station, for ten seconds, on the command line:

```
cargo run -- "https://kathy.torontocast.com:1190/stream" --seconds 10
```

Leave out `--seconds` and it plays until the stream ends. `--wav out.wav` writes
what was decoded instead of playing it, which is how a run is checked on a
machine with no sound device.

The status lines are the foobar2000 idiom: station and genre from the headers,
then `MP3 | 128 kbps | 44100 Hz | stereo`, then one line per now-playing update.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`
are the commands the gate runs.

## Where to start

M0, M1 and M2 are in place, and M3 is under way: a playlist opens in a window,
the selected station plays, the rows carry the station's own titles, the window
says what is playing, a stream that drops or goes silent is started again, the
window opens on the station and sort you left, and SomaFM's directory imports
into a playlist of its own. The next steps are station search over
radio-browser.info, several playlists open at once, and a favourites list that
survives a restart. The UI framework was chosen against the running pipeline,
not before it; see `adr/0001-rust-desktop-player.md`.

The test corpus is `tests/fixtures/radio-playlist.m3u8`: 26 live stations
extracted from the foobar2000 playlist this app replaces, in the original order.
Its header records what each entry proved when probed, including the ones that
were unreachable that day. The binary `.fpl` stays outside the repository, and
the app does not read it yet.

## Why this shape

The original workflow is a playlist of stream URLs, mostly SomaFM, with a transport bar,
a volume slider and a status line. In foobar2000 the `Artist/album`, `Track no` and
`Duration` columns are permanently empty for streams, and the seek slider has nothing to
seek. Those are the seams the redesign lives in.

| foobar2000 column | Here | Note |
|---|---|---|
| `#` | `#` | |
| `Playing` | `Playing` | marker on the active row |
| `Artist/album` | `Style` | what the station plays, from its `icy-genre` or its directory |
| `Track no` | `Codec` | MP3 / AAC / Opus |
| `Title / track artist` | `Station` + `Now playing` | `Now playing` streams live from ICY |
| `Duration` | `Bitrate` | kbps, parsed from the stream |
| seek slider | buffer / latency meter | live streams cannot seek |

Status line keeps the foobar2000 idiom: `MP3 | 128 kbps | 44100 Hz | stereo | 01:04:11`
(elapsed listening time, not track time).

## Scope

Keep:

- playlist files as the organising unit, several playlists open at once
- sortable, configurable columns, live updates in `Now playing`
- keyboard-first transport, media keys, tray
- small binary, no installer ceremony, no telemetry

Drop:

- library database and scanner, tag editor, Properties dialog
- ripper, converter, File Operations, Encoder Pack
- ReplayGain (streams carry no gain tags), gapless engine
- full codec matrix: MP3, AAC/ADTS, Vorbis, Opus, FLAC-in-ogg only
- Layout Editing Mode and the theming engine: one good layout, not an UI toolkit
- component DLL model; replaced by a `StationSource` trait plus cargo features
- CD audio, Explorer integration, UPnP output (possible later extra)

## Architecture

`ARCHITECTURE.md` holds the C4 context and container views: what the app is made
of, what it talks to, and where each part lives. It is the map. `adr/` holds the
decisions behind it, and `openspec/specs/` holds what it promises. `DESIGN.md`
holds the window's visual language: the colour roles, the two button kinds and
the rules every control follows.

## Milestones

| Step | Deliverable | Proves |
|---|---|---|
| M0 (done) | one station address plays from the CLI, ICY metadata split from audio | the risky part: ICY demux, decode, audio out |
| M1 (done) | `.m3u8` load, table UI, click-to-play, next/prev, live `Now playing` | the UX shape |
| M2 (done) | status line, reconnect with backoff, stall detection | survives reality |
| M3 | SomaFM import, radio-browser search, multiple playlists, favourites, persistence | daily driver |
| M4 | tray, media keys, HLS fallback, stream recording | polish |

Expected size: 3k to 5k lines.

## Known hazards

- **ICY breaks naive pipelines.** The body interleaves `icy-metaint` audio bytes with
  length-prefixed metadata. Feed that to symphonia directly and it desyncs on the first
  metadata update. Demux first. `reqwest` passes `icy-metaint` through as a header.
- **`.m3u8` is ambiguous.** A station list and an HLS manifest look alike. Sniff for
  `#EXT-X-STREAM-INF` and segment URLs, or you will "play" two seconds and report success.
- **Reconnect is a feature.** Stations drop at random. Exponential backoff, a retry cap,
  and a `stalled` row state.
- **HE-AAC/SBR support in symphonia is patchy.** Test the real SomaFM variants
  (`mp3-128`, `aac-64`, `aacp-64`) before promising them; keep an ffmpeg decode fallback
  behind a feature flag.
- **Playlist persistence as plain `.m3u8`** so the app and foobar2000 share files.

## Status

M1 works: a playlist opens in a window, selecting a station plays it, the
playing row follows the station's title, and sorting and next/previous keep the
selection. Reconnect and the station directory are next.
