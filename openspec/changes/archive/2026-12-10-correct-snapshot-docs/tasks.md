# Tasks

- [x] 1.1 The README says how the window is checked.
  Verify: `grep -c -- '--snap' README.md` prints 0, and
  `grep -n 'render' README.md` finds the sentence that names the tests.
- [x] 1.2 `REPO-FACTS.md` records the headless render the tests use.
  Verify: `grep -c -- '--snap' REPO-FACTS.md` prints 0, and the fact names the
  test it was confirmed with.
- [x] 1.3 The docs are true of this tree.
  Verify: `cargo run -- --help` has no snapshot flag, and
  `cargo test --test ui` and `cargo test --lib` pass, which are the checks the
  README names.
- [x] 2.1 Gate green.
  Verify: `bash scripts/verify.sh` exits 0 and `bash scripts/check-change.sh`
  reports no failure.
