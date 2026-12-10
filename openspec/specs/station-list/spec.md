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

### Requirement: The stations are cards on a board

The window SHALL show each station of the playlist as a card, SHALL lay the cards
out in the playlist's order, and SHALL show on each card the station's name and
style. The card of the station that is playing SHALL also show what it is
playing.

#### Scenario: a playlist's stations are cards in its order
- **WHEN** the app opens a playlist of seven stations
- **THEN** the window shows seven cards
- **AND** they run left to right and then down in the playlist's order

#### Scenario: the playing card says what is playing
- **WHEN** a station starts playing
- **THEN** its card shows the now-playing title, the codec, the bitrate, the
  sample rate, the channel layout and how long it has been playing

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

### Requirement: A card shows the station's style

The app SHALL show the style a station announced or the style its directory gave
it, and SHALL keep that style for the next session.

#### Scenario: a style a station announces appears on its card
- **WHEN** a station that announces a style starts playing
- **THEN** its card shows that style
- **AND** the style is still there after the app is started again

#### Scenario: a station with no known style shows nothing
- **WHEN** a station has announced no style and its directory gave none
- **THEN** its card shows no style
- **AND** the station still plays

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
