# station-list

## ADDED Requirements

### Requirement: The window remembers the station and the sort

The app SHALL select the station that was selected when it last closed, SHALL
show the list in the sort that was last chosen, and SHALL not start playing by
itself.

#### Scenario: the window opens on the last station
- **WHEN** the app starts on a playlist that holds the station selected in the
  last session
- **THEN** that station is selected
- **AND** nothing plays

#### Scenario: the last sort is the sort on screen
- **WHEN** the last session sorted by a column in a direction
- **THEN** the window opens with the list in that order
- **AND** the header shows that column and direction

#### Scenario: a station that left the playlist leaves nothing selected
- **WHEN** the station remembered from the last session is not in this playlist
- **THEN** no station is selected
- **AND** the remembered sort still applies

### Requirement: State that cannot be read is ignored

The app SHALL open at its defaults when the remembered state is missing,
unreadable, or not in the shape it expects, and SHALL NOT stop or report an
error because of it.

#### Scenario: an unreadable state file opens the window at its defaults
- **WHEN** the remembered state cannot be read or holds nonsense
- **THEN** the window opens with nothing selected and in playlist order
- **AND** the app keeps running
