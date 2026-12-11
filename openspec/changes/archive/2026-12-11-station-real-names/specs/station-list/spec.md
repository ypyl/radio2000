# station-list

## MODIFIED Requirements

### Requirement: Every station is a cover on the board

The window SHALL show each station of the playlist as a card, SHALL lay the cards
out in the playlist's order, and SHALL show on each card the station's own name
over a background that belongs to that station. The card of the station that is
playing SHALL be marked as playing.

#### Scenario: a playlist's stations are cards in its order
- **WHEN** the app opens a playlist of seven stations
- **THEN** the window shows seven cards
- **AND** they run left to right and then down in the playlist's order

#### Scenario: every known station has a background of its own
- **WHEN** the window shows a playlist of the stations the app was built with
- **THEN** every card carries a background
- **AND** no two of those stations carry the same one

#### Scenario: a station the app was not built with still gets a background
- **WHEN** the playlist holds a station the app knows nothing about
- **THEN** its card carries a background of its own
- **AND** the station still plays

#### Scenario: a station the playlist misnames shows its real name
- **WHEN** the playlist titles a station with a directory identifier or with
  another station's name
- **THEN** its card shows the name the station is known by

#### Scenario: a station the app does not know keeps the playlist's title
- **WHEN** the playlist holds a station the app knows nothing about
- **THEN** its card shows the title the playlist gave it
