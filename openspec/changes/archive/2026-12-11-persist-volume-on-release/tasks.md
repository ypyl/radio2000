# Tasks

- [x] 1.1 `AppState::set_volume` keeps the value and sets the worker's volume,
      and no longer touches the store.
- [x] 1.2 `AppState::commit_volume` writes the current value once.
- [x] 1.3 The rail's drag handler commits on the up phase and leaves the value
      alone on it, so a cancelled gesture does not move the volume.
- [x] 1.4 The write test drives a drag through the runtime and asserts the file
      is untouched until the release.
      Verify: it fails against today's code, which writes on the press.
- [x] 1.5 `bash scripts/verify.sh` green, and the exact commands in the archive
      commit.
