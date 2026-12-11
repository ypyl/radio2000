# playback

## ADDED Requirements

### Requirement: The window's title names what is playing

While a station plays, the window's title SHALL name the station and, when the
station has announced one, the track it is playing. A station that has announced
no track SHALL still be named. While no station plays, the title SHALL name the
app. A title the station leaves empty SHALL keep the last one.

#### Scenario: the title names the station and the track
- **WHEN** a station announces that it is playing a track
- **THEN** the window's title names the station and that track

#### Scenario: a new track replaces the title
- **WHEN** the station announces another track
- **THEN** the window's title names the new track
- **AND** no longer names the previous one

#### Scenario: a station that announces no track is still named
- **WHEN** the playing station has announced no track
- **THEN** the window's title names the station

#### Scenario: a window with nothing playing names the app
- **WHEN** no station is playing
- **THEN** the window's title names the app
