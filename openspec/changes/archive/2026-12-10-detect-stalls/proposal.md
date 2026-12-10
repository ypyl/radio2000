# A silent station is noticed (L1)

## Why

A station can hold its connection open and stop sending audio: a server that
runs out of source, a dead stream that keeps the socket alive, a route that
swallows the packets. The listener hears nothing and the app says nothing.

There is a limit today, but it is the client's default thirty seconds and it
reads as `operation timed out`. Thirty seconds of silence is dead air nobody
waits through, and the message names a socket operation rather than the station.
The reconnect that landed last is what a notice should feed: a stall is a drop.

## What Changes

- The stream reader gives up on a station that sends nothing for ten seconds,
  instead of thirty, and the limit is a named constant rather than a library
  default.
- A stall reaches the app as a stopped stream, so it reports it like any other
  drop and the retry starts the station again.
- Two tests against a local server prove both directions: a socket that goes
  silent is given up on, and a stream that keeps arriving slowly, for longer than
  the limit, is not interrupted.
- The README's sentence about what is left in M2 is corrected: it said nothing
  reported a silent stream, which was wrong.

## Capabilities

**New Capabilities:** none. A silent stream is a dropped stream, which
`playback` owns.

**Modified Capabilities:** `playback`, with one added requirement: a stream that
stops sending audio is treated as dropped. No existing requirement changes.

## Impact

- The timeout and an `open_within` that takes it, in `src/stream.rs`, so a test
  can use a short limit instead of waiting ten seconds.
- `tests/stall.rs`, a local server that serves a real fixture and then either
  goes silent or dribbles it out.
- `README.md` and the changelog.

## Routing

0. **Observable behavior.** Yes: a silent station now loses its row's sound, the
   status line says so, and the station is started again within ten seconds
   instead of thirty. `playback` gains one requirement.
1. **Undoable easily.** One commit. No stored data and no published contract.
2. **Can a machine prove it correct.** Yes. A local server on `127.0.0.1` sends
   the tone fixture and then stops, and the test sees the error; a second server
   dribbles the same fixture out over more than the limit and the test sees it
   play. Neither touches the internet, and the limits are milliseconds.
3. **Does anything outside depend on it.** `playback` is the contract. The
   timeout is a client setting, not a dependency, so no ADR.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/detect-stalls/specs/playback/spec.md sha256:061c8dd9d73c65a7d1361f1430a9d15a5349e80a9ad50572a55d75c46ee526ce
- Artifact: openspec/changes/detect-stalls/proposal.md sha256:639e2caf557879edc06ddb2be6f1b30c53f3c50e770cc458aa4e807af47eeca3
- Words: "(none)"
