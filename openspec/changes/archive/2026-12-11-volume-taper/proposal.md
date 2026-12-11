# The volume setting is a taper, not a fraction of full (L1)

## Why

The rail was at 3 per cent and still loud. The setting is a fraction of full
amplitude, so 3 per cent is 0.03 — about minus 30 dB, which a normal system
volume makes plainly audible. Hearing is not linear: the same step that is
inaudible at the top is a shout at the bottom, and the part of the rail a
listener uses at night is squeezed into the first few points.

A tapered scale spreads the useful range: the setting is the square of its
fraction of full, so 3 per cent becomes 0.0009 (about minus 61 dB), 50 per cent
becomes a quarter of full amplitude, and 100 per cent is unchanged. The rail's
number stays a position from 0 to 100, and the stored volume keeps meaning the
same thing between sessions.

## What Changes

- The sound follows the square of the volume setting. The lowest setting stays
  silent and the highest stays exactly as loud as today; everything below full is
  quieter than it was.
- The rail, its level, the number under it and the stored volume do not change.
  The same 3 per cent now plays much quieter than it used to.
- The command-line listen writes an unfiltered WAV, as it does today, so only the
  sound device is affected.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** `playback`. "The sound has a volume" becomes a tapered
setting with the square rule, and gains a scenario for the low end.

## Impact

- `src/sink.rs`: the one place a sample meets the volume.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- No state file, dependency, network call or saved value changes shape.

## Routing

0. **Observable behavior.** Yes: every setting below full is quieter than it was,
   and the difference is largest at the bottom. A requirement moves, because the
   old one says the sound is quieter "by that fraction".
1. **Undoable easily.** One commit; the stored percentage means the same thing
   before and after.
2. **Can a machine prove it correct.** Yes: the gain is a pure function of the
   setting, so a test reads half full at a quarter amplitude, a tenth at a
   hundredth, zero at silent and unchanged at full.
3. **Does anything outside depend on it.** Nothing. The volume is applied inside
   the output callback; no file, contract or other process sees it.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-11
- Artifact: openspec/changes/volume-taper/specs/playback/spec.md sha256:63164dd330309f88600d1f5f6e613dfcd680f7f3ec48be7925c37071fdd1f27a
- Artifact: openspec/changes/volume-taper/proposal.md sha256:544ce4f61bd87809358341c3562f3fa2deb7102abe7e3ce047635ac500f96445
- Words: "(none)"
