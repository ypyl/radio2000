# station-list

## ADDED Requirements

### Requirement: A station directory becomes a playlist

The app SHALL turn the stations of a station directory into a playlist file of
its own, SHALL name that file and how many stations it holds, and SHALL leave
the listener's other files alone.

#### Scenario: an imported directory becomes a playlist
- **WHEN** the listener asks for the SomaFM directory
- **THEN** a playlist file of its own holds one entry per station the directory
  lists
- **AND** the app names the file and the number of stations

#### Scenario: an import replaces the file the last import wrote
- **WHEN** the same directory is imported twice
- **THEN** the file holds each station once
- **AND** the listener's own playlist is unchanged

#### Scenario: a directory that cannot be reached writes nothing
- **WHEN** the directory cannot be reached or answers with an error
- **THEN** the app reports it in one sentence
- **AND** exits with a failure status
- **AND** no playlist file is written

### Requirement: A station's own words cannot break the playlist

The app SHALL keep a station's title and address inside the entry they belong
to, so that a title carrying a line break or a playlist directive cannot become
a second entry or a directive.

#### Scenario: a title with a line break stays one entry
- **WHEN** an imported station's title carries a line break and a directive
- **THEN** the playlist holds one entry for that station
- **AND** the title is shown without the line break
