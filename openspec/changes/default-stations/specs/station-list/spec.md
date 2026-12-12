# station-list

## ADDED Requirements

### Requirement: The window opens on a station list the app carries

The app SHALL open the window on the stations it carries when the listener gives
it no playlist, and SHALL open a playlist the listener names instead of them.

#### Scenario: the window opens on the app's own stations
- **WHEN** the app starts with no playlist
- **THEN** the window shows the stations the app carries
- **AND** the listener needed no file

#### Scenario: a playlist replaces the app's own stations
- **WHEN** the app starts with a playlist
- **THEN** the window shows that playlist's stations
- **AND** none of the app's own stations appears unless the playlist holds it
