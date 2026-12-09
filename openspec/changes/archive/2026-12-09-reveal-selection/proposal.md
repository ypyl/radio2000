# Next and Previous bring the station into view (L0)

## Why

Previous and Next change the playing station, but the table does not scroll to
it. When the new station is outside the visible rows, the window shows no
highlight, no mark and no title, so both buttons look broken. Seen through
agent-desktop: six Next clicks from Groove Salad moved the station to Drone Zone
while the visible list stayed where it was.

## What Changes

- Starting a station through Previous or Next also reveals its row.
- No other behavior moves; the mark, the title and the sort are as they were.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The requirement this restores is `station-list`'s
"The listener moves between stations": the station that starts is the one the
listener can see.

## Routing

0. **Observable behavior.** None moves; the selection rules are unchanged and
   the row was already selected, just out of sight.
1. **Undoable easily.** One commit.
2. **Can a machine prove it correct.** Partly: the state test covers the
   selection, and the scroll is proven by driving the running window with
   agent-desktop, which is how the defect was found. A pixel test of the scroll
   position is not worth its cost here.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
