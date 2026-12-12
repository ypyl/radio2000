# Tasks

## 1. The workflows

- [x] 1.1 `.github/workflows/ci.yml`: Windows runner, Rust 1.100.0, cache, then
      `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
      `cargo test`, on pushes to `master` and pull requests.
- [x] 1.2 `.github/workflows/release.yml`: on a `radio2000-v*` tag or by hand,
      test, build, pack the exe with the README and changelog, and publish the
      release with that version's changelog and a how-to-run line.
- [x] 1.3 Verify the first pushed run, and the release run, from GitHub.

## 2. The record

- [x] 2.1 `AGENTS.md`: fill the CI and Deploy blocks with the commands actually
      used, all four lines each.
- [x] 2.2 `README.md`: one line about the release zip.
- [x] 2.3 `bash scripts/check-change.sh` passes.
