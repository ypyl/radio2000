//! Playing a station beside the window.
//!
//! The window never blocks on a socket or a device: a request takes a worker
//! thread, and a newer request stops the older one by setting its flag. Every
//! update carries the request id, so a thread that was already on its way out
//! cannot overwrite the state of the station that replaced it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::engine;
use crate::sink::CpalSink;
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
        /// Samples per second the decoder reports.
        sample_rate: u32,
        /// Channel count the decoder reports.
        channels: u16,
    },
    /// A whole second of audio has been played since the listen started.
    Tick { id: u64, seconds: u64 },
    /// The station announced a new track title.
    Title { id: u64, title: String },
    /// The listen ended on its own, or was replaced.
    Ended { id: u64 },
    /// The station or the device refused.
    Failed { id: u64, message: String },
}

struct Listen {
    stop: Arc<AtomicBool>,
}

/// Starts listens and stops the previous one.
pub struct Player {
    current: Mutex<Option<Listen>>,
    generation: Mutex<u64>,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            current: Mutex::new(None),
            generation: Mutex::new(0),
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
            }) {
                previous.stop.store(true, Ordering::Relaxed);
            }
            id
        };

        let events = Arc::new(on_event);
        std::thread::spawn(move || {
            let titles = Arc::clone(&events);
            let station = match stream::open(&address, move |title| {
                titles(Event::Title {
                    id,
                    title: title.to_string(),
                });
            }) {
                Ok(station) => station,
                Err(err) => {
                    events(Event::Failed {
                        id,
                        message: err.to_string(),
                    });
                    return;
                }
            };

            let started = (
                station.name.clone(),
                codec_label(station.content_type.as_deref()),
                station.bitrate.clone(),
            );
            let started_events = Arc::clone(&events);
            let mut on_progress = move |progress: engine::Progress| match progress {
                engine::Progress::Format(format) => started_events(Event::Started {
                    id,
                    name: started.0.clone(),
                    codec: started.1.clone(),
                    bitrate: started.2.clone(),
                    sample_rate: format.sample_rate,
                    channels: format.channels,
                }),
                engine::Progress::Second(seconds) => started_events(Event::Tick { id, seconds }),
            };

            let mut sink = CpalSink::new();
            let report =
                engine::play_until(station.reader, &mut sink, None, &stop, &mut on_progress);
            match report {
                Ok(_) => events(Event::Ended { id }),
                Err(err) => events(Event::Failed {
                    id,
                    message: err.to_string(),
                }),
            }
        });
        id
    }

    /// Stops the current listen, if any.
    pub fn stop(&self) {
        let mut current = self.current.lock().unwrap_or_else(|err| err.into_inner());
        if let Some(listen) = current.take() {
            listen.stop.store(true, Ordering::Relaxed);
        }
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
