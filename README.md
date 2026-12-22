# radio2000

[![CI](https://github.com/ypyl/radio2000/actions/workflows/ci.yml/badge.svg)](https://github.com/ypyl/radio2000/actions/workflows/ci.yml)

A native Windows radio player whose station list lives on GitHub. It lives in
the notification area, opens a small panel beside the tray with a now-playing
header above a scrollable station list, downloads the published list once at
startup and has a small `Renew` button to fetch it again. It stays tiny: about
**2 MB of private memory idle** in the tray and a **0.30 MiB executable**.

## Memory and size

The app is written in Rust on Windows' own networking, decoders and audio
output, with no bundled runtime, no installer, no account and no telemetry.
Measured on Windows 11 on 2026-12-20 with Performance Monitor on the Rust
thin-native build (after v0.5.0):

| State | Committed private memory | Private working set |
|---|---:|---:|
| Hidden in the notification area, idle | **2.0 MB** | 1.4 MB |
| Panel open, idle | 3.8 MB | 3.0 MB |
| Playing an MP3 stream with the panel open | **7.6 MB** | 6.3 MB |
| Playing an AAC stream with the panel open | 8.4 MB | 7.2 MB |

- The Rust build's executable is **318 KB** (0.30 MiB).
- Task Manager's total working set is larger (12-36 MB) because it counts
  shared Windows system DLLs; the figures above are the app's own private
  memory (`\Process(radio2000)\Private Bytes` and `Working Set - Private`).
- For comparison, the previous Rust build shipped a ~45 MB executable and used
  ~50 MB of committed private memory while playing (2026-12-20, measured on the
  0.3.0 release).

<img src="docs/screenshot.png?v=6" alt="radio2000 popup showing Groove Salad playing above the station list with a circular volume dial in the header" width="340">

## What it does

- Start it and it sits hidden in the notification area with no taskbar button.
- Left-click the tray icon to open or close the panel beside the tray.
  Right-click for `Play/Pause` and `Quit`.
- The top header names the current or remembered station over its own cover
  art, with the stream's track title and status when there is one. Click the
  header to pause or resume the station in it.
- Below it, every carried station is a row with its own two-colour wash,
  geometric motif and ink on the cover. Click a row to switch to that station;
  click the playing row again to pause or resume at live.
- The station list is published in `stations.txt` on GitHub and fetched once
  at startup in the background. Two small icon buttons in the top-right corner
  of the header refresh it and close the panel: `Renew` (chasing arrows) and
  `Close` (an X). `Renew` shows a check mark when updated or an exclamation mark
  when renewal failed. The last good downloaded list is cached in the user's
  profile; the built-in list is the fallback when GitHub is unreachable.
  Stations added without hand-picked art get generated covers.
- A circular volume dial sits inside the now-playing header: an arc in the
  header station's accent colour on a slate ring, with the percentage in the
  centre (amber when no station is remembered). Click or drag around it to set
  the volume; the wheel over the header, or `+` / `-`, changes the volume with
  a temporary `Volume N%` readout. The wheel over the list scrolls it.
- Escape, a second tray click or a click outside the panel closes it and lets
  the outside click reach what is under it.
- The tray icon's tooltip names the playing station and track. Track titles
  come from the stream's ICY metadata. A dropped stream retries with backoff;
  a silent stream or stalled sound device is treated as dropped.
- Keyboard: Tab moves through the header, the station list and the volume
  dial; Up and Down move through rows, Enter or Space activates, and `+` / `-`
  changes volume. On the dial, the arrow keys adjust the volume and Home/End
  set full/silent. UI Automation exposes the header and rows as buttons and the
  dial as a slider with names, roles, states, values and bounds.
- On the next start, the last station and volume return. It starts silent on
  the last station; nothing plays until you ask.
- A single session log is written to `%LOCALAPPDATA%\radio2000\radio2000.log`
  with UI commands, stream connects, decoder and output events, retries and
  drops for troubleshooting.

The state file is `%APPDATA%\radio2000\state.conf`, with `station=` and
`volume=` lines. Old `style=` lines from earlier versions are ignored. The
downloaded station list is cached beside it as
`%APPDATA%\radio2000\stations.txt`.

## Stations

| | | |
|---|---|---|
| Size Radio | CINEMIX Radio | Dance FM |
| freeCodeCamp.org Code Radio | Generation Dance Radio | Groove Salad |
| Dance Wave! | Free Rock | RadioBOSS Stream |
| Left Coast 70s | Deep Space One | Drone Zone |
| Space Station Soma | DEF CON Radio | ThistleRadio |
| Folk Forward | Fluid | Suburbs of Goa |
| Heavyweight Reggae | Illinois Street Lounge | Mission Control |
| Chillits Radio | Metal Detector | Black Rock FM |
| Boot Liquor | Xmas in Frisko | |
| Radio Paradise Main Mix | Radio Paradise Mellow Mix | FIP |
| FIP Jazz | Radio Swiss Classic | NTS 1 |
| KEXP | WFMU Freeform | SomaFM Lush |
| SomaFM Beat Blender | SomaFM Underground 80s | |

The published list lives at
`https://raw.githubusercontent.com/ypyl/radio2000/main/stations.txt`: a UTF-8
text file with one `Name | URL` line per station; blank lines and lines starting
with `#` are ignored. It accepts HTTP and HTTPS stream addresses, up to 200
stations and 64 KiB. The app embeds a build-time copy of the published list as
its offline fallback, and the hand-picked covers for the original stations live
in `covers.txt`. No station file is imported at runtime beyond this download and
its cache.

## Build and run

Requirements: Windows 10 or 11 x64, Rust 1.100 stable (the MSVC target
`x86_64-pc-windows-msvc`, with rustfmt and clippy) and Visual Studio Build Tools
with the MSVC linker and Windows SDK (MSVC 14.44 used here). No third-party
runtime and no other package manager.

```powershell
powershell.exe -NoProfile -File scripts/build.ps1
powershell.exe -NoProfile -File scripts/test.ps1
target\release\radio2000.exe
```

`scripts/build.ps1 -Check` runs `cargo fmt --check` and clippy with warnings as
errors without linking the app. `RADIO2000_VERSION` sets the version resource
through `build.rs`; a local build defaults to `0.0.0`. Releases are zipped as
`radio2000-<version>-windows-x64.zip` by the release workflow.

The app uses Windows' own WinHTTP, Media Foundation MP3/AAC decoders and WASAPI.
Standard Windows 10/11 editions include them; Windows N editions need the Media
Feature Pack. The executable is not code-signed, so Windows may ask for
confirmation on first run. There is no account and no telemetry; the app makes
one HTTPS request to GitHub at startup and one each time you press `Renew`.

## Where the code lives

- `src/appcore.rs`: embedded station list and cover resolution, runtime list
  access, state file, text cleaning, ICY demux, MP3/AAC frame headers, retry,
  volume mapping, layout, placement and app state.
- `src/stations.rs`: published station list parser and validation, WinHTTP
  download, generated covers and the profile cache.
- `stations.txt` and `covers.txt`: published station list and the hand-picked
  covers keyed by station address, both embedded at build time.
- `src/audio.rs`: WinHTTP streaming, Media Foundation decoder and WASAPI sink.
- `src/render.rs`: GDI+ drawing of the header, station covers and scrollbar into
  the layered popup.
- `src/main.rs`: tray icon, popup window, input, timers and commands.
- `src/accessibility.rs`: UI Automation provider for the header and station rows.
- `src/log.rs`: the single per-session diagnostic log.
- `src/tests.rs`: unit, fixture decode, offscreen render, accessibility, retry
  and log checks; set `RADIO_LIVE_TEST=1` to include a live stream smoke test.

The thin native Rust stack keeps only the pinned Microsoft API bindings, with
no bundled runtime and no third-party HTTP, decoder or UI crate.
