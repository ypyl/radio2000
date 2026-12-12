# station-list

## ADDED Requirements

### Requirement: The window never hides a station

The window SHALL open at a size that shows every station the app carries, and
SHALL NOT let the listener make it smaller than the size at which every card is
on screen. That floor SHALL follow the number of stations, so a longer list
keeps every card on screen without the listener resizing the window.

#### Scenario: a short window still reaches every station
- **WHEN** the listener makes the window as small as it will go
- **THEN** every station's card is on screen
- **AND** the last station can be pressed without making the window larger
