//! radio2000 is a radio-stream player for Windows.
//!
//! Bootstrap leaves the binary empty on purpose. The first change adds the ICY
//! demuxer, the decoder and the audio output; until then `cargo run` only
//! proves the toolchain builds and the gate runs.

fn main() {
    println!(
        "radio2000 {} (bootstrap: no audio path yet)",
        env!("CARGO_PKG_VERSION")
    );
}
