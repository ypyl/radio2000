# Tasks

## 1. The card

- [x] 1.1 Remove the `▶` / `❚❚` mark and its empty text slot from the card.
      Verify: a frame test finds no `mark-<row>`, and a card that is playing has
      only its name in the accessibility tree.
- [x] 1.2 Draw every card that is not the playing one at an opacity of 0.62.
      Verify: the frame test reads a lower presented opacity for those cards.
- [x] 1.3 Keep the playing card at full strength, with its ring raised from two
      points to three. Verify: a frame test reads opacity 1.0 for the playing card
      and a ring width that reaches the frame.
- [x] 1.4 A box with nothing playing draws every card at full strength and rings
      none. Verify: a frame test reads 1.0 for all three cards of an idle board.
- [x] 1.5 A paused station keeps the highlight. Verify: a frame test reads the
      paused card at 1.0 and the others lower.

## 2. The record

- [x] 2.1 `DESIGN.md`: the board section says the playing card is the one card at
      full strength, with its ring; the corner mark is gone.
- [x] 2.2 `CHANGELOG.md`: one entry under `## Unreleased`.
- [x] 2.3 Measure the running window with nothing playing and with a station
      playing: working set and CPU. The numbers go in the archive commit; a
      highlight that changes either is a reason to stop.
- [x] 2.4 `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D
      warnings` and `bash scripts/verify.sh` clean.
- [x] 2.5 `review-change` with no Must fix left.
