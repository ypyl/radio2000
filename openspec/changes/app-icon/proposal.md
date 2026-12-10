# Give the window an icon (L1, no spec)

## Why

The window shows the toolkit's generic icon in its title bar, on the taskbar and
in Alt+Tab. Everything else about the app is deliberate: the name, the table, the
status line. The icon is the one place it still looks like a framework demo.

## What Changes

- An icon: a blue rounded tile, a gradient from `#2F6FEB` to `#174AA0`, with a
  white broadcast mark, a dot and two arcs opening to the right. Drawn at 1024 px
  and scaled, so every size has the same proportions.
- `assets/icon/radio2000-256.png` is what the window loads, and
  `assets/icon/radio2000.ico` carries the 16 to 256 px set for a future Windows
  resource. `assets/icon/make_icon.py` draws both, so the icon is reproducible
  and can be changed without a designer.
- `AppState`'s window calls `rune::set_app_icon` before the window exists, so the
  title bar, the taskbar and Alt+Tab all show it.
- The executable's own file icon in Explorer does **not** change: that needs a
  `VERSIONINFO`/`ICON` resource compiled into the binary, which means a build
  script and probably a build dependency. That is a separate decision and it is
  deferred.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. No requirement mentions an icon; this is the one
kind of change only the listener can judge, so it is L1 with `skip_specs: true`
and the gate is this proposal.

## Impact

- `assets/icon/` (new: the drawing script, the PNG and the ICO).
- `src/app.rs`: the icon bytes and one call before the window opens.
- The README mentions the icon; the changelog records it.

## Routing

0. **Observable behavior.** The icon appears where Windows shows an app's icon.
   No requirement describes it, and whether it looks right is a human judgement.
1. **Undoable easily.** One commit; deleting the call restores the default.
2. **Can a machine prove it correct.** Partly: the window renders and a
   screenshot shows the title bar icon. Whether the mark reads at 16 px is the
   listener's eye, which is why this is L1 with `skip_specs` and not L0.
3. **Does anything outside depend on it.** Nothing. The image is compiled into
   the binary, so there is no file to install or lose.

Level **L1**, `x-level: L1`, `skip_specs: true`, one gate on this proposal.

## Approval

- Gate: L1 whole change
- Approved by: Yauhen Pyl
- Approved at: 2026-12-10
- Artifact: openspec/changes/app-icon/proposal.md sha256:0718f48eeed6150be68380f33e38977f5130ba38ec1acac7a2d3cddbcfa04185
- Words: "(none)"
