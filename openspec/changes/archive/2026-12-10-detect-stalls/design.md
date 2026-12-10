# Design

## Where the limit lives

`reqwest`'s blocking client already applies its `timeout` to each read, not to
the whole request, and its default is thirty seconds. A radio stream is meant to
last hours, so the per-read reading is the one that helps: a total request
deadline would cut every listen short.

So the change is a named constant and a shorter value, not a new mechanism:
`stream::SILENCE` is ten seconds and `open` passes it to the client. A test
cannot wait ten seconds twice in a suite, so `stream::open_within` takes the
limit as an argument and `open` passes the constant.

## What the listener sees

A read that times out is an I/O error, which the decoder hands back as a stream
error. That is the same path a closed socket takes, so no new event is needed:
the audio worker sees `Dropped`, reports `Reconnecting`, waits, and tries again.
The one sentence the listener ends up with, after the attempts are spent, names
the socket operation. That is honest and rare; making it prettier would mean
classifying an error inside an I/O error, which the client does not preserve.

## The tests

Two servers on `127.0.0.1`, each serving the tone fixture with
`icy-metaint: 0`, which is the plain byte stream a station without metadata
sends. The silent one writes the headers and stops, and the test asserts an
error inside a second. The slow one writes a kilobyte every few dozen
milliseconds, so the whole fixture takes longer than the read limit, and the
test asserts it plays to the end. That pair is what proves the limit is per
read and not per stream.
