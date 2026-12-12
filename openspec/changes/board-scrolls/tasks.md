# Tasks

## 1. One card size, one board

- [ ] 1.1 Give a card a fixed width and height in `src/app.rs`, replace the
  five-column grid with a wrapping row of fixed cards, and keep the gap between
  cards even in both directions. Verify with `cargo test` that
  `every_card_keeps_one_size` reads the same drawn width and height for every
  card at two window widths.
- [ ] 1.2 Put the wrapping row inside a keyed vertical scroll viewport that grows
  to the board's area and scrolls when the cards do not fit. Verify with
  `cargo test` that the viewport's scroll range is positive for 27 stations in a
  1000 by 400 window and zero in a 1000 by 620 window.
- [ ] 1.3 Update the board rules in `DESIGN.md` to the fixed card size, the even
  gap, the cards-per-line the width allows, and the scrolling board.

## 2. A window that does not follow the playlist

- [ ] 2.1 Make the opening size `1000` by `620` and the window's floor `420` by
  `320`, both independent of the station count. Verify with `cargo test` that
  `the_window_opens_at_its_own_size_whatever_the_playlist` finds the same opening
  size and floor for 27 and 31 stations.
- [ ] 2.2 Replace the test behind the removed requirement with
  `a_long_playlist_scrolls_in_a_short_window`: the last card is outside the frame
  until the board is wheeled, and inside it afterwards. Delete the old test.
  Verify with `cargo test`.
- [ ] 2.3 Update `README.md` where it says five to a line and where the
  comparison table describes the board, and replace the unreleased
  `CHANGELOG.md` entry about the window's size with this behavior.

## 3. Verification

- [ ] 3.1 Run `bash scripts/verify.sh` and report the exact commands and their
  results.
- [ ] 3.2 Run `node scripts/gate.mjs board-scrolls --verify` after the approval
  is recorded, and `bash scripts/check-change.sh` before archiving.

## Workflow follow-up

- Archive the change and merge it after the gate.
