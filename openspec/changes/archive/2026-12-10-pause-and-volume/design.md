# Design

## Pause without a buffer

A live stream has no position to return to, so pause cannot mean "stop reading
and keep the audio": the socket would fill, the station would drop the
connection, and the reconnect would take seconds. Pause means: keep reading the
stream, discard what it carries, and play the station at live on resume.

The play loop already reads a packet, decodes it, and writes it to the sink. A
pause flag makes it skip the decode and the write, and drain the sink instead.
Draining matters: the output queues up to two seconds of audio, and without it a
pause would play that cushion before falling silent, and a resume would replay
it as if it were current.

Skipping the decode is what keeps the pause cheap: the demuxer consumes the
stream, so the socket stays drained, and no decoder work is done for audio
nobody hears.

## Where the flag lives

`Player` creates one `AtomicBool` per listen, beside the stop flag it already
creates, and hands a reference to the play loop. `Player::set_paused` flips it.
A new station creates a new flag set to false, which is why starting a station
while paused starts it playing.

## Volume

The output sink keeps an `AtomicU32` of percent, shared with `Player`, which
holds the current value and hands a clone to each new sink, so the volume
survives a station change. The device callback reads it once per callback and
multiplies every sample; a percentage below full is a plain multiply, and zero
is silence. `sink::scale` is that multiply, tested on its own.

Applying the volume in the callback rather than in the writing thread means a
slider move is heard within one callback, without touching the decoded buffer.

## The button

The pause button shows what pressing it does: `Pause` while the station plays,
`Play` while it is paused. The window keeps the boolean, so the label and the
action cannot disagree. With no station playing there is no listen to silence,
so pressing it only names the next station's state, and starting a station sets
it back to playing.

## What is not here

The volume is not remembered between sessions. The store has the room for it and
ADR 0004 expects new keys; this change does not need it, and a separate change
can add the key with its own spec line.
