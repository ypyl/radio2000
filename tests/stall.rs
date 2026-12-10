//! Scenario tests for a station that holds its connection open and goes quiet.
//!
//! Each test starts a server on `127.0.0.1` that speaks just enough HTTP to be
//! a station, serves the tone fixture, and then either goes silent or dribbles
//! the fixture out. The silence limit is milliseconds here, so neither test
//! touches the internet or waits ten seconds.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use radio2000::engine;
use radio2000::sink::Sink;
use radio2000::stream;

/// The response a station sends before its audio.
const HEADERS: &[u8] = b"HTTP/1.1 200 OK\r\n\
Content-Type: audio/mpeg\r\n\
icy-metaint: 0\r\n\
Connection: keep-alive\r\n\
\r\n";

/// A station that serves `payload` in `chunk`-sized pieces, `gap` apart, and
/// then either holds the connection open or closes it.
fn station(payload: Vec<u8>, chunk: usize, gap: Duration, hold_open: bool) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("cannot bind a local port");
    let port = listener
        .local_addr()
        .expect("the listener has no address")
        .port();
    std::thread::spawn(move || {
        let Ok((mut socket, _)) = listener.accept() else {
            return;
        };
        // Read the request, so the response does not race the client's close.
        let mut request = Vec::new();
        let mut byte = [0u8; 1];
        while socket.read_exact(&mut byte).is_ok() {
            request.push(byte[0]);
            if request.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        if socket.write_all(HEADERS).is_err() {
            return;
        }
        for piece in payload.chunks(chunk.max(1)) {
            if socket.write_all(piece).is_err() {
                return;
            }
            if !gap.is_zero() {
                std::thread::sleep(gap);
            }
        }
        if hold_open {
            // A station that goes quiet does not close the connection.
            std::thread::sleep(Duration::from_secs(5));
        }
    });
    port
}

fn fixture() -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("tone-1s.mp3");
    std::fs::read(&path).unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
}

#[derive(Default)]
struct Silent {}

impl Sink for Silent {
    fn open(&mut self, _: u32, _: u16) -> radio2000::Result<()> {
        Ok(())
    }

    fn write(&mut self, _: &[f32]) -> radio2000::Result<()> {
        Ok(())
    }

    fn finish(&mut self) -> radio2000::Result<()> {
        Ok(())
    }
}

/// Scenario: a silent stream is given up on.
#[test]
fn a_silent_stream_is_given_up_on() {
    let limit = Duration::from_millis(300);
    let port = station(fixture(), usize::MAX, Duration::ZERO, true);
    let address = format!("http://127.0.0.1:{port}/stream");
    let opened = stream::open_within(&address, limit, |_| {})
        .unwrap_or_else(|err| panic!("cannot open {address}: {err}"));
    let station = opened;
    let mut sink = Silent::default();
    let started = Instant::now();

    let error = engine::play_until(
        station.reader,
        &mut sink,
        None,
        &AtomicBool::new(false),
        &AtomicBool::new(false),
        &mut |_| {},
    )
    .expect_err("the silent stream played on");

    assert!(
        started.elapsed() < Duration::from_secs(3),
        "took {:?} to notice",
        started.elapsed()
    );
    let message = error.to_string();
    assert!(
        message.contains("stream stopped"),
        "the report does not say the stream stopped: {message}"
    );
}

/// Scenario: a stream that keeps sending audio is not interrupted.
#[test]
fn a_stream_that_keeps_sending_audio_is_not_interrupted() {
    let limit = Duration::from_millis(300);
    let payload = fixture();
    let gap = Duration::from_millis(40);
    let pieces = payload.len().div_ceil(1024);
    let transfer = gap * pieces as u32;
    assert!(
        transfer > limit,
        "the fixture arrives in {transfer:?}, which is inside the {limit:?} limit"
    );

    let port = station(payload, 1024, gap, false);
    let address = format!("http://127.0.0.1:{port}/stream");
    let opened = stream::open_within(&address, limit, |_| {})
        .unwrap_or_else(|err| panic!("cannot open {address}: {err}"));
    let station = opened;
    let mut sink = Silent::default();
    let started = Instant::now();

    let report = engine::play_until(
        station.reader,
        &mut sink,
        None,
        &AtomicBool::new(false),
        &AtomicBool::new(false),
        &mut |_| {},
    )
    .expect("the slowly served stream was interrupted");

    assert!(report.frames > 0, "the stream decoded nothing");
    assert!(
        started.elapsed() > limit,
        "the stream took only {:?}, so the limit was never crossed",
        started.elapsed()
    );
}
