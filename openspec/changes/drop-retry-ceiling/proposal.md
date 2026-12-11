# The retry ceiling is what the attempts already do (L0)

## Why

`Backoff` carries `MAX_WAIT`, thirty seconds, described as the ceiling the wait
doubles up to, and clamps the next wait with it. The ceiling never binds: five
attempts hand out one, two, four, eight and sixteen seconds, and `next_wait`
returns `None` before it would ever hand out the thirty-two that the clamp would
cut to thirty.

A constant that cannot be reached reads like a rule the code follows. The rule
this code follows is five waits, the last of them sixteen seconds.

## What Changes

- `MAX_WAIT` is removed, and the wait is no longer clamped, so the code says what
  it does.
- The waits themselves do not change: one, two, four, eight and sixteen seconds,
  then the station is given up on.
- The struct's comment says how many waits there are and how long the last one is.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. `playback`'s "A dropped stream is started again"
says the app waits longer before each further attempt and gives up at the limit;
that is the behavior before and after.

## Impact

- `src/retry.rs`: one constant, one clamp, one comment.
- No code path, no test, no dependency, no data.

## Routing

0. **Observable behavior.** None: the waits are identical.
1. **Undoable easily.** Three lines.
2. **Can a machine prove it correct.** Yes: `each_further_attempt_waits_longer`
   already asserts the exact five waits and that the backoff is spent after them,
   so it fails if the removal changes anything.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
