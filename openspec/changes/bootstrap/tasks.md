# Tasks

Every item says how completion is verified. The commands run from the
repository root.

## Plan

- [ ] 1.1 Stack ADR written, indexed, and approved.
  Verify: `adr/0001-rust-desktop-player.md` has all six MADR sections and a row
  in `adr/README.md`; `node scripts/gate.mjs bootstrap --verify` exits 0 after
  the approval block is recorded.
- [ ] 1.2 Proposal approved at one ADR gate.
  Verify: `## Approval` carries one `- Artifact:` line per file the submission
  listed, with the hashes the gate printed.

## Scaffold

- [ ] 2.1 Cargo binary scaffold builds and runs.
  Verify: `cargo build` finishes; `cargo run` prints `radio2000 0.0.0` and says
  the audio path is not there yet.
- [ ] 2.2 Lockfile committed, not ignored.
  Verify: `git ls-files Cargo.lock` prints the path.
- [ ] 2.3 `.editorconfig` sets LF, UTF-8, final newline, and 2-space indents for
  TOML, YAML and JSON.
  Verify: `sed -n '1,20p' .editorconfig` shows each setting.
- [ ] 2.4 Test corpus committed as text, in source order, with no duplicate URL.
  Verify: `grep -c '^http' tests/fixtures/radio-playlist.m3u8` prints 26;
  `grep '^http' tests/fixtures/radio-playlist.m3u8 | sort | uniq -d` prints
  nothing.

## Facts and conventions

- [ ] 3.1 Every Project facts field filled.
  Verify: `bash scripts/check-change.sh` prints `ok Project facts are filled in`.
- [ ] 3.2 Command facts are one bare line each and match the scaffold.
  Verify: `bash scripts/verify.sh` runs Lint, Build and Test with no step
  reported as skipped.
- [ ] 3.3 First `CONVENTIONS.md` rules written under every heading.
  Verify: no heading keeps `None yet.`; `git diff` shows a rule under each.
- [ ] 3.4 Test corpus recorded as a fact, with its evidence and date.
  Verify: `grep -n 'radio-playlist.fpl' REPO-FACTS.md` finds the source path, the
  entry count, and the probe date.

## Documentation

- [ ] 4.1 `README.md` is the product's and says how to run it and where to start.
  Verify: `bash scripts/check-change.sh` prints `ok README is the product's, so
  bootstrap ran`, and `grep -n 'How to run' README.md` finds the section.- [ ] 4.2 `docs/decisions.md` removed, its content owned by the ADR.
  Verify: `test ! -f docs/decisions.md`; `grep -n 'rune' adr/0001-rust-desktop-player.md`
  finds the deferred UI decision.
- [ ] 4.3 One `CHANGELOG.md` entry under `## Unreleased`.
  Verify: `bash scripts/check-change.sh` passes the changelog check; the entry
  names the change in one sentence a user understands.

## Finish

- [ ] 5.1 Whole machine check green.
  Verify: `bash scripts/verify.sh` exits 0 and prints `verify: all checks passed`.
- [ ] 5.2 Change archived and merged without squash.
  Verify: `openspec list` shows no active change; `git log --oneline --graph`
  shows `plan`, `feat` and `chore: archive bootstrap` under one merge on
  `master`; `node scripts/gate.mjs bootstrap --verify` still exits 0.
