# Comments that name scenarios the app no longer has (L0)

## Why

`tests/app.rs` carries six scenario comments that name behavior this app does not
have. Two, "sorting reorders the list" and "next starts the following station",
sit above `selecting_by_address_finds_the_station`, which does neither. The other
four, "selecting a station starts it", "the playing mark moves", "the playing row
follows the station" and "sorting by style reorders the list", date from the
station table: the board of cards has no sorting, no next, no playing mark and no
row that follows a station, and `openspec/specs/` holds none of the six titles.

A comment that names a scenario is how this repository ties a test to the behavior
it proves, so a comment naming a behavior that is not there is worse than no
comment: it is a title the checker's search finds and a reader trusts.

## What Changes

- The six comments are removed. The tests, their names and their assertions are
  untouched.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none.

## Impact

- `tests/app.rs`: six comment lines.
- No behavior, no test, no code, no dependency, no data.

## Routing

0. **Observable behavior.** None.
1. **Undoable easily.** Six lines.
2. **Can a machine prove it correct.** Yes in the only sense that applies: the
   suite still passes and `scripts/check-change.sh` still finds a test for every
   durable scenario, because none of the six titles is in the durable specs.
3. **Does anything outside depend on it.** Nothing.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
