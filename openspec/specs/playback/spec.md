# playback Specification

## Purpose

TBD - created by archiving change play-one-station. Update Purpose after archive.

## Requirements

### Requirement: Stream metadata never reaches the audio output

The app SHALL separate the station's metadata from its audio, so that no metadata
byte is decoded, played, or written to a recording.

#### Scenario: metadata bytes are absent from the audio
- **WHEN** the stream interleaves metadata blocks with audio blocks
- **THEN** the bytes handed to the decoder are exactly the stream's audio bytes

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

### Requirement: The sound has a volume

The app SHALL play at the volume the listener chooses, from silent to full, and
SHALL keep that choice when another station starts. The rail's position SHALL map
to amplitude on a tapered scale: the first step above silent SHALL play at 0.0009
of full amplitude, the top of the rail at 0.5, and the positions between SHALL
divide that range by the square of their place on the rail. Zero SHALL stay
silent.

#### Scenario: the volume scales the sound
- **WHEN** the volume is set to half the rail
- **THEN** every sample is played at about a quarter of the rail's top amplitude
- **AND** at the lowest setting the output is silent

#### Scenario: the low settings are quiet
- **WHEN** the volume is set to its first step
- **THEN** every sample is played at 0.0009 of full amplitude

#### Scenario: the top of the rail is half amplitude
- **WHEN** the volume is set to the top of the rail
- **THEN** every sample is played at half amplitude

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

### Requirement: The sound can be paused and resumed at live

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

### Requirement: The window's title names what is playing

While a station plays, the window's title SHALL name the station and, when the
station has announced one, the track it is playing. A station that has announced
no track SHALL still be named. While no station plays, the title SHALL name the
app. A title the station leaves empty SHALL keep the last one.

#### Scenario: the title names the station and the track
- **WHEN** a station announces that it is playing a track
- **THEN** the window's title names the station and that track

#### Scenario: a new track replaces the title
- **WHEN** the station announces another track
- **THEN** the window's title names the new track
- **AND** no longer names the previous one

#### Scenario: a station that announces no track is still named
- **WHEN** the playing station has announced no track
- **THEN** the window's title names the station

#### Scenario: a window with nothing playing names the app
- **WHEN** no station is playing
- **THEN** the window's title names the app

### Requirement: A station's audio plays

The app SHALL decode the audio of the station it plays into playable samples at the
stream's own sample rate and channel count.

#### Scenario: a stream's audio becomes playable samples
- **WHEN** the app plays a stream it can read
- **THEN** its audio is decoded into playable samples at the stream's own sample
  rate and channel count

### Requirement: A sound device that stops is treated as dropped

The app SHALL give up waiting for a sound device that stops taking audio within
a bounded time instead of waiting forever, and SHALL treat the station as
dropped: the card says the station is being retried, and the station is started
again under the same retry rules as a stream that drops.

#### Scenario: a device that stops is treated as dropped
- **WHEN** the sound device stops taking audio while a station plays
- **THEN** the app stops waiting for it within a few seconds
- **AND** the station is treated as dropped and started again under the retry
  rules
