# The volume rail spans the range a listener uses (L1)

## Why

The taper fixed the bottom of the rail and left the top where it was: full is
still full amplitude, which is louder than this listener ever wants on a desktop.
The useful part of the rail is therefore squeezed into a corner again — the top
third is unusable, and the setting that sounds right sits at 2 or 3 per cent.

The rail should span the range that is actually used: quiet at the first step,
loud but not painful at the top.

## What Changes

- The rail's first step above silent plays at **0.0009** amplitude (about minus
  61 dB), which is the quiet level this listener was reaching for at 3 per cent
  under the old scale.
- The top of the rail plays at **0.5** amplitude (about minus 6 dB), instead of
  full. Full amplitude stops being reachable from the rail.
- Between the two the setting still follows the square of its position, so the
  quiet end is spread across the bottom of the rail where it is needed and the
  loud end changes quickly where it is not.
- Zero stays silent, the rail and its number do not change, and the stored volume
  keeps meaning the same position between sessions.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** `playback`. "The sound has a volume" now gives the
range its two ends and says the top of the rail is half amplitude.

## Impact

- `src/sink.rs`: two constants and the gain function.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- No state, dependency, network call or file changes shape. The command line's
  WAV is still unfiltered.

## Routing

0. **Observable behavior.** Yes: every setting is quieter, and the top of the
   rail no longer reaches full amplitude. A requirement moves.
1. **Undoable easily.** One commit; the stored position means the same thing.
2. **Can a machine prove it correct.** Yes: the gain is a pure function, so a test
   reads zero at silent, 0.0009 at one step, a quarter of the top at half, 0.5 at
   the top, and no boost past it.
3. **Does anything outside depend on it.** Nothing.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-11
- Artifact: openspec/changes/volume-range/specs/playback/spec.md sha256:829f52dc6f59644308b3570078e01822dc3b0d35d5befbc187001abc273d6b7c
- Artifact: openspec/changes/volume-range/proposal.md sha256:a9f43053503bd16bf445b57f87cbcb12f1230a8abda2ecf5c43ea706d92dd18a
- Words: "(none)"
