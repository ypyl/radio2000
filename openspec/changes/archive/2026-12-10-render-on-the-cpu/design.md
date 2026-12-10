# Design

One line in `app::open`:

```rust
let app = App::new(spec).cpu_first(rune::CpuFirst::Only);
```

`CpuFirst::Only` means rune paints every frame with `CpuPainter` and never
starts the background GPU handover that `CpuFirst::Auto` performs. The window is
opaque, which is the case rune's CPU path supports.

## What to watch after it lands

- The frame tests and the accessibility tree are untouched: they use
  `rune::Runtime`, which never had a GPU. A window opened this way still exposes
  its buttons and slider to `agent-desktop`, which was checked.
- A station playing repaints once a second for the listening time. If a future
  change adds an always-animating element, that becomes a CPU cost worth
  measuring, and this design is where it would be noticed.
- A resize on a large high-DPI display paints more pixels. Nothing in this app
  animates during a resize, so it costs one paint per resize step.

## How the numbers were taken

`Get-Process` in PowerShell, `PrivateMemorySize64` and `WorkingSet64`, sampled
every 1.5 s after a settle, on the debug build unless the table says otherwise.
The playing figures were taken with a scratch build that started the first
station on launch, because headless input cannot click a row; that scratch was
not committed.
