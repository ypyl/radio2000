# Open the window on the CPU renderer (L2)

## Why

The app's private memory is 69.3 MB with the window open and 80 MB while it
plays, against foobar2000's 20.7 MB. The audio path is not the cause: it costs
7.2 MB on its own. The window is, and inside it the wgpu device that rune
creates by default: about 50 MB of driver memory for a table, a few buttons and
a slider, none of which uses a GPU feature.

ADR [0006](../../../adr/0006-render-on-the-cpu.md) decides to render on the CPU.

## What Changes

- The window opens with `App::cpu_first(CpuFirst::Only)`, so rune rasterizes
  frames itself and never creates a GPU device.
- Measured on the same build and playlist: the window's private bytes fall from
  69.3 MB to 19.6 MB, and the app playing a station lands at 24.5 MB against
  foobar2000's 20.7 MB, with a lower working set (49.2 MB against 54.3 MB).
- Nothing else changes: same commands, same pixels, same tests. The frame tests
  already ran headless and never touched the GPU path.
- `CONVENTIONS.md` records the rule, so a later change does not switch it back
  without an ADR, and `REPO-FACTS.md` records the measurements.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The requirement this work leaves intact is
`station-list`'s "The window lists the stations of a playlist": the window draws
the same rows and the same text, from a different rasterizer.

## Impact

- `src/app.rs`, one line.
- `adr/0006-render-on-the-cpu.md`, `CONVENTIONS.md`, `REPO-FACTS.md`, and the
  changelog.
- No dependency, no store, no network, no contract.

## Routing

0. **Observable behavior.** None. The app draws the same window and plays the
   same audio; only the part of the machine that draws it changes.
1. **Undoable easily.** One line, one commit.
2. **Can a machine prove it correct.** Yes. The existing frame tests still read
   the drawn labels, and the change is measured rather than asserted: private
   bytes and working set, in both profiles, with and without a station playing.
3. **Does anything outside depend on it.** Yes: whether this app renders on the
   GPU is a durable technical choice, and it is the one that decides whether the
   app can stay small. That is why this is L2 and an ADR comes first, even though
   no requirement moves.

Level **L2**, `x-level: L2`, `skip_specs: true`, one gate: the ADR.

## Approval

- Gate: L2 ADR
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: adr/0006-render-on-the-cpu.md sha256:7e4e2c1b03f30b35dd8c9369acadf35610ecc3dd2baea9e3291cb541468151b1
- Artifact: openspec/changes/render-on-the-cpu/proposal.md sha256:cced009e5ee107673d687fe72615c9b2e57ecdb3f92f9304a372b40b558f2915
- Words: "(none)"
