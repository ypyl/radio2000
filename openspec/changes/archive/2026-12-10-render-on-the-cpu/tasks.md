# Tasks

- [x] 1.1 The window opens on the CPU renderer.
  Verify: `grep -n 'cpu_first' src/app.rs` finds it, and the window's private
  bytes are under 25 MB with a playlist open.
- [x] 1.2 The window still draws everything it drew.
  Verify: `cargo test --lib app` and `cargo test --test ui` pass, and
  `agent-desktop snapshot --app radio2000` finds the Pause, Previous and Next
  buttons and the Volume slider.
- [x] 1.3 A station plays at the new size.
  Verify: the app playing the first station of the corpus holds under 30 MB of
  private bytes, measured with the sampler in the design.

- [x] 2.1 The rule is durable.
  Verify: `grep -n 'CPU' CONVENTIONS.md` finds the rule, and the ADR status is
  `Accepted`.
- [x] 2.2 The measurements are recorded.
  Verify: `grep -n 'foobar' REPO-FACTS.md` finds the comparison with the date.
- [x] 2.3 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'memory' CHANGELOG.md` finds one entry.

- [x] 3.1 Gate green.
  Verify: `bash scripts/verify.sh` exits 0, and
  `node scripts/gate.mjs render-on-the-cpu --verify` exits 0 after archive.
