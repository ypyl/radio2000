# Tasks

## 1. The board is a grid

- [x] 1.1 Replace `board`'s rows of grown cards with one five-column grid, each
      column a fifth of the line and every card one cell.
- [x] 1.2 Drop the empty slots that kept the last line's cards wide, and the
      `COLUMNS` loop's padding with it.
- [x] 1.3 A card fills its cell: width from the grid, height as it is.

## 2. The rail is the right edge

- [x] 2.1 Put the rail after the board in the window's row, so it draws on the
      right.
- [x] 2.2 Give the rail the window's inner height, less the level line under it,
      and take the level from its own height as a fraction.
- [x] 2.3 Keep the drag, the role and the label exactly as they are.

## 3. Proof

- [x] 3.1 A test renders a seven-station playlist and asserts one width for all
      seven cards.
- [x] 3.2 A test asserts the rail's rect reaches the window's right edge and the
      window's inner height.
- [x] 3.3 Both tests fail against the window as it is today.

## 4. The record

- [x] 4.1 `DESIGN.md`: the volume section says the rail is on the left and is a
      stub; correct it.
- [x] 4.2 `CHANGELOG.md`: one entry under `## Unreleased`.
- [x] 4.3 `bash scripts/verify.sh` green, and the exact commands in the archive
      commit.
