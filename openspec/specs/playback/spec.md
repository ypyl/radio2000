# playback Specification

## Purpose

TBD - created by archiving change play-one-station. Update Purpose after archive.

## Requirements

### Requirement: A station address plays its audio

The app SHALL play the audio of the station at the address it is given, and SHALL
report the station name, codec, bitrate and sample rate it learned from the
stream. When the stream announces no name, the app SHALL name the address
instead.

#### Scenario: a stream's audio becomes playable samples
- **WHEN** the app is given a stream it can read
- **THEN** its audio is decoded into playable samples at the stream's own sample
  rate and channel count

#### Scenario: an unreadable address is reported
- **WHEN** the address cannot be reached, or returns nothing the app can decode
- **THEN** the app reports the address and the reason in one sentence
- **AND** exits with a failure status

### Requirement: The now-playing line follows the stream

The app SHALL show the track title the station announces inside the stream, SHALL
replace it when a new title arrives, and SHALL keep showing the last title when an
update carries none.

#### Scenario: a new title replaces the old one
- **WHEN** the stream announces a new track title
- **THEN** the app shows the new title
- **AND** no longer shows the previous one

#### Scenario: an empty update keeps the previous title
- **WHEN** an update carries no title
- **THEN** the app keeps the previous title
- **AND** prints nothing

### Requirement: Stream metadata never reaches the audio output

The app SHALL separate the station's metadata from its audio, so that no metadata
byte is decoded, played, or written to a recording.

#### Scenario: metadata bytes are absent from the audio
- **WHEN** the stream interleaves metadata blocks with audio blocks
- **THEN** the bytes handed to the decoder are exactly the stream's audio bytes

### Requirement: Listening ends cleanly

The app SHALL stop when the duration given on the command line expires or when the
stream ends, and SHALL close the output before it exits successfully.

#### Scenario: a duration ends the listen
- **WHEN** a duration of N seconds is given
- **THEN** the app stops within one second of N
- **AND** exits successfully

#### Scenario: a stream that ends stops the listen
- **WHEN** the stream ends before any duration expires
- **THEN** the app stops
- **AND** exits successfully

### Requirement: AAC stations play

The app SHALL play the AAC streams in the listener's list, including the low-rate
HE-AAC ones that report a lower sample rate and mono output.

#### Scenario: an AAC stream is decoded to playable samples
- **WHEN** the app is given an AAC stream it can read
- **THEN** its audio is decoded at the stream's own sample rate and channel count

### Requirement: A codec the build does not have is named plainly

The app SHALL say in one sentence that it cannot play the stream's audio, and
SHALL name the formats it does play, instead of showing a raw decoder
diagnostic.

#### Scenario: an unsupported codec is reported plainly
- **WHEN** the stream's audio uses a codec the build does not include
- **THEN** the app reports that it cannot play the stream's audio
- **AND** the message names the formats it does play
