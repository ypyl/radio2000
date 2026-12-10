# playback

## ADDED Requirements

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
