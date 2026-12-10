# Tasks

- [ ] 1.1 The tile takes the window's background and the mark keeps the accent.
  Verify: `grep -n 'TOP\\|MARK' assets/icon/make_icon.py` shows `#F3F4F7`,
  `#E8EAF0` and `#2F6FEB`, and the script regenerates both files.
- [ ] 1.2 The window shows the new icon.
  Verify: a screenshot of the title bar shows a light tile, and the taskbar
  shows it against the dark bar.
- [ ] 1.3 Nothing else moves.
  Verify: `cargo test` passes and the window's layout is identical.
