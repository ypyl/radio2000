# The rate converter is covered when the rate falls (L0)

## Why

`Converter::resample` has two shapes: it emits more output frames than it reads
when the device rate is higher than the stream's, and fewer when it is lower. The
tests reach the first shape (`a_second_stays_a_second_when_the_rate_changes`
upsamples 22 050 to 48 000) and the equal-rate paths, and nothing reaches the
second. That shape is real: a 48 kHz station on a device that offers only its own
44.1 kHz default converts downward, and the loop that decides how many frames
each input frame emits is the same one that a wrong `position` step would break.

## What Changes

- One test converts a second of 48 kHz stereo to 44.1 kHz and asserts that a
  second stays a second, within a quarter of a millisecond per thousand frames,
  and that a constant input stays constant.
- No production code changes.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The behavior is `playback`'s "A station address
plays its audio" reaching a device, which this test does not change.

## Impact

- `src/resample.rs` tests: one test.
- No code, no dependency, no data, no view.

## Routing

0. **Observable behavior.** None; a test is added to the behavior that is there.
1. **Undoable easily.** One test function.
2. **Can a machine prove it correct.** The test is the check, and it fails if
   the downsampling branch emits the wrong number of frames or flattens a signal.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
