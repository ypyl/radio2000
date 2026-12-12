# Tasks

## 1. The entry point

- [ ] 1.1 `src/main.rs`: the subsystem attribute and `app::open(stations::entries())`,
      nothing else. Delete the usage text and every parser.
- [ ] 1.2 Delete the listen path: `run`, `Args`, `parse`, `parse_seconds`,
      `codec_label`, and their tests.

## 2. What the flags carried

- [ ] 2.1 Delete `src/somafm.rs`, `tests/import.rs`, the SomaFM fixtures, and
      `store::remember_styles` with its test.
- [ ] 2.2 Delete `playlist::load`, `playlist::parse`, `tests/playlist.rs` and the
      playlist fixture; keep `Entry`.
- [ ] 2.3 Delete `status::line`, `status::TitleLine` and their tests; keep
      `reconnecting` and `one_line`. Adapt the icy tests to the reader's
      callbacks.
- [ ] 2.4 Remove `serde_json` from `Cargo.toml`; `cargo tree -i serde_json` finds
      nothing.
- [ ] 2.5 `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D
      warnings` clean.

## 3. The record

- [ ] 3.1 `README.md`: no arguments, no import, no playlist files; milestones and
      scope updated; the corpus paragraph goes.
- [ ] 3.2 `docs/index.html`: the "Have your own playlist?" card goes.
- [ ] 3.3 `ARCHITECTURE.md`: the imported playlist container and the importer go.
- [ ] 3.4 `adr/README.md`: ADR 0008 accepted.
- [ ] 3.5 `CHANGELOG.md`: one entry under `## Unreleased`.
- [ ] 3.6 `bash scripts/verify.sh` green, with the exact commands in the archive
      commit.
- [ ] 3.7 `review-change` with no Must fix left.
- [ ] 3.8 Build the release and run it with an argument: the board opens and the
      argument is ignored.
