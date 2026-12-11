# A card calls its station by its real name (L1)

## Why

Three cards on the board name something other than the station they play.
Measured on 2026-12-11 against the streams and their directories:

- `atr1e8aswa5tv (radiojar)` is **Size Radio**: the title is the radiojar mount
  id, and the stream announces the same id in `icy-name`. Its site and the
  directories that list it call it Size Radio.
- `BAGeL Radio` points at `somafm.com/brfm`, which is **Black Rock FM**. The
  title names a different station entirely, so the card tells the listener
  something false.
- `101.ru personal station` is **Free Rock**, a listener-made channel on 101.ru:
  the stream announces `personal station #`, the directory's page for channel
  261635 titles it Free Rock.

The other 24 titles are the stations' own names. Three are shortened by
whatever wrote the playlist (`Reggae` for SomaFM's Heavyweight Reggae, `Chillits`
for Chillits Radio, `Thistle Radio` for ThistleRadio), which is the same words
and reads fine, so they stay.

## What Changes

- The app keeps a short table of stations whose playlist title is not their
  name, keyed by a fragment of the stream address. A card shows the station's
  real name when the table knows it, and the playlist's title otherwise.
- The listener's playlist file is not rewritten. The playlist stays the record
  of what they added; the app's knowledge of the station is the app's.
- The cover lookup is untouched, and it still reads the playlist title and the
  address, so every station keeps the cover it has today.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** `station-list`. "Every station is a cover on the
board" gains two scenarios: a station the playlist misnames shows its real name,
and a station the app does not know keeps the playlist's title.

## Impact

- `src/playlist.rs`: the rename table and `Entry::name()`.
- `src/app.rs`: the card reads the station's name, not the playlist's title.
- `src/scene.rs`: one comment, which still called Free Rock a directory channel.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- No file format, no dependency, no network call, and nothing written.

## Routing

0. **Observable behavior.** Yes: the text on three cards changes from a mount id
   or another station's name to the station's own name. A requirement moves,
   because "the station's name" now means the station's, not the playlist's.
1. **Undoable easily.** One commit, no data written, nothing outside the window.
2. **Can a machine prove it correct.** Yes: the lookup is a pure function over
   the address and can be tested for each of the three, and a frame test reads
   the name off the rendered card. Whether those are the right names is a fact
   check, recorded above with its sources.
3. **Does anything outside depend on it.** Nothing. The playlist file, the state
   file and the stream stay as they are.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-11
- Artifact: openspec/changes/station-real-names/specs/station-list/spec.md sha256:4542c13e05ba1f489d551a56b21423dc2e9a118c16952c465913ed94f82b03b7
- Artifact: openspec/changes/station-real-names/proposal.md sha256:5a0bf3e418c6766b0282c8f87a10fe858b615c2920814d21c7d51b273bab72ea
- Words: "(none)"
