# playback

## ADDED Requirements

### Requirement: The volume is what the listener left it at

The app SHALL play at the volume set in the last session when it next starts,
and SHALL show that volume on the slider.

#### Scenario: the window opens at the volume you left it
- **WHEN** the last session set the volume below full
- **THEN** the next session plays at that volume
- **AND** the slider shows it

#### Scenario: a volume the file cannot mean is full
- **WHEN** the remembered volume is not a number from silent to full
- **THEN** the app opens at full volume
