# AAC stations play (L1)

## Why

The list holds stations that serve AAC, and they failed with a decoder
diagnostic (`unsupported feature: core (codec)`). ADR 0001 put AAC in scope; M0
built the path with MP3 only. Dance FM is the first AAC station in the corpus,
and 101.ru is HE-AAC at 64 kbps.

## What Changes

- `symphonia` is built with its `aac` feature, so AAC-LC and HE-AAC streams
  decode like the MP3 ones.
- A stream whose codec the build does not have now says so in one sentence and
  names what plays, instead of echoing the decoder's message.
- Two fixtures and two tests: a one-second AAC tone decodes, and a one-second
  Opus tone is refused with that sentence.

## Capabilities

**New Capabilities:** none. The capability is `playback`, which already owns "a
station address plays its audio".

**Modified Capabilities:** `playback`, with two added requirements: AAC stations
play, and a codec the build lacks is named plainly. No existing requirement
changes.

## Impact

- `Cargo.toml`: one feature flag on an existing dependency. No new crate.
- `src/engine.rs`: one error message.
- `tests/aac.rs`, `tests/unsupported.rs`, and two generated fixtures.
- `README.md` and `REPO-FACTS.md` record which codecs play.

## Routing

0. **Observable behavior.** Yes: stations that refused now play, and a failure
   reads differently. The `playback` requirement set grows by two.
1. **Undoable easily.** One commit.
2. **Can a machine prove it correct.** Yes. An AAC fixture decodes to 44100 Hz
   stereo with samples, an Opus fixture is refused with the sentence, and
   `cargo test` runs both without a network or a device.
3. **Does anything outside depend on it.** `playback` is the contract and the
   change extends it; ADR 0001 already lists AAC, so no new decision.

Level **L1**, `x-level: L1`, one gate on the delta spec.

## Approval

- Gate: L1 delta spec
- Approved by: Yauhen Pyl
- Approved at: 2026-12-09
- Artifact: openspec/changes/play-aac-stations/specs/playback/spec.md sha256:e5ff5f3491cfa1498482ed10c9203a5e8d08fa827221f1d085345b215ad578eb
- Artifact: openspec/changes/play-aac-stations/proposal.md sha256:6306a722422ba3ae28cd39943518718fb062bc00a3514a85b817f8bd1d94574f
- Words: "(none)"
