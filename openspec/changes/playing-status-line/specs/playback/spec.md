# playback

## ADDED Requirements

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
