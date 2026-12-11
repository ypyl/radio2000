# playback

## MODIFIED Requirements

### Requirement: The sound has a volume

The app SHALL play at the volume the listener chooses, from silent to full, and
SHALL keep that choice when another station starts. The setting SHALL be a
position on a tapered scale rather than a fraction of full amplitude: the sound
SHALL follow the square of the setting, so the low end is much quieter than its
share of the range suggests.

#### Scenario: the volume scales the sound
- **WHEN** the volume is set to half
- **THEN** every sample is played at a quarter of full amplitude
- **AND** at the lowest setting the output is silent

#### Scenario: the low settings are quiet
- **WHEN** the volume is set to a tenth
- **THEN** every sample is played at a hundredth of full amplitude

#### Scenario: the volume is kept for the next station
- **WHEN** the listener starts another station
- **THEN** it plays at the same volume
