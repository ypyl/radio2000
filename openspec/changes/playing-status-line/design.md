# Design

## Where the elapsed time comes from

A timer thread beside the audio would keep counting while the stream is stalled
or gone, and the next change (reconnect) has to show exactly that. So the count
comes from the play loop, which knows how many frames it has written: it reports
a whole-second mark whenever the frames written cross one second.

`engine::play_until` takes one callback that carries either the stream's format
or an elapsed second, instead of the format-only callback it takes today. The
command line uses the format arm and ignores the seconds. The audio worker turns
the arms into the window's events.

## What the window keeps

`AppState` keeps the format it was told and the elapsed seconds it was told.
The line is built on demand from the codec, the bitrate (already on the list),
the sample rate, the channel count and the seconds, so a tick redraws it without
copying state.

The failures that write a sentence already write to the same line, and they take
precedence: a station that refused shows the reason, not an empty format.

## Text

`status::format_line` and `status::elapsed` are pure and tested. Hours are
two digits, the channel layout is `mono` for one channel and `stereo` for two,
and a missing bitrate reads `bitrate unknown`, which is what the command line
already prints.
