# playback

## ADDED Requirements

### Requirement: A sound device that stops is treated as dropped

The app SHALL give up waiting for a sound device that stops taking audio within
a bounded time instead of waiting forever, and SHALL treat the station as
dropped: the card says the station is being retried, and the station is started
again under the same retry rules as a stream that drops.

#### Scenario: a device that stops is treated as dropped
- **WHEN** the sound device stops taking audio while a station plays
- **THEN** the app stops waiting for it within a few seconds
- **AND** the station is treated as dropped and started again under the retry
  rules
