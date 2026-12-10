# Design

## The policy, apart from the network

`src/retry.rs` owns two things and no I/O.

`Backoff` hands out the wait before each further attempt: one second, doubling,
capped at thirty seconds, five attempts in all. It returns `None` once they are
spent.

`reconnect(attempt, wait, waiting, stop)` runs an attempt, waits, and runs it
again. Each part is a closure, so a test drives it with a scripted attempt that
drops twice and then plays, records the waits it was asked for, and passes a stop
flag that is already set. It returns one of four outcomes: the stream ended, the
listener stopped it, it never played, or the attempts ran out.

`Attempt` is what the worker reports for one connection: `Ended` when the stream
finished on its own, `Dropped(reason)` when it was playing and then failed,
`Refused(reason)` when it never got as far as playing. The distinction is what
keeps a mistyped address from waiting thirty-one seconds before it is reported.

## The worker

`Player::play` keeps its thread and its request id. Inside the thread it runs
`reconnect`, and each `attempt` opens the stream, announces `Started` with the
format the decoder reports, and plays. The wait callback sends
`Event::Reconnecting { attempt, seconds }`, and the wait itself sleeps in small
slices so the stop flag ends it promptly when the listener picks another station.
A reconnect resets the backoff, so a long session that drops once an hour still
gets five fresh attempts each time.

## The window

The reconnect message is the existing status line, so the listener sees one line
that either names a failure, says a retry is waiting, or shows the format. The
elapsed time is kept as a base plus the seconds the play loop reports: a
reconnect starts the loop's count again at one, and the window adds the base, so
the listening time does not fall back to zero mid-session.
