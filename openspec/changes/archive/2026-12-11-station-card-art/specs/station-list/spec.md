# station-list

## ADDED Requirements

### Requirement: Every station is a cover on the board

The window SHALL show each station of the playlist as a card, SHALL lay the cards
out in the playlist's order, and SHALL show on each card the station's name over a
background that belongs to that station. The card of the station that is playing
SHALL be marked as playing.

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

### Requirement: A card's name stays readable

The app SHALL keep the name on every card readable against the background behind
it, at a contrast of at least 4.5 to 1, whichever window appearance is in use.

#### Scenario: every card's name meets the contrast floor
- **WHEN** the window shows a playlist of stations
- **THEN** every card's name meets a contrast of at least 4.5 to 1 with the
  background behind it

### Requirement: A card says what is happening to its station

The card of a station that is paused, being retried, or that failed SHALL say so
in one short line under the station's name. The card of a station that is playing
SHALL carry no such line.

#### Scenario: a paused station says it is paused
- **WHEN** the listener pauses the station that is playing
- **THEN** its card says it is paused
- **AND** the rest of the board is unchanged

#### Scenario: a station being retried says so
- **WHEN** the playing station's stream drops and a retry is waiting
- **THEN** its card says the station is being retried
- **AND** says how long the wait is

#### Scenario: a station that failed says why
- **WHEN** the station the listener pressed cannot be played
- **THEN** its card says why, in one line
- **AND** no station is marked as playing

## REMOVED Requirements

### Requirement: The stations are cards on a board

Replaced by "Every station is a cover on the board". The card no longer says what
the station is playing; it says which station it is, through the cover.

### Requirement: A card shows the station's style

The cover carries the station's character now, and the card shows only the name.
The style a station announces is still kept for a later change, but it is no
longer displayed on the card.
