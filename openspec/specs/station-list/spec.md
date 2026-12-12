# station-list Specification

## Purpose

TBD - created by archiving change station-table. Update Purpose after archive.

## Requirements

### Requirement: State that cannot be read is ignored

The app SHALL open at its defaults when the remembered state is missing,
unreadable, or not in the shape it expects, and SHALL NOT stop or report an
error because of it.

#### Scenario: an unreadable state file opens the window at its defaults
- **WHEN** the remembered state cannot be read or holds nonsense
- **THEN** the window opens with nothing selected and in playlist order
- **AND** the app keeps running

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

### Requirement: A card plays and pauses its station

The app SHALL start a station when its card is pressed, SHALL stop the sound when
the card of the playing station is pressed, and SHALL start it again at live when
it is pressed once more.

#### Scenario: pressing a card plays that station
- **WHEN** the listener presses a card
- **THEN** that station plays
- **AND** its card is the one marked as playing

#### Scenario: pressing the playing card pauses and plays it again
- **WHEN** the listener presses the card of the station that is playing
- **THEN** the sound stops and the card says it is paused
- **AND** pressing it again plays the station at live

### Requirement: The window remembers the station

The app SHALL open with the station that was playing or selected when it last
closed highlighted, and SHALL NOT start it by itself.

#### Scenario: the window opens on the last station
- **WHEN** the app starts on a playlist that holds the station selected in the
  last session
- **THEN** that station's card is marked
- **AND** nothing plays

#### Scenario: a station that left the playlist leaves nothing selected
- **WHEN** the station remembered from the last session is not in this playlist
- **THEN** no card is marked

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
