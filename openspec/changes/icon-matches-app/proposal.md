# The icon wears the app's own background (L1, no spec)

## Why

The icon is a saturated blue tile. Inside the window there is no blue surface:
the background is `#F0F1F4`, the table rows are white, the ink is `#1A1C1F`, and
blue appears only as the faint tint on the selected row. In the title bar the
tile is the loudest thing on screen, and it does not look like part of the app.

## What Changes

- The tile takes the window's own background: `#F3F4F7` at the top to `#E8EAF0`
  at the bottom, which is the window's `#F0F1F4` with a little depth.
- The broadcast mark keeps the app's accent blue, `#2F6FEB`, so the icon still
  says which app it is on a taskbar full of tiles.
- A light tile is also the right choice for a dark taskbar; a dark one would
  vanish into it. Windows does not follow the taskbar theme for a static icon,
  so one image has to work in both.
- Nothing else changes: the same shapes, the same sizes, the same code that sets
  it. `assets/icon/make_icon.py` carries the two colours and the reason in its
  header, so a later change knows where they came from.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No requirement describes the icon; whether it
looks like the app is the listener's judgement, so this is L1 with
`skip_specs: true` and the gate is this proposal.

## Impact

- `assets/icon/make_icon.py`, `assets/icon/radio2000-256.png`,
  `assets/icon/radio2000.ico`, and one motion of the mark's colour.
- The changelog entry for the icon mentions the palette.

## Routing

0. **Observable behavior.** The icon's colours. No requirement covers it.
1. **Undoable easily.** One commit; the colours are two lines in a script.
2. **Can a machine prove it correct.** No, and that is the routing answer: the
   only instrument is a person looking at the title bar and the taskbar. Hence
   L1 with `skip_specs`, not L0.
3. **Does anything outside depend on it.** Nothing.

Level **L1**, `x-level: L1`, `skip_specs: true`, one gate on this proposal.

## Approval

- Gate: L1 whole change
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/icon-matches-app/proposal.md sha256:294d36a977bd67a04292494756f2d4434ba63398c7baf1518a65c373938ac859
- Words: "(none)"
