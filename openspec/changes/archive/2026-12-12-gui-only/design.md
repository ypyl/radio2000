# Design

## What `main` becomes

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    radio2000::app::open(radio2000::stations::entries());
    ExitCode::SUCCESS
}
```

No usage text, no argument parser, no branch. Arguments passed by habit are
ignored, because there is no console to explain a refusal on.

## What leaves, and what carries it

| Gone | Because |
|---|---|
| the address / `--seconds` / `--wav` listen | no terminal |
| `--playlist` and `playlist::load`, `playlist::parse` | no file input |
| `--import somafm`, `src/somafm.rs`, `tests/import.rs` | no terminal, no file input |
| `serde_json` | only the importer read JSON |
| SomaFM and playlist fixtures | only those tests read them |
| `status::line`, `status::TitleLine` | the terminal's format line and title keeper |
| `store::remember_styles` | the importer was its only caller |

`playlist::Entry` stays: it is the station record the list, the window and the
cover lookup exchange. The module keeps its name so the change stays a deletion
rather than a rename.

The pipeline is untouched: `stream` (with `icy`), `engine`, `sink`, `resample`,
`retry`, `player`, `list`, `app`, `scene`, `status::reconnecting`,
`status::one_line`, and the state file.

## The window's failure line

The terminal used to report a refused station and an unsupported codec. The card
already shows the player's message, and `engine`'s message names the formats it
does play, so nothing is lost: the sentence moves from the terminal to the card
with the rest of the status.

## Docs

`README.md` loses the import, the CLI examples, the "test corpus" paragraph and
M3's import milestone; the scope says the list is the app's own and is edited in
code. `docs/index.html` loses "Have your own playlist?" and keeps the download and
the station list. `ARCHITECTURE.md` loses the imported-playlist container and the
importer from the player's description.

## Checking it

- `cargo tree -i serde_json` no longer lists this crate as a dependent; the\n  library stays only as one of rune's own dependencies.
- `cargo test` passes with the removed modules and tests gone.
- `ls target/release` after a build: one exe; running it with any arguments opens
  the board and ignores them.
