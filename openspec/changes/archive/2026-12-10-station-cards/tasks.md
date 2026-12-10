# Tasks

- [x] 1.1 The board shows every station as a card, in order, five to a line.
  Verify: `cargo test --test ui` finds seven cards laid left to right then down.
- [x] 1.2 A card plays its station, and the playing card pauses and resumes it.
  Verify: `cargo test --lib app` covers pressing a card and pressing it again.
- [x] 1.3 The playing card carries the now-playing title, the format line and the
  listening time.
  Verify: `cargo test --lib app` finds `MP3 | 128 kbps | 44100 Hz | stereo |
  00:00:00` on the playing card.
- [x] 1.4 The style stays on the card and in the state file.
  Verify: `cargo test --lib app` restores a window and finds the style.
- [x] 1.5 The volume rail is the window's only control.
  Verify: a screenshot shows the rail on the left with its level under it.

- [x] 2.1 The header, the status bar, Previous/Next and the sort are gone.
  Verify: `grep -n 'Next ▶\|Previous\|sort' src/app.rs src/list.rs src/store.rs`
  finds nothing.
- [x] 2.2 The state file keeps the station, the volume and the styles, and
  ignores the old sort keys.
  Verify: `cargo test --lib store` passes with a file that still carries `sort=`.

- [x] 3.1 `DESIGN.md` describes the cards and the rail.
  Verify: `grep -n 'card' DESIGN.md` finds the rules.

- [ ] 4.1 Gate green.
  Verify: `bash scripts/verify.sh` exits 0, and
  `node scripts/gate.mjs station-cards --verify` exits 0 after archive.
