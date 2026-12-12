# Architecture Decision Records

Durable decisions, numbered in order. MADR style: Status, Date, Context,
Decision, Consequences, Alternatives.

Read this index before proposing a change. If a change touches a decision here,
link it from the proposal. If it changes the decision, write a new ADR and mark
the old one Superseded.

| ADR | Title | Status |
|---|---|---|
| [0001](0001-rust-desktop-player.md) | Rust desktop app for Windows, playlists on disk | Accepted |
| [0002](0002-rune-ui.md) | Build the window with rune | Accepted |
| [0003](0003-check-reads-source.md) | The invariant check reads source, not build output | Accepted |
| [0004](0004-listening-state.md) | Keep the listening state in the user's profile as a line file | Accepted |
| [0005](0005-json-with-serde-json.md) | Read the station directories' JSON with `serde_json`, without derives | Accepted |
| [0006](0006-render-on-the-cpu.md) | Render the window on the CPU, not on the GPU | Accepted |
| [0007](0007-windows-metadata.md) | Put the author's metadata in the executable, without signing it | Accepted |
| [0008](0008-gui-only.md) | The app is a window and nothing else | Accepted |

## Adding a decision

1. Copy `0000-template.md` to the next free number and a kebab-case slug, for
   example `0001-use-postgres.md`. The skeleton stays where it is: it is the next
   decision's starting point, not a record of one.
2. Fill every section. Keep it under a page. Leave the status `Proposed`: the
   gate that approves it flips it to `Accepted`, and the change that supersedes
   it flips it again. Both lines sit above the first section, and
   `scripts/gate.mjs` leaves them out of the hash, so a flip cannot invalidate an
   approval.
3. Add a row to the table above.
4. Link it from the change that introduced it, and from `AGENTS.md` when it
   changes how agents work.

An accepted ADR is never edited to say something else. A new ADR supersedes it
and both link to each other.
