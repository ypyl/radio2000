# The window's title names the station and its track (L1)

## Why

The title bar says `radio2000` from launch to close. In the taskbar and in
Alt-Tab, that is the one place a listener looks to answer "what is this window
playing?" without switching to it, and it is the one place the app says nothing.

The window already knows both halves of the answer. A station's own name is on
its card and in the playlist, and the track title arrives inside the stream,
where the app has been keeping it since the first version: the card stopped
showing it in `station-card-art`, and the command line still prints it.

## What Changes

- While a station plays, the window's title is the station's own name, then the
  track it announced, separated by a middle dot: `Groove Salad · Bonobo -
  Kerala`.
- A station that has announced no track is named on its own: `Groove Salad`.
- While nothing plays, the title stays `radio2000`, so the window is still
  recognisable when it is idle.
- A new track replaces the title; a title the station leaves empty keeps the last
  one, which is what the app already does with the now-playing line.
- The title is cleaned the way every other piece of station text is: control
  characters and line breaks become spaces and the whole title is capped, because
  a track title is untrusted text from the network and it lands in an OS window
  title.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** `playback` gains one requirement: the window's title
names the station and, when there is one, the track.

## Impact

- `src/app.rs`: the title composed from the station and the now-playing line, and
  handed to the window when a station starts, a track arrives, or a station
  stops.
- `src/status.rs`: nothing new; the existing one-line cleaner is reused.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- No file format, no dependency, no network call, and nothing written.

## Routing

0. **Observable behavior.** Yes: the text in the title bar, the taskbar and
   Alt-Tab changes as stations and tracks change. No requirement names the title
   today, so one is added.
1. **Undoable easily.** One commit, nothing written, nothing outside the window.
2. **Can a machine prove it correct.** Yes: the title is a pure function of the
   playing station and the announced track, so a state test can read it for each
   case. The untrusted-text handling is the same cleaner the status line already
   tests.
3. **Does anything outside depend on it.** Nothing. The title is inside the
   window's chrome; no state file, playlist or stream changes.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-11
- Artifact: openspec/changes/window-title/specs/playback/spec.md sha256:6931adb79660ecb8b1728f2e0f90cf75b2b51b04c2d26c45adc7849c4a30a7b3
- Artifact: openspec/changes/window-title/proposal.md sha256:93cd18a3c5bfa992bca63ce18e9f5fc449efae1adbe7dad40862379b860bba1a
- Words: "(none)"
