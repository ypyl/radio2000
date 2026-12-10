# Design

## The policy, apart from the network

`src/retry.rs` owns two things and no I/O.

`Backoff` hands out the wait before each further attempt: one second, doubling,
capped at thirty seconds, five attempts in all. It returns `None` once they are
spent.

`reconnect(attempt, sleep, waiting, stop)` runs an attempt, waits, and runs it
again. Each part is a closure, so a test drives it with a scripted attempt,
records the waits it was asked for, and passes a stop flag that is already set.
It returns one of three outcomes: the listener stopped it, it never played, or
the attempts ran out.

`Attempt` is what the worker reports for one connection: `Dropped(reason)` when
the listen returned, cleanly or not, and `Refused(reason)` when it never got as
far as playing. A live station has no end, so the socket closing is a drop. The
distinction is what keeps a mistyped address from waiting thirty-one seconds
before it is reported.

The five waits belong to the listen, not to the connection: they are not reset
when a station plays after a retry, or a station that flaps every few seconds
would never be given up on.

## The worker

`Player::play` keeps its thread and its request id. Inside the thread it runs
`reconnect`, and each attempt opens the stream, announces `Started` with the
format the decoder reports, and plays. The wait callback sends
`Event::Reconnecting { attempt, seconds }`.

The wait itself sleeps in slices of a tenth of a second, so a new station ends
it promptly instead of waiting out the whole delay. An outcome other than
`Stopped` becomes one failure sentence in the status line.

## The window

The reconnect message is the existing status line, so the listener sees one line
that either names a failure, says a retry is waiting, or shows the format. A
`Started` event clears the message, so the format line comes back by itself.

The elapsed time is kept as a base plus the seconds the play loop reports: a
reconnect starts the loop's count again at one, and the window adds the base, so
the listening time does not fall back to zero mid-session.
