# Tasks

## 1. The WAV writer and the duration

- [x] 1.1 `src/sink.rs`: delete `WavSink`, `wav_header` and their three tests.
      Verified by the build and `cargo test`; nothing in `src/` writes a file.
- [x] 1.2 `src/engine.rs`: delete `play` and the `max_seconds` argument and its
      check in `play_until`. Verified by the compiler.

## 2. What the app never reads

- [x] 2.1 `src/stream.rs`: drop `Station::name`, `bitrate` and `content_type`,
      and the header reads that fill them.
- [x] 2.2 `src/list.rs`: drop `select_row`, `select_id`, `parse_row_id` (keep
      `row_id`), `is_empty` and the title argument of `play`.
- [x] 2.3 `src/store.rs`: drop `path` and `state`. `src/player.rs`: drop `stop`.

## 3. The tests

- [x] 3.1 `tests/engine.rs`: delete the duration and WAV tests; call `play_until`
      directly in the rest.
- [x] 3.2 `tests/decode.rs`, `tests/aac.rs`, `tests/unsupported.rs`: call
      `play_until` directly.
- [x] 3.3 `tests/app.rs`: drive the list with `play`; delete the row-id test.
      Delete `tests/ui_style.rs`, a duplicate of `tests/app.rs` that also names
      a mark the card does not have.
- [x] 3.4 `src/app.rs` tests: use `selected` in place of `selected_row`.
- [x] 3.5 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test`: clean.
