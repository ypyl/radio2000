//! Scenario tests for the ICY framing.

use std::io::{Cursor, Read};
use std::sync::{Arc, Mutex};

use radio2000::icy::IcyReader;

/// One metadata block, length-prefixed, as a station sends it.
fn metadata(title: &str) -> Vec<u8> {
    let mut block = format!("StreamTitle='{title}';").into_bytes();
    let blocks = block.len().div_ceil(16);
    block.resize(blocks * 16, 0);
    let mut out = vec![blocks as u8];
    out.extend(block);
    out
}

/// Audio chunks with a metadata block after each one.
fn stream(chunk: &[u8], titles: &[&str]) -> Vec<u8> {
    let mut body = Vec::new();
    for title in titles {
        body.extend_from_slice(chunk);
        if title.is_empty() {
            body.push(0);
        } else {
            body.extend(metadata(title));
        }
    }
    body.extend_from_slice(chunk);
    body
}

fn read_audio(body: Vec<u8>, metaint: usize) -> Vec<u8> {
    let mut reader = IcyReader::new(Cursor::new(body), metaint, |_| {});
    let mut audio = Vec::new();
    reader.read_to_end(&mut audio).unwrap();
    audio
}

/// Scenario: metadata bytes are absent from the audio.
#[test]
fn metadata_bytes_are_absent_from_the_audio() {
    let audio = read_audio(stream(b"abcd", &["one", "two"]), 4);
    assert_eq!(audio, b"abcdabcdabcd");
}

#[test]
fn a_new_title_is_reported_when_it_arrives() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    let mut reader = IcyReader::new(
        Cursor::new(stream(b"abcd", &["one", "two"])),
        4,
        move |title| {
            sink.lock().unwrap().push(title.to_string());
        },
    );
    let mut audio = Vec::new();
    reader.read_to_end(&mut audio).unwrap();
    assert_eq!(*seen.lock().unwrap(), vec!["one", "two"]);
}

#[test]
fn an_empty_block_reports_nothing() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    let mut reader = IcyReader::new(
        Cursor::new(stream(b"abcd", &["one", ""])),
        4,
        move |title| {
            sink.lock().unwrap().push(title.to_string());
        },
    );
    let mut audio = Vec::new();
    reader.read_to_end(&mut audio).unwrap();
    assert_eq!(*seen.lock().unwrap(), vec!["one"]);
}

#[test]
fn without_metaint_nothing_is_stripped() {
    let audio = read_audio(b"plain bytes".to_vec(), 0);
    assert_eq!(audio, b"plain bytes");
}
