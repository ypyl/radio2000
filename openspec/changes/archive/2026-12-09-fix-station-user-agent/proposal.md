# Play the stations that block our user agent (L0)

## Why

The player names itself `radio2000/0.0.0`. SomaFM rejects a request whose user
agent has `radio` followed by a digit, so 18 of the 26 stations in the corpus
answer 403 to us while they serve foobar2000 and VLC normally. The network is
not the problem; our own name is.

## What Changes

- The user agent becomes `radio-2000/0.0.0`, which the same stations accept.
- A test fails if the string slips back into the blocked shape.
- The test corpus header and the repo fact are corrected: the 403 came from our
  user agent, not from this network.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The `playback` requirement "A station address
plays its audio" already promises this; the change restores it.

## Routing

0. **Observable behavior.** None moves. The requirement that a station address
   plays already exists and is met for CINEMIX; 18 corpus stations failed only
   because of the request's own name.
1. **Undoable easily.** One commit, no data, no contract.
2. **Can a machine prove it correct.** Yes. The user agent is a constant with a
   test that it keeps the hyphen and never becomes `radio` plus a digit, which
   is the exact shape the station rejects. Whether the station serves it is the
   manual check, because the suite does not use the network.
3. **Does anything outside depend on it.** Nothing. No document names the user
   agent.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate. The requirement this
restores is **A station address plays its audio** in `openspec/specs/playback`.

## Impact

- `src/stream.rs` gains the named constant, `tests/network.rs` the guard.
- `tests/fixtures/radio-playlist.m3u8` and `REPO-FACTS.md` lose the wrong
  explanation of the 403.
- `CHANGELOG.md` records what a listener can now do.

## Out of scope

A `--user-agent` flag, retries, and any other request header. If another station
asks for something, that is its own change.
