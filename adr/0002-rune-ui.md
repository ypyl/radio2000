# 0002. Build the window with rune

- Status: Accepted
- Date: 2026-12-09

## Context

ADR 0001 deferred the UI toolkit until there was audio to drive, and named `rune`
as the leading candidate. M0 now plays a station, so the trigger has fired.

The app's main widget is a dense table: 26 stations today, a few hundred after
the corpus grows, with a playing marker, a live now-playing cell, sortable
columns and keyboard-first selection. The person who owns the project does not
drive the window to check the agent's work, so the toolkit has to be inspectable
without a human: a rendered image and a queryable element tree, produced by a
test or a command.

## Decision

We will build the window with `rune`, pinned to the `dev` revision
`33af7c2290fb32f2d79b39f0db40615820032426`, with its `[patch.crates-io]` set
(today nine entries) at the same revision, and with `rune-kit` for the widget
set. `egui` is the recorded fallback.

A spike on 2026-12-09 built this pin on the MSVC toolchain and rendered a
500-row station table headlessly with `--snap`: 687 layout nodes and 792
instances for the whole window, first frame 243 ms in a debug build after 1.0 s
of GPU init. Only the visible rows were built, which is the property the table
has to have.

## Consequences

- The virtualised table, sticky sortable header, row selection and keyboard
  navigation come from `rune-kit` instead of being written by us.
- UI work is verifiable by a headless PNG and by tests that drive the runtime
  and query by key, so the agent can check its own rendering. No other candidate
  offers both.
- A bump moves the pin and the patch list together, and is its own change: read
  `git show <rev>:Cargo.toml`, align every entry, and require zero
  `Patch ... was not used` warnings. `scripts/check_rune_pins.py` in upstream
  checks the pins.
- The dependency tree is large, so a cold build costs minutes and the first
  frame pays about a second of GPU initialisation. That is accepted for a
  desktop app started by hand.
- We own the patch list's correctness. Forgetting one entry means Cargo silently
  builds against the published crate, which is a different renderer than the one
  the pin was tested with.
- The window is Windows-first because the project is. Rune supports macOS, Linux
  and the web too, so a later port is not a rewrite.

## Alternatives

- **egui 0.38.** Mature, 35M downloads, the fastest route to a working table, and
  no git pin. Rejected as the first choice because it has no headless render and
  no element-tree query, so UI work would need a human at the window. Kept as the
  fallback: if a rune bump cannot build and the previous pin cannot be kept, or
  its table needs more than a day of work, the next ADR picks egui.
- **iced 0.14.** Elm-style and mature, but more boilerplate for a dense table and
  the same lack of headless inspection.
- **slint 1.19.** The best fit for a data-heavy desktop utility and it has a
  table, but it adds a DSL and a licence question for commercial use, and no
  headless render.
- **Tauri or any web UI.** Rejected by ADR 0001: a webview and a second runtime
  defeat the point of the small binary.
- **Qt or GTK bindings.** Heavy system dependencies for one window.
