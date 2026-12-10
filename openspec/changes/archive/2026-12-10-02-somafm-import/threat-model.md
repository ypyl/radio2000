# Threat model

L2: a new external integration (SomaFM over HTTPS) and untrusted text written
into a file the listener keeps.

## Assets

- The listener's profile: the import writes one playlist file into it.
- The listener's own playlist: it must never be touched.
- The app's memory and the machine's network: a hostile response must not run
  away with either.

## Entry points and trust boundaries

- The listener runs the command. The output path is fixed by the app, not by
  the command line.
- The app fetches `channels.json` and one `.pls` per channel from SomaFM over
  HTTPS. Both documents are untrusted external input.
- Titles and addresses from those documents are written into a line-oriented
  playlist file and later read back by the app.

## Threats

| # | Threat | Path | Likelihood | Impact | Mitigation |
|---|---|---|---|---|---|
| 1 | A title carrying a line break or `#` directive injects a second entry or a directive into the playlist | JSON to playlist file | Medium | Medium | Control characters are removed and whitespace collapsed before writing, and the address must be `http` or `https`; a test uses a title with both |
| 2 | A hostile or endless body exhausts memory | directory or `.pls` fetch | Low | Medium | Reads are capped (a few megabytes for the directory, 64 KB for a playlist) and a cap that is hit is an error, not a short parse |
| 3 | A channel points at a non-HTTP address | JSON to playlist file | Low | Medium | Only `http` and `https` addresses are written; anything else skips the channel |
| 4 | The directory host stalls the import indefinitely | fetch | Medium | Low | Each request uses a per-read timeout and the import is a command the listener can stop with Ctrl-C; a skipped channel does not stop the rest |
| 5 | The import overwrites the listener's own playlist | file write | Low | High | The output path is fixed to `somafm.m3u8` in the profile and is never taken from the command line |
| 6 | A malicious resolver names a local address | HTTPS to file | Low | Medium | Stations are only written, not opened, by the import; opening one later goes through the same reader as any playlist line |

## Accepted risks

| Risk | Why accepted | Who accepted | Revisit when |
|---|---|---|---|
| The import trusts SomaFM's certificate chain through the bundled roots | That is what TLS is for, and the data is public | Yauhen Pyl | A directory needs a client certificate or a token |
| A station address can point at a private address the listener's machine can reach | The listener already controls their own playlist, which is the same power | Yauhen Pyl | The app starts opening addresses from a source the listener did not choose |
