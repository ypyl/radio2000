# Architecture

Last verified: 2026-12-10, at the `feat` commit of
`01-remember-listening-state`. Update the date and the commit with every L2 or
L3 change that adds or removes a container, a store, or a trust boundary.

radio2000 is one Windows desktop program that plays radio streams: it reads a
playlist the listener keeps, streams a station over HTTP or ICY, decodes it, and
writes it to the sound device. It has no account, no server, and no telemetry.

## Context

```mermaid
flowchart LR
  listener(["Person: Listener"])

  system["Software system: radio2000"]

  streams["External system<br/>Station streams"]

  listener -->|"Opens a playlist, picks a station"| system
  system -->|"Streams over HTTPS, reads ICY metadata"| streams

  classDef person fill:#08427B,color:#fff,stroke:#052E56
  classDef system fill:#1168BD,color:#fff,stroke:#0B4884
  classDef external fill:#999999,color:#fff,stroke:#666666,stroke-dasharray:5 5

  class listener person
  class system system
  class streams external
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

  streams["External system<br/>Station streams"]
  device["External system<br/>Sound device"]

  listener -->|"Key, mouse"| app
  app -->|"Reads the playlist, writes the state"| state
  app -->|"HTTPS, ICY"| streams
  app -->|"WASAPI"| device

  classDef person fill:#08427B,color:#fff,stroke:#052E56
  classDef container fill:#438DD5,color:#fff,stroke:#2E6295
  classDef store fill:#438DD5,color:#fff,stroke:#2E6295
  classDef external fill:#999999,color:#fff,stroke:#666666,stroke-dasharray:5 5

  class listener person
  class app container
  class state store
  class streams external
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
| Desktop player | Reads the playlist, shows the station list, runs the play loop, decodes, writes audio | `src/main.rs`, `src/app.rs`, `src/list.rs`, `src/player.rs`, `src/stream.rs`, `src/icy.rs`, `src/engine.rs`, `src/sink.rs` | Rust 2024, `rune` for the window, `symphonia` to decode, `cpal` for output, `reqwest` for the stream |
| State | The station that was selected and the sort the list was in, between sessions | `%APPDATA%\radio2000\state.conf` | Line file, `key=value`, ADR 0004 |

The window, the audio worker thread, and the decoder are inside the one process
and are not containers of their own. A second process appears only if the app
ever needs out-of-process decoding, which nothing asks for today.

## Open questions

None. The station directory (SomaFM, radio-browser) is M3 work, not an element of
the system yet.

## Links

- `adr/0001-rust-desktop-player.md`: why Rust and this process shape.
- `adr/0002-rune-ui.md`: why `rune` for the window.
- `adr/0004-listening-state.md`: where the state lives and what shape it has.
- `openspec/specs/playback/spec.md`: what playing a station promises.
- `openspec/specs/station-list/spec.md`: what the window promises.
