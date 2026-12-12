# station-list

## ADDED Requirements

### Requirement: The window opens on the stations the app carries

The app SHALL open the window on the stations it carries.

#### Scenario: the window opens on the app's own stations
- **WHEN** the app starts
- **THEN** the window shows the stations the app carries
- **AND** the listener needed no file

## REMOVED Requirements

### Requirement: A station directory becomes a playlist

There is no import and no command line to ask for one. The list is the app's own,
in `src/stations.rs`.

### Requirement: A station's own words cannot break the playlist

The playlist reader goes with the import. The app carries its stations in code,
so no untrusted playlist line reaches the list.

### Requirement: The window opens on a station list the app carries

Replaced by "The window opens on the stations the app carries": the app no longer
opens a playlist the listener names, because it takes no arguments.
