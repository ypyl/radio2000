# Threat model

L2, a new local store. Short by design: this is one file in the user's own
profile.

## Assets

- The user's profile directory, which the app writes one file into.
- The listening state itself: one station address and a sort. Nothing secret.
- The app's integrity: it must not be made to read, write or run anything else
  because of what is in the file.

## Entry points and trust boundaries

- The listener runs the app with a playlist path. The playlist is already
  untrusted input and is parsed today.
- The app reads `%APPDATA%\radio2000\state.conf`, which is inside the user's
  profile. Anything running as the same user can write it.
- The app writes the same file through a temporary file in the same directory.
- The station address from the file reaches the same stream opener as an address
  from the playlist. Nothing else from the file is used.

## Threats

| # | Threat | Path | Likelihood | Impact | Mitigation |
|---|---|---|---|---|---|
| 1 | A tampered file selects a station the listener did not choose | state file to selection | Low | Low | The address goes to the same opener as a playlist line; selecting never starts playback, so a tampered file cannot make sound by itself |
| 2 | A huge or endless file makes the app read a lot of memory | state file read | Low | Low | The read is capped at 64 KB and anything past it is ignored |
| 3 | A partial write leaves a file the next start cannot parse | write | Low | Low | The file is written to a temporary name and renamed, so a reader sees the old or the new file; a broken file is treated as absent |
| 4 | A station address in the file is a local path or a non-HTTP scheme | state file to opener | Low | Medium | The stream opener is `reqwest` over HTTP(S), so any other scheme fails on the same path a playlist line would, with one sentence and no file access |
| 5 | The file discloses where the listener listens | file on disk | Low | Low | Accepted: the same user already knows, and the profile is per user |

## Accepted risks

| Risk | Why accepted | Who accepted | Revisit when |
|---|---|---|---|
| The file is plain text in the profile, readable by anything running as the user | The content is a station address and a sort; secrets never go in it | Yauhen Pyl | A key, a token, or any personal data joins the file |
