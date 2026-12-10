# Tasks

- [x] 1.1 The icon is drawn and checked in at every size the window asks for.
  Verify: `assets/icon/make_icon.py` runs, produces `radio2000-256.png` and
  `radio2000.ico`, and the ICO holds 16 to 256 px.
- [x] 1.2 The window shows it.
  Verify: the title bar shows the tile and the mark (screenshot), and the
  taskbar and Alt+Tab show the same icon.
- [x] 1.3 Nothing else changes.
  Verify: `cargo test` passes and the window's layout is identical.

- [x] 2.1 The README and the changelog mention it.
  Verify: `grep -n 'icon' README.md CHANGELOG.md` finds both.
