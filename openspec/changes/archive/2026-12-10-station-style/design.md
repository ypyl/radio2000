# Design

## The column

`Station | Style | Now playing | Codec | Bitrate`. Station keeps its flex and
minimum, Style takes `flex(1.0).min(100.0)` and is sortable like Station, Now
playing keeps the widest flex because a title is the longest text.

## Where a style is kept

The state file grows a repeating key:

```
style=https://ice6.somafm.com/groovesalad-128-mp3	ambient
```

A tab separates the address from the style, because an address can carry `=` in
its query string and a style is free text. A repeated key is expected: every line
is one entry, and a later line for the same address wins. The read is capped by
the file's existing 64 KB limit, so a hostile file cannot grow the map beyond
about a thousand entries.

`State::styles` is a `BTreeMap<String, String>` so the file comes out sorted and a
diff of it is readable.

## Where a style comes from

- **A playing station.** The audio worker already has `Station::genre` from the
  `icy-genre` header; `Event::Started` gains `genre`, and the window writes it to
  the row and to the store under the playing station's address.
- **An imported directory.** `somafm::Channel` gains `genre`, and `import`
  returns the pairs it found. `main` merges them into the profile's store in one
  write, before opening anything.

No network call is made to look a style up. `radio-browser.info` would be the
source for the stations neither of those covers, and it was unreachable when this
change was written; the endpoint is recorded in `REPO-FACTS.md` for the change
that adds station search.

## Sorting

`SortBy` loses `Address`, because there is no column to sort it by and the sort
is what the column header asks for. A state file that remembers `sort=address`
reads as `SortBy::from_column("address")` returning `None`, which restores the
playlist order: an old state file does not leave a header pointing at nothing.

Sorting by style compares the case-folded style, and puts rows with no style
after the ones with one in both directions, which is what a listener expects from
an empty cell.

## The window's part

`AppState::restored` fills the list from `State::styles` before the first frame,
so the column is populated at launch. Nothing writes a style for a station that
never announced one: an empty cell is the honest state, and the import is what
fills the SomaFM rows.
