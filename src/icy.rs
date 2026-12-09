//! ICY framing: audio bytes with metadata blocks wedged between them.
//!
//! A station that announces `icy-metaint: N` sends N audio bytes, then one
//! length byte, then that length times 16 bytes of metadata, then N audio bytes
//! again. Feeding those metadata bytes to a decoder desynchronises it on the
//! first track change, so the reader strips them here and reports the title.

use std::io::{self, Read};
use std::sync::Mutex;

/// The title callback the reader carries.
type TitleCallback = Mutex<Box<dyn FnMut(&str) + Send>>;

/// Reads a stream and hands out audio bytes only.
pub struct IcyReader<R> {
    inner: R,
    metaint: usize,
    /// Audio bytes left in the current audio run.
    audio_left: usize,
    /// Metadata bytes collected so far in the current block.
    meta: Vec<u8>,
    /// The title callback, behind a mutex so the reader stays `Sync` and can
    /// still be handed to the decoder.
    on_title: TitleCallback,
}

impl<R: Read> IcyReader<R> {
    /// Wraps a reader. A `metaint` of zero means the stream carries no metadata.
    pub fn new(inner: R, metaint: usize, on_title: impl FnMut(&str) + Send + 'static) -> Self {
        let metaint = if metaint == 0 { 0 } else { metaint };
        IcyReader {
            inner,
            metaint,
            audio_left: metaint,
            meta: Vec::new(),
            on_title: Mutex::new(Box::new(on_title)),
        }
    }

    /// Reads one metadata block, calling the callback with its title.
    ///
    /// Returns `false` when the stream ended at the boundary, which is a clean
    /// end: a station can close right after an audio run.
    fn read_metadata(&mut self) -> io::Result<bool> {
        let mut length = [0u8; 1];
        if let Err(err) = self.inner.read_exact(&mut length) {
            return if err.kind() == io::ErrorKind::UnexpectedEof {
                Ok(false)
            } else {
                Err(err)
            };
        }
        let size = usize::from(length[0]) * 16;
        if size == 0 {
            return Ok(true);
        }
        self.meta.clear();
        self.meta.resize(size, 0);
        if let Err(err) = self.inner.read_exact(&mut self.meta) {
            return if err.kind() == io::ErrorKind::UnexpectedEof {
                Ok(false)
            } else {
                Err(err)
            };
        }
        if let Some(title) = stream_title(&self.meta)
            && let Ok(mut callback) = self.on_title.lock()
        {
            callback(&title);
        }
        Ok(true)
    }
}

impl<R: Read> Read for IcyReader<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.metaint == 0 {
            return self.inner.read(out);
        }
        let mut filled = 0;
        while filled < out.len() {
            if self.audio_left == 0 {
                // Consume the metadata block, then start a fresh audio run.
                if !self.read_metadata()? {
                    break;
                }
                self.audio_left = self.metaint;
                continue;
            }
            let want = (out.len() - filled).min(self.audio_left);
            let read = self.inner.read(&mut out[filled..filled + want])?;
            if read == 0 {
                // End of the stream, clean or not.
                break;
            }
            filled += read;
            self.audio_left -= read;
        }
        Ok(filled)
    }
}

/// Finds `StreamTitle='...'` inside a metadata block.
fn stream_title(block: &[u8]) -> Option<String> {
    let key = b"StreamTitle='";
    let start = block.windows(key.len()).position(|window| window == key)? + key.len();
    let rest = &block[start..];
    let end = rest
        .windows(2)
        .position(|window| window == b"';")
        .or_else(|| rest.iter().position(|byte| *byte == 0))
        .unwrap_or(rest.len());
    let title = String::from_utf8_lossy(&rest[..end]).trim().to_string();
    if title.is_empty() { None } else { Some(title) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn metadata(title: &str) -> Vec<u8> {
        let mut block = format!("StreamTitle='{title}';").into_bytes();
        let blocks = block.len().div_ceil(16);
        block.resize(blocks * 16, 0);
        let mut out = vec![blocks as u8];
        out.extend(block);
        out
    }

    /// A stream of `chunk` audio bytes between metadata blocks.
    fn stream(chunk: &[u8], titles: &[&str]) -> Vec<u8> {
        let mut body = Vec::new();
        for (index, title) in titles.iter().enumerate() {
            body.extend(chunk);
            if title.is_empty() {
                body.push(0);
            } else {
                body.extend(metadata(title));
            }
            if index + 1 == titles.len() {
                body.extend(chunk);
            }
        }
        body
    }

    #[test]
    fn audio_and_metadata_are_separated() {
        let body = stream(b"abcd", &["one", "two"]);
        let mut reader = IcyReader::new(io::Cursor::new(body), 4, |_| {});
        let mut audio = Vec::new();
        reader.read_to_end(&mut audio).unwrap();
        assert_eq!(audio, b"abcdabcdabcd");
    }

    #[test]
    fn titles_are_reported_in_order() {
        let body = stream(b"abcd", &["one", "two"]);
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        let mut reader = IcyReader::new(io::Cursor::new(body), 4, move |title| {
            sink.lock().unwrap().push(title.to_string());
        });
        let mut audio = Vec::new();
        reader.read_to_end(&mut audio).unwrap();
        assert_eq!(*seen.lock().unwrap(), vec!["one", "two"]);
    }

    #[test]
    fn an_empty_block_reports_nothing() {
        let body = stream(b"abcd", &[""]);
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        let mut reader = IcyReader::new(io::Cursor::new(body), 4, move |title| {
            sink.lock().unwrap().push(title.to_string());
        });
        let mut audio = Vec::new();
        reader.read_to_end(&mut audio).unwrap();
        assert!(seen.lock().unwrap().is_empty());
        assert_eq!(audio, b"abcdabcd");
    }

    #[test]
    fn without_metaint_bytes_pass_through() {
        let body = b"plain bytes".to_vec();
        let mut reader = IcyReader::new(io::Cursor::new(body.clone()), 0, |_| {});
        let mut out = Vec::new();
        reader.read_to_end(&mut out).unwrap();
        assert_eq!(out, body);
    }
}
