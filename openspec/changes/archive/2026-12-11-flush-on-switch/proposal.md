# Changing station stops the station before it (L0)

## Why

The sink queues up to two seconds of audio ahead of the device, and
`CpalSink::finish` waits for that queue to play out, so a timed listen is not cut
short by the buffer. The play loop calls `finish` on every exit, including the one
taken when the stop flag is set. A station the listener leaves therefore keeps
sounding for the length of its queue while the next station's stream is already
open on the same device, and pressing a card mixes the old station into the first
seconds of the new one.

The queue is there to survive a network hiccup, not to be heard after the
listener has moved on.

## What Changes

- When the play loop ends because the stop flag was set, it drops what the sink
  has buffered before closing it, so the station that was left goes silent at
  once.
- The other two exits keep the drain: a duration from the command line still
  plays out the seconds it was given, and a stream that ends still plays what it
  already read.
- The pause path, the volume, the reconnect rules and the queue's two-second
  depth are untouched.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. `station-list`'s "A card plays and pauses its
station" already promises that pressing a card plays that station, and one
station plays at a time. This restores it. `playback`'s "Listening ends cleanly"
keeps its drain, because a duration still plays to the second.

## Impact

- `src/engine.rs`: the loop records why it stopped, and flushes on the stop flag.
- `tests/engine.rs`: one test with a counting sink, which fails against today's
  loop.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- No dependency, no data, no file and no device format.

## Routing

0. **Observable behavior.** The old station's buffered audio stops being heard.
   No requirement moves: "A card plays and pauses its station" already promises
   that the pressed station plays, so this is a defect against that promise.
1. **Undoable easily.** One commit; nothing is written anywhere.
2. **Can a machine prove it correct.** Yes. `engine::play_until` takes any
   `Sink`, so a test sink can record whether it was flushed and whether it was
   closed, with the stop flag set from a progress callback. It fails on today's
   loop, which never flushes.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
