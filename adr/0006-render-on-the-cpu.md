# 0006. Render the window on the CPU, not on the GPU

- Status: Accepted
- Date: 2026-12-10

## Context

The listener's goal for this app is that it stays small. Measured on
2026-12-10 as private bytes, window open, nothing playing:

| setup | private bytes | working set |
|---|---|---|
| window, 26 stations, rune's GPU renderer | 69.3 MB | 108.9 MB |
| window, 26 stations, rune's CPU renderer | 19.6 MB | 58.9 MB |
| the same, playing a station, release build | 24.5 MB | 49.2 MB |
| the audio path alone, no window (CLI) | 7.2 MB | 27.1 MB |
| foobar2000, playing (its own Process Explorer row) | 20.7 MB | 54.3 MB |

The window is the whole story: its row count barely matters (0 stations 56.1 MB,
51 stations 69.2 MB, and station titles of one character cost the same as real
ones), and the audio stack costs about five. About 50 MB is the wgpu device on
D3D12: device, swapchain, shader modules, glyph atlases and the suballocator's
blocks. That is driver memory, not our heap, and no change to our data moves it.

rune ships a second renderer, `CpuPainter`, which rasterizes every frame on the
CPU and never creates a GPU device. The same window on it is 19.6 MB. The app
uses no GPU-only effect: no shaders, no backdrop blur, no transforms, one
gradient-free table and text. Its idle CPU use on the CPU renderer measured
0.00 s in 10 s, because rune only paints when something changes.

## Decision

We will open the window with `App::cpu_first(CpuFirst::Only)`, so it always
renders on the CPU, and we will keep it that way unless a later ADR reverses it.

## Consequences

- The window costs about 50 MB of private bytes less, which brings the whole app
  to within 4 MB of foobar2000's private bytes and 5 MB below its working set.
- Frames are rasterized on the CPU. A playing station repaints once a second for
  the listening time, plus whatever the listener does. At 1000x620 that is a few
  milliseconds of one core per change, and nothing at rest.
- Text, shadows, the selected row and the slider look the same as on the GPU
  path: the same text engine and the same paint model, only the rasterizer
  differs.
- A resize or a high-DPI display paints more pixels per frame on the CPU. If a
  change ever needs smooth animation over a large window, this is the decision
  to revisit.
- Anything that genuinely needs the GPU in a frame (a shader, a backdrop blur, a
  rotated offscreen layer) would make the CPU path refuse to paint it. Nothing
  today does, and adding one is a change that has to say so.
- The renderer choice is not a knob the user sets. `RUNE_CPU_FIRST` can force it
  for a test, but the app decides.

## Alternatives

- **Keep the GPU renderer and tune it.** `GpuMemoryPolicy::MemoryUsage` is
  already rune's default, so the suballocator is already in its lean mode. The
  remaining 50 MB is the device and its resources; the knobs that exist change
  pacing, not the floor.
- **Replace rune with native Win32 controls.** A `ListView` window plus our audio
  stack would be roughly 15 to 20 MB, about 5 to 9 MB below the CPU-rendered
  app, and it would be the closest thing to foobar2000. Rejected because it
  costs the headless render that AGENTS.md relies on: tests that paint a frame
  and read the labels, so an agent can check the window without a human
  (ADR 0002). A rewrite also replaces a working table for a few megabytes.
- **egui with a software backend.** Also immediate-mode and GPU-optional, but
  the same rewrite cost as Win32 and no better memory floor than the CPU
  renderer here.
- **Do nothing.** 69 MB works, and the app is small in every other sense. It does
  not meet the listener's goal, which is memory.
