# station-list

## MODIFIED Requirements

### Requirement: Every station is a cover on the board

The window SHALL show each station of the playlist as a card, SHALL lay the cards
out in the playlist's order, and SHALL show on each card the station's own name
over a background that belongs to that station. The card of the station that is
playing SHALL be the one card that stands out: it alone SHALL keep its full
strength and carry a ring, and every other card SHALL recede.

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

#### Scenario: the playing card stands out from the board
- **WHEN** a station is playing
- **THEN** its card is drawn at full strength with a ring
- **AND** every other card is drawn held back

#### Scenario: a board with nothing playing is even
- **WHEN** no station is playing
- **THEN** every card is drawn at full strength
- **AND** no card carries a ring

#### Scenario: a paused station is still the marked card
- **WHEN** the listener pauses the station that is playing
- **THEN** its card is still the one that stands out
- **AND** its card says it is paused
