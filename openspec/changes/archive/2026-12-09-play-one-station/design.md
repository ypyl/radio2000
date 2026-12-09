# Design

The approach for this change only. It may be wrong next month, and that is
allowed.

## The chain

```
HTTP response body
  -> IcyReader        strips metadata blocks, reports each title
  -> symphonia probe  finds the MPEG audio track, not a container
  -> decoder          MP3 frames to interleaved f32
  -> engine           counts frames, enforces the stop rule
  -> Sink             CpalSink (device) or WavSink (file)
```

No async runtime. `reqwest::blocking` gives a `Read`, and the decode loop runs on
the main thread. There is one producer and one consumer at most, so a ring buffer
of `f32` behind a `Mutex<VecDeque<f32>>` is enough; the audio callback fills
underruns with silence and never allocates.

## ICY framing

The response header `icy-metaint: N` says the body is N audio bytes, then one
length byte, then that length times 16 bytes of metadata, then N audio bytes
again. A length byte of zero means no update.

`IcyReader<R: Read>` implements `Read` and hands out audio bytes only. It keeps a
small state machine over the metadata block so a block split across two inner
reads is still read whole. Inside a block it looks for `StreamTitle='...'`, takes
the text up to the next `';`, and reports it through a callback. Missing quotes,
a missing semicolon, invalid UTF-8 and an empty title are all non-events: the
title line keeps what it had.

Without `icy-metaint` the reader passes bytes through untouched, so a plain MP3
file and an ICY stream share one path.

## Format and decoding

The probe gets an empty hint, because a stream has no file extension. The first
audio track with a decodeable codec wins. Rate and channel count come from the
track's codec parameters, and the decoded buffer is converted to interleaved f32
with `copy_to_slice_interleaved`.

Decode errors on one packet are skipped and counted. An I/O error at the end is
the normal end of a stream, not a failure.

## Output

`Sink` is `open(rate, channels)`, `write(&[f32])`, `finish()`. That boundary is
what makes the whole chain testable without a sound card.

`CpalSink` asks the default output device for a configuration with the stream's
rate, channel count and `f32` samples. If none exists it fails with a sentence
naming the rate, rather than silently resampling. Resampling is deferred; see the
triggers below.

`WavSink` writes 16-bit PCM with a placeholder header and patches the two size
fields on `finish`. It exists so a run on a machine without a sound device still
produces something the human can play.

## Stop rule

The engine has one loop, and three ways out: the frame budget for the given
duration is spent, the reader returns EOF, or an error. The first two are success.
The audio callback stops being fed before `finish` is called, so the device is
closed before the process prints its last line.

`Ctrl-C` is not handled in this change. On Windows it terminates the process
without a clean close, which is why the spec's stop requirement is written around
the duration and the end of the stream. A signal handler is a later change, and it
has to carry the audio device close with it.

## Errors

One `Error` enum with `Io`, `Http`, `Stream` and `Audio` variants, `Display` for a
single sentence, and `std::process::ExitCode` in `main`. A test asserts the
unreachable-address sentence contains the address.

## Deferred, with the trigger that brings it back

- **Resampling.** Trigger: a station the listener wants runs at a rate the device
  refuses. Then a resampler enters, and it needs its own test.
- **AAC and HE-AAC.** Trigger: a station from the corpus plays as silence. The
  101.ru entry is HE-AACv2 at 64 kbps and is the fixture for that work.
- **HLS.** Trigger: a `.m3u8` that is a manifest, not a list. That is the M2
  change, not this one.
- **Reconnect.** Trigger: a station drops mid-listen. Exponential backoff and a
  `stalled` state belong in the engine, and the spec grows a scenario then.
- **Ctrl-C.** Trigger: the first time a listener asks to stop without waiting for
  the duration.

## Why not one function in main

Because the risky parts are the parser and the framing, and both need tests that
do not open a socket or a sound card. The module split is what lets `tests/` call
the chain directly.

## Review notes

Untrusted data enters in two places. The address is handed to the HTTP client, not
to a shell or a path, so a bad one fails as a request error. The station's title is
text from the network printed to a terminal, so `TitleLine` drops control
characters and caps the line at 200 characters; the headers cannot carry a control
character because the client rejects them when it decodes the header as text. The
WAV path is the listener's own argument, which is the point of the flag. No secret
is read, written or printed. Load is one listener with a two-second audio queue,
and nothing else grows.
