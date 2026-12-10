# Tasks

- [ ] 1.1 The directory document is read into stations.
  Verify: `cargo test somafm` reads the trimmed `channels.json` fixture and
  finds the fixture's channels and their playlists.
- [ ] 1.2 A channel's playlist gives the stream address.
  Verify: `cargo test somafm` resolves the fixture's `.pls` to its `File1=`
  address.
- [ ] 1.3 A channel that cannot be resolved is skipped and counted.
  Verify: `cargo test somafm` imports a document with one bad channel and
  reports one station short.
- [ ] 1.4 A title with a line break and a directive stays one entry.
  Verify: `cargo test somafm` writes the hostile fixture and reads it back with
  one entry.
- [ ] 1.5 A second import replaces the file instead of doubling it.
  Verify: the same test imports twice and counts one line per station.

- [ ] 2.1 `--import somafm` fetches, writes and prints the file and the counts.
  Verify: `cargo run -- --import somafm` against the real directory prints one
  line naming the file, and the file opens with `--playlist`.
- [ ] 2.2 A directory that answers with an error writes nothing and fails.
  Verify: `cargo test --test import` points the import at a local server that
  answers 500 and finds the sentence, the failure status, and no file.

- [ ] 3.1 `ARCHITECTURE.md` names the directory and the imported playlist.
  Verify: both appear in the container diagram and the table.
- [ ] 3.2 The README says how to import, and the repo facts record the live
  count.
  Verify: `grep -n 'import' README.md` finds the command, and `REPO-FACTS.md`
  holds the count with the date.
- [ ] 3.3 Changelog entry under `## Unreleased`.
  Verify: `grep -n 'SomaFM' CHANGELOG.md` finds one entry.

- [ ] 4.1 Both gates green.
  Verify: `bash scripts/verify.sh` exits 0, and
  `node scripts/gate.mjs 02-somafm-import --verify` exits 0 after archive.
