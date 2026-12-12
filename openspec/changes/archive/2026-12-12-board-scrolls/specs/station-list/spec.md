# station-list

## ADDED Requirements

### Requirement: Every card keeps one size

The window SHALL draw every card at the same fixed width and height at every
size of the window, and SHALL keep the same gap between every two neighbouring
cards, in both directions.

#### Scenario: every card keeps one size
- **WHEN** the listener resizes the window
- **THEN** every card keeps the same width and height
- **AND** the gaps between cards stay even

### Requirement: The board scrolls when it does not fit

The window SHALL open at a size that does not follow the length of the playlist,
and SHALL NOT lay a card out under the window's edge where the listener cannot
reach it. When the cards do not fit the window, the board SHALL scroll so that
every card can be reached.

#### Scenario: a long playlist scrolls in a short window
- **WHEN** the playlist holds more stations than a short window can show
- **THEN** the board scrolls
- **AND** scrolling brings the last station's card into the window

#### Scenario: the window opens at its own size whatever the playlist
- **WHEN** the app opens a longer playlist than the one it opens with
- **THEN** the window opens at the same size
- **AND** the board scrolls rather than the window growing

## REMOVED Requirements

### Requirement: The window never hides a station

Replaced by "The board scrolls when it does not fit". A window shorter than the
board no longer has to be forbidden: the board scrolls, so every card is reachable
at every size the window allows.
