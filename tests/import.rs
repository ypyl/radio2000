//! Scenario tests for importing a station directory, against a local server.
//!
//! The server speaks just enough HTTP to be a directory: one JSON document and
//! one `.pls` per channel. No test reaches the internet.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;

use radio2000::playlist;
use radio2000::somafm;

/// A server that answers these routes as `(status, body)` and then stops.
fn serve(routes: Vec<(&'static str, u16, String)>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").expect("cannot bind a local port");
    let port = listener
        .local_addr()
        .expect("the listener has no address")
        .port();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(16) {
            let Ok(mut socket) = stream else {
                continue;
            };
            let mut request = Vec::new();
            let mut byte = [0u8; 1];
            while socket.read_exact(&mut byte).is_ok() {
                request.push(byte[0]);
                if request.ends_with(b"\r\n\r\n") {
                    break;
                }
            }
            let request = String::from_utf8_lossy(&request).to_string();
            let path = request.split_whitespace().nth(1).unwrap_or("/").to_string();
            let (status, body) = routes
                .iter()
                .find(|(route, _, _)| *route == path)
                .map(|(_, status, body)| (*status, body.clone()))
                .unwrap_or((404, String::new()));
            let head = format!(
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            socket.write_all(head.as_bytes()).ok();
            socket.write_all(body.as_bytes()).ok();
        }
    });
    port
}

fn directory_json(title: &str) -> String {
    // The title goes into a JSON string, so its own line breaks are escaped the
    // way a real document escapes them. The app then sees them as breaks.
    let title = title
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r");
    format!(
        r#"{{"channels":[
            {{"id":"one","title":"{title}","playlists":[{{"url":"/one.pls","format":"mp3","quality":"highest"}}]}},
            {{"id":"two","title":"Two","playlists":[{{"url":"/two.pls","format":"aac","quality":"highest"}}]}}
        ]}}"#
    )
}

fn playlist_body(address: &str) -> String {
    format!("[playlist]\nnumberofentries=1\nFile1={address}\nVersion=2\n")
}

fn routes(title: &str) -> Vec<(&'static str, u16, String)> {
    vec![
        ("/channels.json", 200, directory_json(title)),
        (
            "/one.pls",
            200,
            playlist_body("http://stream.test/one-128-mp3"),
        ),
        (
            "/two.pls",
            200,
            playlist_body("http://stream.test/two-64-aacp"),
        ),
    ]
}

fn output(name: &str) -> PathBuf {
    let dir = PathBuf::from(".tmp");
    std::fs::create_dir_all(&dir).expect("cannot make .tmp");
    let path = dir.join(name);
    let _ = std::fs::remove_file(&path);
    path
}

/// Scenario: an imported directory becomes a playlist.
#[test]
fn an_imported_directory_becomes_a_playlist() {
    let port = serve(routes("One"));
    let out = output("import-two-stations.m3u8");

    let done =
        somafm::import(&format!("http://127.0.0.1:{port}"), &out).expect("the import failed");

    assert_eq!(done.listed, 2);
    assert_eq!(done.written, 2);
    assert_eq!(done.path, out);

    let entries = playlist::load(&out).expect("the written playlist does not open");
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].title, "One");
    assert_eq!(entries[0].address, "http://stream.test/one-128-mp3");
    assert_eq!(entries[1].title, "Two");
    let _ = std::fs::remove_file(out);
}

/// Scenario: an import replaces the file the last import wrote.
#[test]
fn an_import_replaces_the_file_the_last_import_wrote() {
    let port = serve(routes("One"));
    let out = output("import-twice.m3u8");
    let base = format!("http://127.0.0.1:{port}");

    somafm::import(&base, &out).expect("the first import failed");
    somafm::import(&base, &out).expect("the second import failed");

    let text = std::fs::read_to_string(&out).expect("cannot read the playlist");
    assert_eq!(text.matches("#EXTM3U").count(), 1, "{text}");
    assert_eq!(playlist::load(&out).expect("cannot open").len(), 2);
    let _ = std::fs::remove_file(out);
}

/// Scenario: a directory that cannot be reached writes nothing.
#[test]
fn a_directory_that_cannot_be_reached_writes_nothing() {
    let port = serve(vec![("/channels.json", 500, String::new())]);
    let out = output("import-failed.m3u8");

    let error = somafm::import(&format!("http://127.0.0.1:{port}"), &out)
        .expect_err("the import accepted a failing directory");

    assert!(error.to_string().contains("answered"), "{error}");
    assert!(!out.exists(), "a playlist was written anyway");
}

/// A write that cannot finish leaves the playlist that was already there.
#[test]
fn a_write_that_cannot_finish_leaves_the_old_playlist_alone() {
    let port = serve(routes("One"));
    let out = output("import-half-written.m3u8");
    let kept = "#EXTM3U\n#EXTINF:-1,Kept\nhttp://stream.test/kept\n";
    std::fs::write(&out, kept).expect("cannot write the old playlist");

    // The import writes beside the playlist and renames over it. A directory on
    // that path is a write that cannot finish.
    let temp = PathBuf::from(".tmp").join("import-half-written.m3u8.tmp");
    let _ = std::fs::remove_dir_all(&temp);
    std::fs::create_dir(&temp).expect("cannot make the blocking directory");

    somafm::import(&format!("http://127.0.0.1:{port}"), &out)
        .expect_err("the import wrote through a failed temporary file");

    assert_eq!(
        std::fs::read_to_string(&out).expect("the old playlist is gone"),
        kept
    );
    std::fs::remove_dir(&temp).ok();
    let _ = std::fs::remove_file(out);
}

/// A directory that resolves nothing must not replace a good playlist.
#[test]
fn an_import_that_resolves_nothing_leaves_the_old_file_alone() {
    let port = serve(vec![
        ("/channels.json", 200, directory_json("One")),
        // Both channels' playlists are missing.
    ]);
    let out = output("import-nothing-resolved.m3u8");
    std::fs::write(&out, "#EXTM3U\n#EXTINF:-1,Kept\nhttp://stream.test/kept\n")
        .expect("cannot write the old playlist");

    let error = somafm::import(&format!("http://127.0.0.1:{port}"), &out)
        .expect_err("the import accepted a directory that resolved nothing");
    assert!(error.to_string().contains("left alone"), "{error}");
    assert_eq!(
        std::fs::read_to_string(&out).expect("the old playlist is gone"),
        "#EXTM3U\n#EXTINF:-1,Kept\nhttp://stream.test/kept\n"
    );
    let _ = std::fs::remove_file(out);
}

/// A directory document past the size the import reads is an error, not a short
/// parse that looks like a directory with no channels.
#[test]
fn a_directory_past_the_read_limit_is_an_error() {
    let huge = "x".repeat(4 * 1024 * 1024 + 10);
    let port = serve(vec![("/channels.json", 200, huge)]);
    let out = output("import-too-large.m3u8");

    let error = somafm::import(&format!("http://127.0.0.1:{port}"), &out)
        .expect_err("the import read past its limit");

    assert!(error.to_string().contains("larger than"), "{error}");
    assert!(!out.exists());
}

/// Scenario: a title with a line break stays one entry.
#[test]
fn a_title_with_a_line_break_stays_one_entry() {
    let port = serve(routes("One\n#EXTINF:-1,Injected"));
    let out = output("import-hostile-title.m3u8");

    let done =
        somafm::import(&format!("http://127.0.0.1:{port}"), &out).expect("the import failed");
    assert_eq!(done.written, 2);

    let entries = playlist::load(&out).expect("the written playlist does not open");
    assert_eq!(entries.len(), 2, "{entries:#?}");
    assert_eq!(entries[0].title, "One #EXTINF:-1,Injected");
    let _ = std::fs::remove_file(out);
}
