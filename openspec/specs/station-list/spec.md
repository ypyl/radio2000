# station-list Specification

## Purpose

TBD - created by archiving change station-table. Update Purpose after archive.

## Requirements

### Requirement: The window lists the stations of a playlist

The app SHALL open a playlist file given on the command line and SHALL show its
stations in the order the file lists them. A line the app cannot read SHALL be
skipped without losing the rest of the playlist.

#### Scenario: a playlist's stations are listed in its order
- **WHEN** the app opens a playlist that names three stations
- **THEN** the window lists those three stations in the same order

#### Scenario: a broken line is skipped, not fatal
- **WHEN** a playlist holds one line that is not a station
- **THEN** the other stations are listed
- **AND** the window still opens

### Requirement: One station is selected, and selecting it plays it

The app SHALL keep exactly one station selected at a time, SHALL start that
station when the listener selects it, and SHALL mark the playing station in the
list.

#### Scenario: selecting a station starts it
- **WHEN** the listener selects a station
- **THEN** that station's audio plays
- **AND** the row shows the playing mark

#### Scenario: the playing mark moves
- **WHEN** the listener selects another station
- **THEN** the mark leaves the first row
- **AND** appears on the new one

### Requirement: The playing row shows what the station announces

The app SHALL show the playing station's now-playing title in its row, replacing
it as the station reports new titles, and SHALL keep the last title when an
update carries none.

#### Scenario: the playing row follows the station
- **WHEN** the playing station announces a new title
- **THEN** its row shows the new title
- **AND** the rows that are not playing do not change

### Requirement: The list sorts by a column

The app SHALL sort the list by station name or by the station's style when the
listener asks, and SHALL keep the selection on the same station after sorting.
Rows with no style sort after the rows that have one, in either direction.

#### Scenario: sorting reorders the list
- **WHEN** the listener sorts by station name
- **THEN** the rows appear in that order
- **AND** the selected station is still the same station

#### Scenario: sorting by style reorders the list
- **WHEN** the listener sorts by style
- **THEN** the rows appear in style order
- **AND** rows with no style are last

### Requirement: The listener moves between stations

The app SHALL start the next or the previous station in the current list order
when asked, and SHALL wrap at the ends.

#### Scenario: next starts the following station
- **WHEN** the listener asks for the next station
- **THEN** the station after the current one plays
- **AND** at the end of the list the first one plays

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

### Requirement: The list shows each station's style

The app SHALL show the style a station announces or the style its directory gives
it, and SHALL keep that style for the next session.

#### Scenario: a style a station announces appears in its row
- **WHEN** a station that announces a style starts playing
- **THEN** its row shows that style
- **AND** the style is still there after the app is started again

#### Scenario: a station with no known style shows nothing
- **WHEN** a station has announced no style and its directory gave none
- **THEN** its style cell is empty
- **AND** the station still plays
