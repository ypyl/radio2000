# playback

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: The now-playing line follows the stream

The app SHALL print the track title the station announces inside the stream while
it listens on the command line, SHALL replace it when a new title arrives, and
SHALL keep showing the last title when an update carries none.

#### Scenario: a new title replaces the old one
- **WHEN** the stream announces a new track title
- **THEN** the app shows the new title
- **AND** no longer shows the previous one

#### Scenario: an empty update keeps the previous title
- **WHEN** an update carries no title
- **THEN** the app keeps the previous title
- **AND** prints nothing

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

## REMOVED Requirements

### Requirement: The window shows the playing station's format

The card shows only the station's name. The format stays on the command line,
which still prints what the station announced.

### Requirement: The listening time counts up while a station plays

The card carries only the name, so the window no longer has a place for a
listening time.

### Requirement: The sound can be paused and played again

Replaced by "The sound can be paused and resumed at live": the same behaviour
without the listening-time scenario, which belongs to the removed listening time.
