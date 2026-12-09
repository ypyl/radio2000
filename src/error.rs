//! One error type, one sentence for the listener.

use std::fmt;

/// Everything that can stop a listen.
#[derive(Debug)]
pub enum Error {
    /// The local side failed: a file, a device, a closed pipe.
    Io(std::io::Error),
    /// The address could not be reached, or answered with a failure.
    Http(String),
    /// The bytes are not a stream this build can play.
    Stream(String),
    /// The output device refused to open or failed while playing.
    Audio(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // The address is already inside the message where the caller had one.
            Error::Io(err) => write!(f, "{err}"),
            Error::Http(message) | Error::Stream(message) | Error::Audio(message) => {
                f.write_str(message)
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}

/// The crate's result, so call sites read `Result<()>`.
pub type Result<T> = std::result::Result<T, Error>;
