//! The command line: one station, one listen.
//!
//! A release build is a Windows GUI program: double-clicking it opens the board
//! and no console. A debug build keeps the console, so the command-line modes
//! still print while the app is developed.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

use radio2000::engine;
use radio2000::sink::{CpalSink, Sink, WavSink};
use radio2000::status::{self, TitleLine};
use radio2000::{Error, Result, app, playlist, somafm, stations, store, stream};

const USAGE: &str = "\
radio2000: play radio

usage:
  radio2000                    open the window on the stations the app carries
  radio2000 --playlist PATH    open the window on a .m3u or .m3u8 playlist
  radio2000 <address> [--seconds N] [--wav PATH]
  radio2000 --import somafm

  <address>        the station's stream address
  --seconds N      stop after N seconds; without it, play until the stream ends
  --wav PATH       write what was decoded to a WAV file instead of playing it
  --playlist PATH  open the window on another .m3u or .m3u8 playlist
  --import somafm  write the SomaFM stations to a playlist of their own
  -h, --help       show this text
";

struct Args {
    address: String,
    seconds: Option<f64>,
    wav: Option<String>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(source) = import_arg(&args) {
        return match import(&source) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("radio2000: {err}");
                ExitCode::FAILURE
            }
        };
    }
    match window_entries(&args) {
        Ok(Some(entries)) => {
            app::open(entries);
            return ExitCode::SUCCESS;
        }
        Ok(None) => {}
        Err(err) => {
            eprintln!("radio2000: {err}");
            return ExitCode::FAILURE;
        }
    }
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("radio2000: {err}");
            ExitCode::FAILURE
        }
    }
}

/// The stations the window should open on, when this command line opens one: the
/// playlist the listener named, or the build's own stations when nothing was
/// named.
///
/// `None` means the command line listens to one address instead of opening a
/// window.
fn window_entries(args: &[String]) -> Result<Option<Vec<playlist::Entry>>> {
    if let Some(path) = playlist_arg(args) {
        return playlist::load(&path).map(Some);
    }
    if args.is_empty() {
        return Ok(Some(stations::entries()));
    }
    Ok(None)
}

/// Writes a station directory to a playlist of its own in the profile.
fn import(source: &str) -> Result<()> {
    if source != "somafm" {
        return Err(Error::Http(format!(
            "{source} is not a directory this build imports; it imports somafm"
        )));
    }
    let Some(dir) = store::profile_dir() else {
        return Err(Error::Http(
            "no profile directory, so there is nowhere to write the playlist".to_string(),
        ));
    };
    let done = somafm::import(somafm::SOMAFM, &dir.join("somafm.m3u8"))?;
    if !done.styles.is_empty() {
        // The directory's styles fill the list's Style column without waiting
        // for each station to play.
        if let Some(mut store) = store::Store::in_profile() {
            store.load();
            store.remember_styles(
                done.styles
                    .iter()
                    .map(|(address, style)| (address.as_str(), style.as_str())),
            );
        }
    }
    println!(
        "wrote {} of {} stations to {}",
        done.written,
        done.listed,
        done.path.display()
    );
    Ok(())
}

/// The directory to import, from `--import NAME` or `--import=NAME`.
fn import_arg(args: &[String]) -> Option<String> {
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--import" {
            return rest.next().cloned();
        }
        if let Some(name) = arg.strip_prefix("--import=") {
            return Some(name.to_string());
        }
    }
    None
}

/// The playlist the window should open, from `--playlist PATH` or `--playlist=PATH`.
fn playlist_arg(args: &[String]) -> Option<String> {
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--playlist" {
            return rest.next().cloned();
        }
        if let Some(path) = arg.strip_prefix("--playlist=") {
            return Some(path.to_string());
        }
    }
    None
}

fn run(args: Vec<String>) -> Result<()> {
    let args = match parse(args.into_iter()) {
        Ok(Some(args)) => args,
        Ok(None) => {
            print!("{USAGE}");
            return Ok(());
        }
        Err(message) => {
            eprintln!("radio2000: {message}\n\n{USAGE}");
            return Err(radio2000::Error::Http(message));
        }
    };

    let mut sink: Box<dyn Sink> = match &args.wav {
        Some(path) => Box::new(WavSink::new(path)?),
        None => Box::new(CpalSink::new()),
    };

    let mut line = TitleLine::default();
    let station = stream::open(&args.address, move |title| {
        if let Some(shown) = line.update(title) {
            println!("now playing: {shown}");
        }
    })?;

    match &station.name {
        Some(name) => println!("station: {name}"),
        None => println!("station: {}", args.address),
    }
    if let Some(genre) = &station.genre {
        println!("genre: {genre}");
    }

    let codec = codec_label(station.content_type.as_deref());
    let bitrate = station.bitrate.clone();
    let mut on_progress = |progress: engine::Progress| {
        if let engine::Progress::Format(format) = progress {
            println!(
                "{}",
                status::line(
                    Some(codec),
                    bitrate.as_deref(),
                    format.sample_rate,
                    format.channels
                )
            );
        }
    };

    let report = engine::play(
        station.reader,
        sink.as_mut(),
        args.seconds,
        &mut on_progress,
    )?;
    let seconds = report.frames as f64 / f64::from(report.sample_rate);
    println!("stopped after {seconds:.1}s");
    Ok(())
}

/// Turns `content-type` into the label a listener recognises.
fn codec_label(content_type: Option<&str>) -> &'static str {
    let value = content_type.unwrap_or_default().to_ascii_lowercase();
    if value.contains("mpeg") {
        "MP3"
    } else if value.contains("aac") {
        "AAC"
    } else if value.contains("ogg") {
        "Ogg"
    } else {
        "audio"
    }
}

fn parse(mut args: impl Iterator<Item = String>) -> std::result::Result<Option<Args>, String> {
    let mut address = None;
    let mut seconds = None;
    let mut wav = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "--seconds" => {
                let value = args
                    .next()
                    .ok_or_else(|| "--seconds needs a number of seconds".to_string())?;
                seconds = Some(parse_seconds(&value)?);
            }
            "--wav" => {
                let path = args
                    .next()
                    .ok_or_else(|| "--wav needs a path".to_string())?;
                wav = Some(path);
            }
            other if other.starts_with("--seconds=") => {
                seconds = Some(parse_seconds(&other["--seconds=".len()..])?);
            }
            other if other.starts_with("--wav=") => {
                wav = Some(other["--wav=".len()..].to_string());
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown option: {other}"));
            }
            other => {
                if address.replace(other.to_string()).is_some() {
                    return Err("only one address at a time".to_string());
                }
            }
        }
    }

    let address = address.ok_or_else(|| "no station address given".to_string())?;
    Ok(Some(Args {
        address,
        seconds,
        wav,
    }))
}

fn parse_seconds(value: &str) -> std::result::Result<f64, String> {
    let seconds: f64 = value
        .parse()
        .map_err(|_| format!("{value} is not a number of seconds"))?;
    if !seconds.is_finite() || seconds <= 0.0 {
        return Err("the duration must be positive".to_string());
    }
    Ok(seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: a playlist replaces the app's own stations
    #[test]
    fn a_playlist_replaces_the_apps_own_stations() {
        let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("radio-playlist.m3u8");
        let args = vec![
            "--playlist".to_string(),
            fixture.to_string_lossy().into_owned(),
        ];

        let entries = window_entries(&args)
            .expect("the playlist could not be read")
            .expect("a playlist does not open a window");

        assert_eq!(entries.len(), 26, "the playlist was not the one asked for");
        assert_eq!(entries[0].title, "atr1e8aswa5tv (radiojar)");
    }

    #[test]
    fn an_address_listens_instead_of_opening_a_window() {
        let args = vec!["https://example.test/live".to_string()];
        assert!(
            window_entries(&args)
                .expect("an address is not a playlist")
                .is_none()
        );
    }

    /// The label follows the content type the station announced.
    #[test]
    fn the_codec_label_follows_the_content_type() {
        assert_eq!(codec_label(Some("audio/mpeg")), "MP3");
        assert_eq!(codec_label(Some("audio/aacp")), "AAC");
        assert_eq!(codec_label(Some("application/ogg")), "Ogg");
        assert_eq!(codec_label(None), "audio");
    }

    #[test]
    fn a_duration_needs_a_positive_number() {
        assert!(parse_seconds("3").is_ok());
        assert!(parse_seconds("0").is_err());
        assert!(parse_seconds("soon").is_err());
    }

    #[test]
    fn one_address_and_one_duration_are_taken() {
        let args = parse(
            [
                "https://example.test/stream",
                "--seconds",
                "2",
                "--wav",
                "out.wav",
            ]
            .into_iter()
            .map(str::to_string),
        )
        .unwrap()
        .unwrap();
        assert_eq!(args.address, "https://example.test/stream");
        assert_eq!(args.seconds, Some(2.0));
        assert_eq!(args.wav.as_deref(), Some("out.wav"));
    }
}
