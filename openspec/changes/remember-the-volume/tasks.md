# Tasks

- [x] 1.1 The store keeps the volume and reads it back.
  Verify: `cargo test store` round trips `volume=40` and reads it as 40.
- [x] 1.2 A volume the file cannot mean is full.
  Verify: `cargo test store` covers `volume=101`, `volume=-5` and `volume=loud`.
- [x] 1.3 The window opens at the saved volume, on the slider and in the worker.
  Verify: `cargo test --lib app` restores a window from a written file and finds
  the volume on both.
- [x] 1.4 Moving the slider writes the volume.
  Verify: the same suite saves through `set_volume` and reads it back with a
  fresh store.

- [x] 2.1 The changelog names it.
  Verify: `grep -n 'volume' CHANGELOG.md` finds the entry.

- [x] 3.1 Gate green.
  Verify: `bash scripts/verify.sh` exits 0, and
  `node scripts/gate.mjs remember-the-volume --verify` exits 0 after archive.
