# station-list

## ADDED Requirements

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

## MODIFIED Requirements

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
