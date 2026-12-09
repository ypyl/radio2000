# Tasks

- [x] 1.1 ADR 0003 accepted at its gate.
  Verify: `adr/0003-check-reads-source.md` is `Accepted`, the index has its row,
  `node scripts/gate.mjs check-scan-scope --verify` exits 0.
- [x] 1.2 The marker scan ignores build output.
  Verify: `cargo build` then `bash scripts/check-change.sh` passes with `target`
  present.
- [x] 1.3 A real marker is still caught.
  Verify: a temporary `// shortcut: no comma` line in `src/main.rs` makes
  `bash scripts/check-change.sh` fail with that line, and removing it passes.
- [x] 1.4 Whole gate green, archived and merged.
  Verify: `bash scripts/verify.sh` exits 0 twice in a row, `openspec list` shows
  no active change, one merge in the graph.
