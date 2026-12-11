# Tasks

## 1. The covers

- [ ] 1.1 Add `src/scene.rs`: a `Scene` (wash, accent, ink, angle, motif,
      placement, motif weight), the 27 rows from `design.md`, and
      `for_station(title, address)`.
- [ ] 1.2 Add the fallback: an address outside the table hashes to one of twelve
      hues, one motif and one placement, and resolves to the same cover every
      time. Verify: a test asks twice and compares, and asks a dozen unknown
      addresses and sees the art differ.
- [ ] 1.3 Draw a `Scene` into a `Shape` from the element's size: wash-independent
      motifs (`disc`, `sun`, `rings`, `bars`, `dunes`, `peaks`, `grid`, `rays`,
      `bands`, `wave`, `blocks`), each with the placement and alpha the table
      gives it. Verify: every motif builds a non-empty shape at 176 by 92 and at
      40 by 20, and no point lands outside the card.
- [ ] 1.4 Test every known station resolves: walk all 27 cover rows, and for each
      one assert its evidence text or address key finds that cover and not
      another. Verify: the test fails if a key is misspelled or two rows share a
      key.

## 2. The card

- [ ] 2.1 Rebuild `card` in `src/app.rs`: `linear_gradient` wash, `shape_with`
      art, `clip_rounded`, 8-point radius, and the station's name centred over it
      at 13 points, weight 600, at most two lines.
- [ ] 2.2 Mark the playing card with a 2-point ink ring and a `▶` in the top-right
      corner; a paused station shows `❚❚` there instead.
- [ ] 2.3 Keep one 11-point status line under the name for paused, reconnecting
      and failed stations, and nothing for a station that is playing. Verify: the
      three cases read `paused`, `reconnecting in 4s (attempt 3)` and the failure
      sentence, and a playing station reads empty.
- [ ] 2.4 Drop the style line, the now-playing line and the format line from the
      card. Verify: the card builds no text element for them, and the frame test
      finds only the name and, when set, the status line.
- [ ] 2.5 A frame test renders the 27 known stations and asserts 27 cards, each
      with the station's name in the accessibility tree, and one card marked as
      playing. Verify: the test fails against the card that names four lines.

## 3. What the card no longer uses

- [ ] 3.1 Remove the window's clock: `AppState::format`, `base`, `elapsed`,
      `card_facts`, the `Tick` arm, `Event::Tick`, and the `Progress::Second`
      branch in `src/player.rs`.
- [ ] 3.2 Remove `status::playing` and `status::elapsed` with their tests, keeping
      `status::line`, which the command line prints.
- [ ] 3.3 Delete the tests whose requirements are removed: the playing card's
      format and time, the window's listening time, and the style line's two
      scenarios. Keep the style-tracking and title-tracking tests, renamed so they
      no longer claim a card shows them.
- [ ] 3.4 `cargo clippy --all-targets -- -D warnings` is clean, so nothing is left
      written but unread.

## 4. The record

- [ ] 4.1 `DESIGN.md`: the board section describes the cover, the centred name,
      the corner mark, the one status line, and the contrast floor; the style and
      format lines are gone from it.
- [ ] 4.2 `CHANGELOG.md`: one entry under `## Unreleased`, in the listener's
      words.
- [ ] 4.3 `readme`/`README.md`: only if it describes the card's contents; check
      first.
- [ ] 4.4 `bash scripts/verify.sh` green, and the exact commands and results in
      the archive commit.
- [ ] 4.5 `review-change` with no Must fix left.
