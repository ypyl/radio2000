# The WAV recording's size limit is written where it is applied (L0)

## Why

`WavSink` writes a canonical 44-byte WAV header whose sizes are 32-bit, and counts
`data_bytes` with `saturating_add`. Past 4 GiB, which is about 6.7 hours of
44.1 kHz stereo, the count stops and the header describes the first 4 GiB of a
longer file. Nothing in the code says so, so the limit is neither recorded nor
scheduled for an upgrade, and `AGENTS.md` asks for exactly that on a known limit.

## What Changes

- A `shortcut:` marker sits on the counter that saturates, naming the limit, how
  long a recording it is, and what would replace it: an RF64 header, when a
  recording that long is a real use.
- No code changes. The recording is written exactly as it is today.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The command line's WAV is not in a durable
requirement.

## Impact

- `src/sink.rs`: one comment.
- No code, no test, no dependency, no data.

## Routing

0. **Observable behavior.** None.
1. **Undoable easily.** One comment.
2. **Can a machine prove it correct.** Yes: `scripts/check-change.sh` fails a
   `shortcut:` marker whose line carries no upgrade trigger, so the marker's
   shape is checked on every commit.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
