# Design

## The chain

`radio2000 --import somafm` runs three steps and stops:

1. Fetch `https://somafm.com/channels.json` with the same client settings the
   stream reader uses: the `radio-2000` user agent and a per-read timeout, and a
   size cap so a hostile document cannot fill memory.
2. For each channel, take the `playlists` entry that asks for `mp3` at the
   highest quality, fetch that `.pls`, and read its first `File1=` line. The
   `.pls` is a list of direct stream addresses; the first one is the station's.
   A channel whose playlist cannot be read is skipped and counted.
3. Write the stations to `<profile>/somafm.m3u8` as `#EXTM3U`, then one
   `#EXTINF:-1,<title>` and one address per station.

The count the command prints is `written of listed`, so a channel that was
skipped is visible instead of silently missing.

Two rules protect a playlist that worked yesterday: a fetch that would exceed
its size cap is an error rather than a short parse, and an import that resolves
no station at all writes nothing and fails, so a bad day at the directory cannot
replace a good playlist with an empty one.

## Reading JSON

ADR 0005: `serde_json::Value`, fields by name, defaults for anything missing.
The import reads `title`, `playlists[].url`, `playlists[].format` and
`playlists[].quality`. Everything else is ignored, so a document that grows a
field still imports.

## Titles are untrusted

A title goes into a line-oriented file, so a newline in it would start a new line
and a line starting with `#` would become a directive. Both are removed before
the title is written: control characters dropped, then whitespace collapsed,
then a length cap. The address is written from the parsed URL, and an address
that is not `http` or `https` is not written at all.

This is the same rule the now-playing line already applies to the stream's own
titles, so the sanitizer is shared with `status` rather than written twice.

## Where it lives

`src/somafm.rs` owns the fetch, the parse, the `.pls` resolution and the
playlist text. `main.rs` parses `--import somafm` and calls it, and the module
returns the path and the two counts so the command line prints one line and the
exit status is the only failure signal.

The fetch takes a base address, so a test can point it at a local server serving
the fixture and the `.pls` files.
