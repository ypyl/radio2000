# Tasks

- [x] 1.1 The store keeps styles by address and reads them back.
  Verify: `cargo test store` round trips an address with `=` in its query string
  and a style with spaces.
- [x] 1.2 A later line for the same address wins.
  Verify: `cargo test store` writes two lines for one address and reads the
  second.

- [x] 2.1 The list shows and sorts by style.
  Verify: `cargo test --test app` covers the style of a row, sorting by style,
  and rows with no style last in both directions.
- [x] 2.2 The window learns a station's style when it starts, and keeps it.
  Verify: `cargo test --lib app` feeds a `Started` with a genre and finds the row
  and the store both carrying it, and a restored window showing it.
- [x] 2.3 A station with no style shows an empty cell and still plays.
  Verify: `cargo test --lib app` covers the empty cell.

- [x] 3.1 The import carries SomaFM's genres.
  Verify: `cargo test --lib somafm` finds the fixture's genres in the channels
  and in the import's result.
- [x] 3.2 An import writes those styles to the profile's store.
  Verify: `cargo run -- --import somafm` then `grep -c '^style=' "$APPDATA\radio2000\state.conf"`
  prints a positive number.

- [x] 4.1 The window shows Station and Style and no Address.
  Verify: the frame test finds a `Style` header and no `Address` header, and a
  screenshot of the window shows the new column.
- [x] 4.2 The README and the changelog describe the columns.
  Verify: `grep -n 'Style' README.md CHANGELOG.md` finds both.

- [x] 5.1 Gate green.
  Verify: `bash scripts/verify.sh` exits 0, and
  `node scripts/gate.mjs station-style --verify` exits 0 after archive.
