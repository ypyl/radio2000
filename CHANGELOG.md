# Changelog

One entry per user-facing change, newest first, under `## Unreleased`. The rules
are in `AGENTS.md` under **Versions and changelog**.

## Unreleased

## radio2000-v0.3.0

- **A sound device that stops is reported.** If the output device stops taking
  audio, the station no longer hangs in silence: the app gives up on the device,
  says the station is being retried, and starts it again under the reconnect
  rules.

- **A station that cannot play says so at once.** A stream that opens but cannot
  be decoded, or a sound device that will not open, is now reported immediately
  instead of being retried for half a minute as if it had dropped.

- **The board keeps one card size, and scrolls when it cannot fit.** A wider or
  taller window no longer stretches the cards or spreads the lines apart: every
  card is the same size with the same gap, and as many fit on a line as the width
  allows. The window opens at its own size whatever the playlist holds and can be
  made shorter; a board taller than the window scrolls instead of hiding its last
  rows.

## radio2000-v0.2.0

- **The app is a window and nothing else.** The command line, the SomaFM import
  and playlist files have left the program: the release takes no arguments, opens
  on its 27 stations and reads no file besides the state it writes. The list is
  edited in `src/stations.rs`. Everything the window does is unchanged.

## radio2000-v0.1.2

- **The app opens one window, not two.** The release is now built as a Windows
  GUI program, so double-clicking `radio2000.exe` gives the board and no console
  window at all — not even briefly. A development build keeps its console, so the
  command-line modes still print their lines.

## radio2000-v0.1.1

- **The app's file says who made it.** The executable now carries the product
  name, the author (Yauhen Pyl), the copyright, the version of the release and the
  app's icon in its Windows properties and in Task Manager. It is still not
  code-signed, so Windows may warn on first run; the release publishes the zip's
  SHA-256, and the page says how to unblock it.

## radio2000-v0.1.0

- **The app opens on its own stations.** Running it with no arguments opens the
  board of the 27 stations the app was made for: no playlist to keep, no path to
  remember, nothing to set up. `--playlist` still opens any other list, and a
  station address on the command line still plays that one station.

- **Changing station stops the one before it.** Pressing another card used to
  leave up to two seconds of the old station playing over the new one, the length
  of the buffer the sink keeps ahead of the device. The switch is now immediate,
  and nothing from the station you left reaches the output.

- **The volume rail spans the range you use, on a taper.** The number under the
  rail is a position, not a share of the loudness: the first step plays at 0.0009
  amplitude, the top at half amplitude, and the square in between. The quiet
  levels are no longer squeezed into the first two points, and full amplitude is
  out of reach from the rail.

- **The window's title says what is playing.** While a station plays, the title
  bar, the taskbar and Alt-Tab carry the station's own name and the track it
  announced (`Groove Salad · Bonobo - Kerala`); a station with no track is named
  alone, and an idle window keeps `radio2000`.

- **The playing card stands out.** The small `▶` in the card's corner was easy to
  miss, so it is gone. Now the whole board is drawn a little quieter and the
  playing station is the one card at full strength, framed by a thicker ring. A
  paused station stays the highlighted card, and its `paused` line says why it is
  silent.

- **A card calls its station by its real name.** Three of the playlist's titles
  were a directory id or another station's name: `atr1e8aswa5tv (radiojar)` is
  Size Radio, `BAGeL Radio`'s stream is Black Rock FM, and `101.ru personal
  station` is Free Rock. The cards say so now. Your playlist file is left as it
  is.

- **Every station card is its own cover.** The board of identical white cards is
  now a board of small abstract covers: a colour wash and a quiet geometric shape
  picked for what each of the 27 stations plays, with the station's name alone in
  the middle. The playing card is marked with a ring and a `▶`, a paused or failed
  station keeps one short line under its name, and the style, track, codec and
  listening-time lines are gone. A station the app does not know still gets a
  cover, drawn from its address.

- **The volume rail runs down the right edge, and every card is the same width.**
  The rail is as tall as the window instead of a short stub on the left, so the
  whole edge is the target, and the board keeps the room. The last line of the
  board no longer draws its cards wider than the lines above it.

- **The window is a board of station cards.** Each station is a card with its
  name and style; press it to play, press it again to pause. The playing card
  carries the now-playing title, the codec, bitrate and listening time, so there
  is no status bar and no header left to read. The volume is a vertical rail on
  the left, and Previous/Next are gone because a card is how a station starts.

- **The window looks like one app.** Play/Pause is the blue primary button,
  Previous and Next are plain surface buttons that answer the pointer, the
  playing station is marked with a blue arrow instead of a blue row, and the
  volume is a small quiet slider with its level next to it. `DESIGN.md` records
  the rules.

- **The list says what a station plays, not where it streams from.** The Address
  column is gone and a Style column takes its place: the style a station
  announces (`Soundtracks`, `ambient chill`) or the one SomaFM's directory gives
  it at import. Styles are kept, sortable, and fill in as stations play.

- **The app has an icon.** A broadcast mark on the window's own background shows
  in the title bar, on the taskbar and in Alt+Tab, instead of the toolkit's
  default.

- **The list stops leaving a hover trail.** Sweeping the pointer down the
  stations used to leave two or three rows tinted at once while their fade
  caught up. A row now tints and clears immediately, so only the row under the
  pointer shows it.

- **Stations at a rate the sound card does not offer now play.** 101.ru sends
  22050 Hz mono, which the output device does not have, and the app said so
  instead of playing it. The audio is now converted to the device's own format,
  so that station and others like it play, and the stations that already played
  are untouched.

- **The volume is remembered.** Set the slider once and the app opens at that
  volume next time, on every station. A remembered volume that makes no sense
  opens at full.

- **The window uses a fraction of the memory.** It paints itself instead of
  asking the graphics card to: the whole app went from about 80 MB of private
  memory while playing to about 25 MB, which is foobar2000's neighbourhood. The
  window looks the same.

- **Pause and volume.** The window has a Pause button that silences the station
  without dropping the stream: playing again comes back at live, not where it
  stopped, and the listening time stands still while paused. A slider sets the
  volume from silent to full, and the volume is kept when you change station.

- **SomaFM's stations arrive with one command.** `radio2000 --import somafm`
  reads SomaFM's channel directory, resolves each channel to a direct stream,
  and writes a playlist of its own in your profile. It names the file and how
  many stations went in, and a directory it cannot reach is one sentence with no
  file written. A station's title cannot break the playlist it is written into.

- **The window opens where you left it.** Close the app with a station selected
  and a sort chosen, and the next start selects that station (silent until you
  start it) and sorts the list the same way. It keeps that in
  `%APPDATA%\radio2000\state.conf`; a file it cannot read is ignored and the
  window opens at its defaults.

- **A silent station is noticed.** If a station keeps the connection open and
  stops sending sound, the app waits ten seconds and then treats it as dropped:
  the line says it is reconnecting, and the station is started again. Before,
  the wait was thirty seconds and the line named a socket timeout.

- **A station that drops starts again.** If the stream you are listening to
  stops, the app tries the station again, waiting a second and then longer each
  time, up to five attempts. The line under the list says
  `reconnecting in 4s (attempt 3)` while it waits, and the listening time keeps
  counting instead of starting over. A station that never plays still reports
  the reason at once.

- **The window says what is playing.** The line under the list names the playing
  station's codec, bitrate, sample rate and channel layout, then how long you
  have been listening. It starts again from zero when you pick another station.

- **Station names sort the way they read.** Sorting by Station put uppercase
  names first regardless of their letters, so `Chillits` came after `CINEMIX`.

- **AAC stations play.** The stations that serve AAC, including the low-rate
  HE-AAC ones, played silence with a decoder message before. A stream in a codec
  the app does not have now says so in one sentence.

- **Next and Previous scroll to the station they start.** When the new station
  was further down the list, the window did not move to it, so the buttons looked
  like they did nothing.

- **The station names are readable.** They were drawn too light against the
  window's background. The row that is playing now also stays the row that looks
  selected after Next or Previous.

- **The playlist opens in a window.** Point the app at a `.m3u8` and it shows the
  stations you keep there. Select one and it plays, with the now-playing title in
  its row; Previous and Next move through the list, and the headers sort it. A
  window without a screen renders to a PNG, which is how it is checked.

- **SomaFM stations play.** The player named itself in a way that SomaFM refuses,
  so the stations that matter most answered with an error. They now play, and a
  test keeps the name out of the blocked shape.

- **One station plays from the command line.** Give the app a station address and
  it plays it, showing the station's name, codec, bitrate and sample rate, and
  replacing the now-playing line as the station announces new tracks. It stops at
  a duration you give it or when the stream ends, and an address that cannot be
  reached is reported in one line. There is no window yet.

- **The project is set up.** radio2000 now builds with cargo, and the repository
  records its stack, its commands and its conventions. Nothing plays audio yet:
  the first change adds the stream, decode and output path.
