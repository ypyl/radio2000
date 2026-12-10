# playback

## ADDED Requirements

### Requirement: A stream that stops sending audio is treated as dropped

The app SHALL stop listening to a station that keeps its connection open but
sends no audio for longer than its silence limit, SHALL report the stream as
stopped, and SHALL start the station again under the reconnect rules.

#### Scenario: a silent stream is given up on
- **WHEN** the station keeps the connection open and sends no audio
- **THEN** the app stops listening within its silence limit
- **AND** reports that the stream stopped

#### Scenario: a stream that keeps sending audio is not interrupted
- **WHEN** the station sends audio slowly for longer than the silence limit
- **THEN** the app keeps reading it

#### Scenario: a silent stream is started again
- **WHEN** a playing station goes silent
- **THEN** the app starts the station again
