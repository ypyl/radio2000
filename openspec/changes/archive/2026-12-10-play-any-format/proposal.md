# Play a station whose format the device does not offer (L0)

## Why

101.ru is an HE-AAC station at 22050 Hz mono, and foobar2000 plays it. This app
reports:

```
radio2000: the output device has no 1-channel f32 format at 22050 Hz
```

The station is not the problem. Its audio decodes (`--wav` writes three seconds
of it) and the format line is right. The output sink looks for a device format
that matches the stream channel for channel and rate for rate, and when there is
none it gives up. The default device on this machine mixes at 48 kHz stereo; it
has no mono format at all, whatever the rate. The code says so itself, at the
`shortcut:` marker in `src/sink.rs`: "no resampling, upgrade when a station the
listener wants runs at a rate the device refuses". That trigger has fired.

## What Changes

- The device is opened at its own format when no format matches the stream, and
  the audio is converted into it: mono is copied to both channels, stereo is
  averaged to mono, and the rate is resampled.
- A stream that already matches a device format still plays through the exact
  match, so nothing about the stations that work today changes.
- The resampler is linear interpolation, with the ceiling written down as a
  `shortcut:` marker. It is inaudible for a 22 kHz talk station and it is the
  first thing to replace if a listener ever hears the top end.
- No behavior in the spec changes: this restores the audio a station already
  promises. No dependency is added.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The requirement restored is `playback`'s "A
station address plays its audio": the app plays the station it is given, not only
when the output device happens to offer its exact format.

## Impact

- A new `src/resample.rs` with the converter and its tests.
- `src/sink.rs` gains the fallback and loses the marker that documented the gap.
- The README's codec note and the changelog.

## Routing

0. **Observable behavior.** The station plays where it did not. It does not move
   a requirement: `playback` already promises that a stream the app can decode
   plays.
1. **Undoable easily.** One commit; the exact-match path is untouched.
2. **Can a machine prove it correct.** Yes. The converter is a pure function
   over frames, tested for pass-through, mono to stereo, stereo to mono,
   resampling length and a constant that stays constant. The station itself is a
   manual check, since it needs the network and a sound device.
3. **Does anything outside depend on it.** No dependency, no store, no network
   format, no contract.

Level **L0**, `x-level: L0`, `skip_specs: true`, no gate.
