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

### Requirement: The window shows the playing station's format

The window SHALL show the codec, bitrate, sample rate and channel layout of the
station that is playing, in that order on one line. While no station plays the
window SHALL show no such line.

#### Scenario: the status line names the playing station's format
- **WHEN** the playing station reports MP3 at 128 kbps, 44100 Hz, in stereo
- **THEN** the window shows `MP3 | 128 kbps | 44100 Hz | stereo`

#### Scenario: a station that announces no bitrate still shows its format
- **WHEN** the playing station reports no bitrate
- **THEN** the line says the bitrate is unknown
- **AND** the codec, sample rate and channel layout are still shown

### Requirement: The listening time counts up while a station plays

The window SHALL show how long the playing station has been playing, as hours,
minutes and seconds, SHALL count it up while that station plays, and SHALL begin
again from zero when another station starts.

#### Scenario: the listening time is shown as hours, minutes and seconds
- **WHEN** the playing station has been playing for 64 minutes and 11 seconds
- **THEN** the window shows `01:04:11`

#### Scenario: the listening time starts again with a new station
- **WHEN** the listener starts another station after one has played for a while
- **THEN** the new station's listening time starts at `00:00:00`

### Requirement: A dropped stream is started again

The app SHALL start the playing station again when its stream drops without the
listener stopping it, and SHALL wait longer before each further attempt.

#### Scenario: a stream that drops is started again
- **WHEN** the playing station's stream drops while the listener is listening
- **THEN** the app starts the same station again
- **AND** the listener does nothing

#### Scenario: each further attempt waits longer
- **WHEN** an attempt fails again
- **THEN** the app waits longer than it waited before the attempt that just failed

#### Scenario: a station that keeps dropping is given up on
- **WHEN** the attempts reach the limit
- **THEN** the app stops retrying
- **AND** reports the reason in one sentence

### Requirement: A station that never plays is not retried

The app SHALL report a station that fails on its first attempt at once, without
waiting or trying again.

#### Scenario: a station that answers with an error is reported at once
- **WHEN** the station refuses the first connection
- **THEN** the app reports the reason in one sentence
- **AND** waits for the listener before trying anything else

### Requirement: The window shows a reconnect

The window SHALL show that the playing station dropped and is being retried, and
SHALL clear that message when the station plays again.

#### Scenario: the window says the station is reconnecting
- **WHEN** the playing station's stream drops and a retry is waiting
- **THEN** the window says the station is reconnecting
- **AND** says how long the wait is

#### Scenario: playing again clears the message
- **WHEN** the station plays again after a drop
- **THEN** the reconnect message is gone
- **AND** the format line is back

### Requirement: A stream that stops sending audio is treated as dropped

The app SHALL stop listening to a station that keeps its connection open but
sends no audio for longer than its silence limit, SHALL report the stream as
stopped, and SHALL start the station again under the reconnect rules.

#### Scenario: a silent stream is given up on
- **WHEN** the station keeps the connection open and sends no audio
- **THEN** the app stops listening within its silence limit
- **AND** reports that the stream stopped

#### Scenario: a stream that keeps sending audio is not interrupted
- **WHEN** the station sends audio slowly for longer than the silence limit
- **THEN** the app keeps reading it

#### Scenario: a silent stream is started again
- **WHEN** a playing station goes silent
- **THEN** the app starts the station again

### Requirement: The sound can be paused and played again

The app SHALL stop the sound when the listener pauses, SHALL keep reading the
station while it is paused, and SHALL play the station again at live when the
listener plays.

#### Scenario: a paused station goes silent
- **WHEN** the listener pauses the playing station
- **THEN** no sound reaches the output
- **AND** the window shows that it is paused

#### Scenario: playing again continues at live
- **WHEN** the listener plays a station that was paused for a while
- **THEN** the sound is the station's current audio, not the audio from when it
  was paused

#### Scenario: the listening time stops while paused
- **WHEN** the station is paused
- **THEN** the window's listening time does not advance
- **AND** it continues from there when the listener plays again

### Requirement: The sound has a volume

The app SHALL play at the volume the listener chooses, from silent to full, and
SHALL keep that choice when another station starts.

#### Scenario: the volume scales the sound
- **WHEN** the volume is set below full
- **THEN** every sample is played quieter by that fraction
- **AND** at the lowest setting the output is silent

#### Scenario: the volume is kept for the next station
- **WHEN** the listener starts another station
- **THEN** it plays at the same volume

### Requirement: The volume is what the listener left it at

The app SHALL play at the volume set in the last session when it next starts,
and SHALL show that volume on the slider.

#### Scenario: the window opens at the volume you left it
- **WHEN** the last session set the volume below full
- **THEN** the next session plays at that volume
- **AND** the slider shows it

#### Scenario: a volume the file cannot mean is full
- **WHEN** the remembered volume is not a number from silent to full
- **THEN** the app opens at full volume
