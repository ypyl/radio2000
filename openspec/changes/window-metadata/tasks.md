# Tasks

## 1. The resource

- [x] 1.1 Add `winresource` as a build dependency and a `build.rs` that writes the
      version resource: product, description, company, copyright, original
      filename, comments, version, and the icon.
- [x] 1.2 Read the version from `RADIO2000_VERSION`, packed for the numeric
      fields, falling back to 0.0.0.
- [x] 1.3 Export `RADIO2000_VERSION` from the release workflow's build step.
- [x] 1.4 Build and read the properties back with Windows' version reader; every
      field is filled and the version is right.

## 2. The release and the page

- [x] 2.1 Release notes: the zip's SHA-256 and one line about the unsigned exe.
- [x] 2.2 `docs/index.html`: unblock the zip before extracting.
- [x] 2.3 `CHANGELOG.md`: one entry under `## Unreleased`.
- [x] 2.4 `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D
      warnings` and `bash scripts/verify.sh` clean.
- [x] 2.5 `review-change` with no Must fix left.
