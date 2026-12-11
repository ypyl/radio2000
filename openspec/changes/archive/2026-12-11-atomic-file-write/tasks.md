# Tasks

- [x] 1.1 `store::write_atomically` writes beside the target and renames over
      it, and removes the temporary file when either step fails.
- [x] 1.2 `Store::save` uses it, and `temp_path` goes away.
- [x] 1.3 `somafm::import` writes the playlist through it.
- [x] 1.4 A test in `tests/import.rs` blocks the temporary path with a directory
      and asserts the import fails and the old playlist survives.
      Verify: it fails against today's `std::fs::write`.
- [x] 1.5 `bash scripts/verify.sh` green, and the exact commands in the archive
      commit.
