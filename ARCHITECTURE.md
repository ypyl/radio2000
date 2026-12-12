# Architecture

Last verified: 2026-12-10, at the `feat` commit of `02-somafm-import`. Update the
date and the commit with every L2 or L3 change that adds or removes a container,
a store, an external system, or a trust boundary.

radio2000 is one Windows desktop program that plays radio streams: it reads a
playlist the listener keeps, streams a station over HTTP or ICY, decodes it, and
writes it to the sound device. It has no account, no server, and no telemetry. It
can also fill a playlist from a public station directory.

## Context

```mermaid
flowchart LR
  listener(["Person: Listener"])

  system["Software system: radio2000"]

  streams["External system<br/>Station streams"]
  directory["External system<br/>SomaFM directory"]

  listener -->|"Opens a playlist, picks a station, imports a directory"| system
  system -->|"Streams over HTTPS, reads ICY metadata"| streams
  system -->|"Fetches channels.json and a .pls per channel"| directory

  classDef person fill:#08427B,color:#fff,stroke:#052E56
  classDef system fill:#1168BD,color:#fff,stroke:#0B4884
  classDef external fill:#999999,color:#fff,stroke:#666666,stroke-dasharray:5 5

  class listener person
  class system system
  class streams external
  class directory external
```

The playlist file is the listener's own file, not an element of the system: the
app reads it at start and never writes it.

## Container

```mermaid
flowchart TB
  listener(["Person: Listener"])

  subgraph radio2000["radio2000"]
    app["Desktop player<br/>one process"]
  end

  state[("State<br/>%APPDATA%/radio2000/state.conf")]
  imported[("Imported playlist<br/>%APPDATA%/radio2000/somafm.m3u8")]

  streams["External system<br/>Station streams"]
  directory["External system<br/>SomaFM directory"]
  device["External system<br/>Sound device"]

  listener -->|"Key, mouse"| app
  app -->|"Reads and writes the state"| state
  app -->|"Writes on import, reads on open"| imported
  app -->|"HTTPS, ICY"| streams
  app -->|"HTTPS"| directory
  app -->|"WASAPI"| device

  classDef person fill:#08427B,color:#fff,stroke:#052E56
  classDef container fill:#438DD5,color:#fff,stroke:#2E6295
  classDef store fill:#438DD5,color:#fff,stroke:#2E6295
  classDef external fill:#999999,color:#fff,stroke:#666666,stroke-dasharray:5 5

  class listener person
  class app container
  class state store
  class imported store
  class streams external
  class directory external
  class device external
```

## Legend

| Shape | C4 element |
|---|---|
| `(["..."])` | Person |
| `["..."]` | Software system, or container inside the boundary |
| `[("...")]` | Data store |
| Dashed `["..."]` | External system |

## Containers and stores

| Element | Responsibility | Path | Technology |
|---|---|---|---|
| Desktop player | Reads the playlist, shows the board of station cards, runs the play loop, decodes, writes audio, imports a directory | `src/main.rs`, `src/app.rs`, `src/list.rs`, `src/player.rs`, `src/stream.rs`, `src/icy.rs`, `src/engine.rs`, `src/sink.rs`, `src/somafm.rs` | Rust 2024, `rune` for the window, `symphonia` to decode, `cpal` for output, `reqwest` for the stream and the directory, `serde_json` for the directory document |
| State | The station that was selected, the volume, and the style of every station the app has learned, between sessions | `%APPDATA%\radio2000\state.conf` | Line file, `key=value`, ADR 0004 |
| Imported playlist | The stations an import wrote, opened like any playlist | `%APPDATA%\radio2000\somafm.m3u8` | Extended M3U |

The window, the audio worker thread, and the decoder are inside the one process
and are not containers of their own. A second process appears only if the app
ever needs out-of-process decoding, which nothing asks for today.

## Open questions

None. Station search, several playlists, favourites, a tray icon and media keys
were considered and are out of scope: the app is a playlist player, and it stays
one.

## Links

- `adr/0001-rust-desktop-player.md`: why Rust and this process shape.
- `adr/0002-rune-ui.md`: why `rune` for the window.
- `adr/0004-listening-state.md`: where the state lives and what shape it has.
- `adr/0005-json-with-serde-json.md`: how the directory's JSON is read.
- `openspec/specs/playback/spec.md`: what playing a station promises.
- `openspec/specs/station-list/spec.md`: what the window promises.
