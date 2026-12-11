# playback

## MODIFIED Requirements

### Requirement: The sound has a volume

The app SHALL play at the volume the listener chooses, from silent to full, and
SHALL keep that choice when another station starts. The rail's position SHALL map
to amplitude on a tapered scale: the first step above silent SHALL play at 0.0009
of full amplitude, the top of the rail at 0.5, and the positions between SHALL
divide that range by the square of their place on the rail. Zero SHALL stay
silent.

#### Scenario: the volume scales the sound
- **WHEN** the volume is set to half the rail
- **THEN** every sample is played at about a quarter of the rail's top amplitude
- **AND** at the lowest setting the output is silent

#### Scenario: the low settings are quiet
- **WHEN** the volume is set to its first step
- **THEN** every sample is played at 0.0009 of full amplitude

#### Scenario: the top of the rail is half amplitude
- **WHEN** the volume is set to the top of the rail
- **THEN** every sample is played at half amplitude

#### Scenario: the volume is kept for the next station
- **WHEN** the listener starts another station
- **THEN** it plays at the same volume
