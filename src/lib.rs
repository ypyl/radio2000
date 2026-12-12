//! radio2000 plays one live radio station.
//!
//! The chain is: a stream reader that strips the station's metadata blocks, a
//! decoder, and an output sink. Every part below the network is callable from a
//! test with a file or a byte slice, so the risky framing code needs neither a
//! socket nor a sound card.

pub mod app;
pub mod engine;
pub mod error;
pub mod icy;
pub mod list;
pub mod player;
pub mod playlist;
pub mod resample;
pub mod retry;
pub mod scene;
pub mod sink;
pub mod somafm;
pub mod stations;
pub mod status;
pub mod store;
pub mod stream;

pub use error::{Error, Result};
