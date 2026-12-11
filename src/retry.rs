//! Keeping a listen alive when the station drops.
//!
//! A live station ends for reasons the listener did not choose: the socket
//! closes, the server restarts, the network blinks. This module owns when to try
//! again and how long to wait, with no socket and no clock of its own, so a test
//! drives the whole decision.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// The wait before the first further attempt.
const FIRST_WAIT: Duration = Duration::from_secs(1);
/// How many further attempts a listen gets. The waits double from
/// [`FIRST_WAIT`], so five attempts wait one, two, four, eight and sixteen
/// seconds before the station is given up on.
const ATTEMPTS: u32 = 5;

/// The wait before each further attempt, doubling on every attempt.
#[derive(Debug)]
pub struct Backoff {
    waits: u32,
    next: Duration,
}

impl Default for Backoff {
    fn default() -> Self {
        Backoff {
            waits: 0,
            next: FIRST_WAIT,
        }
    }
}

impl Backoff {
    /// A backoff that has waited for nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The wait before the next attempt, or `None` when they are spent.
    pub fn next_wait(&mut self) -> Option<Duration> {
        if self.waits >= ATTEMPTS {
            return None;
        }
        let wait = self.next;
        self.next = self.next.saturating_mul(2);
        self.waits += 1;
        Some(wait)
    }

    /// How many waits have been handed out.
    pub fn waits(&self) -> u32 {
        self.waits
    }
}

/// What one connection did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attempt {
    /// It played, and then the stream ended or dropped.
    Dropped(String),
    /// It never got as far as playing.
    Refused(String),
}

/// How a run of attempts ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The listener stopped the listen, so nothing more is tried.
    Stopped,
    /// It never played, so it was not retried.
    Refused(String),
    /// The attempts are spent, with the reason the last one gave.
    GaveUp(String),
}

/// Runs the attempt again after a drop, waiting longer each time.
///
/// `attempt` connects and plays once. `waiting` hears about each wait before it
/// starts, so the window can say what is happening. `sleep` is the wait itself,
/// and a test passes one that returns at once. Setting `stop` ends the run
/// without another attempt.
pub fn reconnect<A, S, W>(
    mut attempt: A,
    mut sleep: S,
    mut waiting: W,
    stop: &AtomicBool,
) -> Outcome
where
    A: FnMut() -> Attempt,
    S: FnMut(Duration),
    W: FnMut(u32, Duration),
{
    let mut backoff = Backoff::new();
    loop {
        if stopped(stop) {
            return Outcome::Stopped;
        }
        let reason = match attempt() {
            Attempt::Dropped(reason) => reason,
            // A first connection that never played is a mistyped address or a
            // refused one, not a drop: report it instead of waiting half a
            // minute for the same answer.
            Attempt::Refused(reason) if backoff.waits() == 0 => return Outcome::Refused(reason),
            Attempt::Refused(reason) => reason,
        };
        let Some(delay) = backoff.next_wait() else {
            return Outcome::GaveUp(reason);
        };
        if stopped(stop) {
            return Outcome::Stopped;
        }
        waiting(backoff.waits(), delay);
        sleep(delay);
        if stopped(stop) {
            return Outcome::Stopped;
        }
    }
}

fn stopped(stop: &AtomicBool) -> bool {
    stop.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: each further attempt waits longer.
    #[test]
    fn each_further_attempt_waits_longer() {
        let mut backoff = Backoff::new();
        let mut waits = Vec::new();
        while let Some(wait) = backoff.next_wait() {
            waits.push(wait);
        }
        assert_eq!(
            waits,
            vec![
                Duration::from_secs(1),
                Duration::from_secs(2),
                Duration::from_secs(4),
                Duration::from_secs(8),
                Duration::from_secs(16),
            ]
        );
        assert_eq!(backoff.waits(), ATTEMPTS);
    }

    /// Scenario: a stream that drops is started again.
    #[test]
    fn a_stream_that_drops_is_started_again() {
        let stop = AtomicBool::new(false);
        let mut calls = 0;
        let mut waits = Vec::new();
        let outcome = reconnect(
            || {
                calls += 1;
                if calls == 2 {
                    // The second attempt plays, then the listener stops.
                    stop.store(true, Ordering::Relaxed);
                }
                Attempt::Dropped("the stream ended".to_string())
            },
            |delay| waits.push(delay),
            |_, _| {},
            &stop,
        );

        assert_eq!(calls, 2, "the station was not started again");
        assert_eq!(waits, vec![Duration::from_secs(1)]);
        assert_eq!(outcome, Outcome::Stopped);
    }

    /// Scenario: a station that keeps dropping is given up on.
    #[test]
    fn a_station_that_keeps_dropping_is_given_up_on() {
        let stop = AtomicBool::new(false);
        let mut calls = 0;
        let outcome = reconnect(
            || {
                calls += 1;
                Attempt::Dropped(format!("drop {calls}"))
            },
            |_| {},
            |_, _| {},
            &stop,
        );

        assert_eq!(calls, 6, "one attempt and five retries");
        assert_eq!(outcome, Outcome::GaveUp("drop 6".to_string()));
    }

    /// Scenario: a station that answers with an error is reported at once.
    #[test]
    fn a_station_that_never_plays_is_not_retried() {
        let stop = AtomicBool::new(false);
        let mut calls = 0;
        let outcome = reconnect(
            || {
                calls += 1;
                Attempt::Refused("the station answered 403".to_string())
            },
            |_| panic!("a refused station waits for nobody"),
            |_, _| panic!("a refused station reports a wait"),
            &stop,
        );

        assert_eq!(calls, 1);
        assert_eq!(
            outcome,
            Outcome::Refused("the station answered 403".to_string())
        );
    }

    #[test]
    fn the_listener_stopping_before_the_first_attempt_tries_nothing() {
        let stop = AtomicBool::new(true);
        let mut calls = 0;
        let outcome = reconnect(
            || {
                calls += 1;
                Attempt::Dropped("gone".to_string())
            },
            |_| {},
            |_, _| {},
            &stop,
        );

        assert_eq!(calls, 0);
        assert_eq!(outcome, Outcome::Stopped);
    }

    #[test]
    fn the_listener_stopping_during_the_wait_ends_the_retries() {
        let stop = AtomicBool::new(false);
        let mut calls = 0;
        let mut waits = Vec::new();
        let outcome = reconnect(
            || {
                calls += 1;
                Attempt::Dropped("gone".to_string())
            },
            |delay| {
                waits.push(delay);
                stop.store(true, Ordering::Relaxed);
            },
            |_, _| {},
            &stop,
        );

        assert_eq!(calls, 1);
        assert_eq!(waits.len(), 1);
        assert_eq!(outcome, Outcome::Stopped);
    }
}
