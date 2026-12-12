# Tasks

## 1. The visual language

- [x] 1.1 `DESIGN.md`: keep the roles the window uses (window background, muted
      ink for the volume number, hover and press on cards, accent for the volume
      level), say the card's name and ring use the cover's ink, and delete the
      Buttons section and the two sources that only supported it. Verified by
      reading it against `src/app.rs`'s `chrome()` and `card()`.
- [x] 1.2 `CONVENTIONS.md`: user-facing failures go through the window; the
      fixtures are ICY metadata and an audio stream; runtime data is the state
      file. Verified by `rg "through the CLI|playlist formats|HLS|history"`.
- [x] 1.3 `README.md`: the app carries a list, not a playlist; it is a station
      player. Verified by `rg "playlist player|in a playlist|playlist's order"`.

## 2. The record

- [x] 2.1 `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test`: clean, proving no code moved.
