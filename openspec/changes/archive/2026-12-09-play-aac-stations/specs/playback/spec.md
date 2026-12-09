# playback

## ADDED Requirements

### Requirement: AAC stations play

The app SHALL play the AAC streams in the listener's list, including the low-rate
HE-AAC ones that report a lower sample rate and mono output.

#### Scenario: an AAC stream is decoded to playable samples
- **WHEN** the app is given an AAC stream it can read
- **THEN** its audio is decoded at the stream's own sample rate and channel count

### Requirement: A codec the build does not have is named plainly

The app SHALL say in one sentence that it cannot play the stream's audio, and
SHALL name the formats it does play, instead of showing a raw decoder
diagnostic.

#### Scenario: an unsupported codec is reported plainly
- **WHEN** the stream's audio uses a codec the build does not include
- **THEN** the app reports that it cannot play the stream's audio
- **AND** the message names the formats it does play
