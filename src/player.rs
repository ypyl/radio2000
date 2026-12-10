//! Playing a station beside the window.
//!
//! The window never blocks on a socket or a device: a request takes a worker
//! thread, and a newer request stops the older one by setting its flag. Every
//! update carries the request id, so a thread that was already on its way out
//! cannot overwrite the state of the station that replaced it.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::engine;
use crate::retry;
use crate::sink::{self, CpalSink};
use crate::stream;

/// Everything the worker tells the window.
#[derive(Clone, Debug)]
pub enum Event {
    /// The station answered; these are the facts it announced.
    Started {
        id: u64,
        name: Option<String>,
        codec: Option<String>,
        bitrate: Option<String>,
        /// The style the station announced, if it announced one.
        genre: Option<String>,
        /// Samples per second the decoder reports.
        sample_rate: u32,
        /// Channel count the decoder reports.
        channels: u16,
    },
    /// A whole second of audio has been played since the listen started.
    Tick { id: u64, seconds: u64 },
    /// The stream dropped and a retry is waiting.
    Reconnecting {
        id: u64,
        /// The number of the wait that just started, from one.
        attempt: u32,
        /// How long the wait is.
        seconds: u64,
    },
    /// The station announced a new track title.
    Title { id: u64, title: String },
    /// The station or the device refused.
    Failed { id: u64, message: String },
}

struct Listen {
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
}

/// Starts listens and stops the previous one.
pub struct Player {
    current: Mutex<Option<Listen>>,
    generation: Mutex<u64>,
    /// The volume every listen plays at, as a percentage.
    volume: Arc<AtomicU32>,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            current: Mutex::new(None),
            generation: Mutex::new(0),
            volume: Arc::new(AtomicU32::new(sink::FULL)),
        }
    }
}

impl Player {
    /// A player that has not started anything yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a station and stops whatever was playing.
    ///
    /// Returns the request id every event from this listen carries.
    pub fn play<F>(&self, address: String, on_event: F) -> u64
    where
        F: Fn(Event) + Send + Sync + 'static,
    {
        let stop = Arc::new(AtomicBool::new(false));
        let paused = Arc::new(AtomicBool::new(false));
        let id = {
            let mut generation = self
                .generation
                .lock()
                .unwrap_or_else(|err| err.into_inner());
            *generation += 1;
            let id = *generation;
            let mut current = self.current.lock().unwrap_or_else(|err| err.into_inner());
            if let Some(previous) = current.replace(Listen {
                stop: Arc::clone(&stop),
                paused: Arc::clone(&paused),
            }) {
                previous.stop.store(true, Ordering::Relaxed);
            }
            id
        };

        let events = Arc::new(on_event);
        let volume = Arc::clone(&self.volume);
        std::thread::spawn(move || {
            let attempt = || {
                let titles = Arc::clone(&events);
                let station = match stream::open(&address, move |title| {
                    titles(Event::Title {
                        id,
                        title: title.to_string(),
                    });
                }) {
                    Ok(station) => station,
                    Err(err) => return retry::Attempt::Refused(err.to_string()),
                };

                let started = (
                    station.name.clone(),
                    codec_label(station.content_type.as_deref()),
                    station.bitrate.clone(),
                    station.genre.clone(),
                );
                let started_events = Arc::clone(&events);
                let mut on_progress = move |progress: engine::Progress| match progress {
                    engine::Progress::Format(format) => started_events(Event::Started {
                        id,
                        name: started.0.clone(),
                        codec: started.1.clone(),
                        bitrate: started.2.clone(),
                        genre: started.3.clone(),
                        sample_rate: format.sample_rate,
                        channels: format.channels,
                    }),
                    engine::Progress::Second(seconds) => {
                        started_events(Event::Tick { id, seconds })
                    }
                };

                let mut sink = CpalSink::with_volume(Arc::clone(&volume));
                attempt(engine::play_until(
                    station.reader,
                    &mut sink,
                    None,
                    &stop,
                    &paused,
                    &mut on_progress,
                ))
            };

            let waiting_events = Arc::clone(&events);
            let waiting = move |attempt: u32, delay: Duration| {
                waiting_events(Event::Reconnecting {
                    id,
                    attempt,
                    seconds: delay.as_secs(),
                });
            };
            let sleep = |delay: Duration| {
                // Sliced, so a new station does not wait out the whole delay.
                let until = Instant::now() + delay;
                while Instant::now() < until {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    let left = until.saturating_duration_since(Instant::now());
                    std::thread::sleep(left.min(Duration::from_millis(100)));
                }
            };

            match retry::reconnect(attempt, sleep, waiting, &stop) {
                // A newer listen took over, and its events carry its own id.
                retry::Outcome::Stopped => {}
                retry::Outcome::Refused(reason) => events(Event::Failed {
                    id,
                    message: reason,
                }),
                retry::Outcome::GaveUp(reason) => events(Event::Failed {
                    id,
                    message: format!("could not start the station again: {reason}"),
                }),
            }
        });
        id
    }

    /// Pauses or plays the current listen. Nothing happens without one.
    pub fn set_paused(&self, paused_now: bool) {
        let current = self.current.lock().unwrap_or_else(|err| err.into_inner());
        if let Some(listen) = current.as_ref() {
            listen.paused.store(paused_now, Ordering::Relaxed);
        }
    }

    /// Sets the volume every listen plays at, as a percentage.
    pub fn set_volume(&self, percent: u32) {
        self.volume
            .store(percent.min(sink::FULL), Ordering::Relaxed);
    }

    /// The volume in use, as a percentage.
    pub fn volume(&self) -> u32 {
        self.volume.load(Ordering::Relaxed)
    }

    /// Stops the current listen, if any.
    pub fn stop(&self) {
        let mut current = self.current.lock().unwrap_or_else(|err| err.into_inner());
        if let Some(listen) = current.take() {
            listen.stop.store(true, Ordering::Relaxed);
        }
    }
}

/// Reads one finished connection as a retry decision.
///
/// A live station has no end, so both arms are a drop: the stream ended, or it
/// stopped because the socket closed or went silent.
fn attempt(report: crate::Result<engine::Report>) -> retry::Attempt {
    match report {
        Ok(_) => retry::Attempt::Dropped("the stream ended".to_string()),
        Err(err) => retry::Attempt::Dropped(err.to_string()),
    }
}

/// Turns `content-type` into the label a listener recognises.
pub fn codec_label(content_type: Option<&str>) -> Option<String> {
    let value = content_type?.to_ascii_lowercase();
    let label = if value.contains("mpeg") {
        "MP3"
    } else if value.contains("aac") {
        "AAC"
    } else if value.contains("ogg") {
        "Ogg"
    } else {
        return None;
    };
    Some(label.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: a silent stream is started again.
    #[test]
    fn a_silent_stream_is_started_again() {
        // What a silent stream comes back as: the read limit expired, and the
        // decoder wrapped the I/O error in a stream error.
        let report = Err(crate::Error::Stream(
            "the stream stopped: operation timed out".to_string(),
        ));
        let decision = attempt(report);
        assert!(
            matches!(&decision, retry::Attempt::Dropped(reason) if reason.contains("timed out")),
            "{decision:?} is not a retry"
        );
    }

    #[test]
    fn the_volume_is_kept_at_full_and_below() {
        let player = Player::new();
        assert_eq!(player.volume(), sink::FULL);
        player.set_volume(40);
        assert_eq!(player.volume(), 40);
        player.set_volume(101);
        assert_eq!(player.volume(), sink::FULL);
    }

    #[test]
    fn the_codec_label_follows_the_content_type() {
        assert_eq!(codec_label(Some("audio/mpeg")), Some("MP3".to_string()));
        assert_eq!(codec_label(Some("audio/aacp")), Some("AAC".to_string()));
        assert_eq!(
            codec_label(Some("application/ogg")),
            Some("Ogg".to_string())
        );
        assert_eq!(codec_label(None), None);
    }
}
