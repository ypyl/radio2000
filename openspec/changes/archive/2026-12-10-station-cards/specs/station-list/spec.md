# station-list

## ADDED Requirements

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

#### Scenario: an unreadable state file opens the window at its defaults
- **WHEN** the remembered state cannot be read or holds nonsense
- **THEN** the window opens with no station marked
- **AND** the app keeps running

## REMOVED Requirements

### Requirement: The window lists the stations of a playlist

Replaced by "The stations are cards on a board".

### Requirement: One station is selected, and selecting it plays it

Replaced by "A card plays and pauses its station".

### Requirement: The playing row shows what the station announces

Its card now carries it.

### Requirement: The list sorts by a column

A board of cards has no columns and nothing to sort.

### Requirement: The listener moves between stations

There is no Previous and no Next: a card is how a station starts.

### Requirement: The window remembers the station and the sort

Replaced by "The window remembers the station": there is no sort to remember.

### Requirement: The list shows each station's style

Replaced by "A card shows the station's style".
