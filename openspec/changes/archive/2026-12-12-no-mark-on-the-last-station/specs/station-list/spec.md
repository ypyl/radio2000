# station-list

## MODIFIED Requirements

### Requirement: The window remembers the station

The app SHALL keep the station that was playing or selected when it last closed
selected, and SHALL NOT start it by itself. The window SHALL NOT mark the
selected station: while nothing plays, every card SHALL be drawn the same.

#### Scenario: the window opens on the last station
- **WHEN** the app starts on a playlist that holds the station selected in the
  last session
- **THEN** that station is selected
- **AND** nothing plays
- **AND** no card is drawn differently from the others

#### Scenario: a station that left the playlist leaves nothing selected
- **WHEN** the station remembered from the last session is not in this playlist
- **THEN** no card is marked
