# Tasks

- [x] 1.1 The dev profile records line tables only.
  Verify: `grep -n 'line-tables-only' Cargo.toml` finds it.
- [x] 1.2 The gate passes on the new profile, and the tests still fail with a
  line when they fail.
  Verify: `bash scripts/verify.sh` exits 0; a deliberately failing assertion
  still names `file:line` in its message.
- [x] 1.3 The measurement is recorded.
  Verify: `grep -n 'line tables' REPO-FACTS.md` finds the table's numbers.
- [x] 2.1 Old debug files are gone from the working tree.
  Verify: `du -sh target/debug` is smaller than before, and no stale PDB from
  the full-debug profile remains.
