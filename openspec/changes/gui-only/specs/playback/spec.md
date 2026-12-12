# playback

## ADDED Requirements

### Requirement: A station's audio plays

The app SHALL decode the audio of the station it plays into playable samples at the
stream's own sample rate and channel count.

#### Scenario: a stream's audio becomes playable samples
- **WHEN** the app plays a stream it can read
- **THEN** its audio is decoded into playable samples at the stream's own sample
  rate and channel count

## REMOVED Requirements

### Requirement: A station address plays its audio

Replaced by "A station's audio plays". The window chooses the station; there is no
address on a command line, and no exit status to report one through.

### Requirement: The now-playing line follows the stream

The window's title names the station and the track it is playing, which "The
window's title names what is playing" already requires. There is no terminal line
to keep up as well.

### Requirement: Listening ends cleanly

The window has no duration and no stream end to exit on: it is closed by the
listener.
