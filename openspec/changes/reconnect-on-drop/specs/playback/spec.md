# playback

## ADDED Requirements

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
