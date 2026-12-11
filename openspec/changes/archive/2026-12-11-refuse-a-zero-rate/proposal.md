# A stream that announces no usable rate is refused (L0)

## Why

The play loop takes the sample rate from the stream's codec parameters and uses it
as a divisor twice: to count whole seconds (`frames / sample_rate`) and, through
the converter's step (`from.rate / to.rate`), as the divisor of the loop that
decides how many output frames each input frame emits. A rate of zero therefore
panics on the first second, or spins that loop while the output buffer grows.
`CONVENTIONS.md` says a bad stream becomes one sentence, never a panic.

The rate is checked for being present but not for being a rate. The codecs this
build enables always report a real one, so the defect is not reachable today; it
is one decoder change away from being reachable.

## What Changes

- The rate is taken through one function that accepts a present, non-zero rate
  and otherwise returns the same kind of stream error the missing-rate case
  already returns, in one sentence.
- Nothing else changes: a stream with a real rate plays exactly as before, and the
  converter is left alone because no stream can reach it with a zero rate.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. `playback`'s "A station address plays its audio"
and "A codec the build does not have is named plainly" already say a stream that
cannot be played is reported in one sentence.

## Impact

- `src/engine.rs`: one small function, called where the rate was read.
- `src/engine.rs` tests: one unit test for that function.
- No dependency, no data, no view, no behavior for a working stream.

## Routing

0. **Observable behavior.** A stream that announces no usable rate is reported
   instead of panicking or hanging. No requirement moves: this is a defect against
   the one-sentence rule in `CONVENTIONS.md`.
1. **Undoable easily.** One commit; nothing is written anywhere.
2. **Can a machine prove it correct.** Yes: the check is a function of its
   argument, so a unit test feeds it a real rate, a missing one and a zero one.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
