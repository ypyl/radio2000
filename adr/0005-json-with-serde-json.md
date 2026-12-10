# 0005. Read the station directories' JSON with `serde_json`, without derives

- Status: Accepted
- Date: 2026-12-10

## Context

M3 makes the app fill itself from station directories. SomaFM publishes its
channels as `https://somafm.com/channels.json`, and radio-browser.info answers
only in JSON. The app has never parsed JSON: it has one playlist parser and one
ICY reader, both hand-written and small.

The app needs a handful of fields from each document: a channel's title, its
genre, and the URL of its playlists. It does not need to keep, reserialize, or
validate the rest.

## Decision

We will add `serde_json` as a dependency, use it to read a document into
`serde_json::Value`, and pull the fields we need by name with a default for
anything missing. No `serde` derive, no struct mirroring the external schema.

The alternative of writing a JSON reader by hand is rejected: a parser is the
one place where a shortcut becomes a security bug, and the directory's JSON is
someone else's data.

## Consequences

- `Cargo.toml` gains `serde_json`, which brings `serde`, `itoa`, `ryu` and
  `memchr`. No proc macros, so the build has no new build-time cost worth
  naming.
- The external schema is not mirrored in types, so a field that appears, moves
  or disappears degrades to a default instead of a compile error. A test pins
  the fields we read against a trimmed fixture of the real document.
- A field we read from `Value` cannot be checked by the compiler. The fixture
  test is the compiler here.
- Numbers arrive as `Value` and are converted with an explicit fallback, so a
  document that sends a string where a number belongs is a default, not a panic.
- If a later capability needs to *write* JSON, or to keep a typed model of a
  directory, the next ADR can bring in the derive macros and the types. This
  decision does not prevent that; it defers it until there is a reason.

## Alternatives

- **`serde` with `#[derive(Deserialize)]`.** The idiomatic choice, and it would
  document the schema in one place. Rejected for now because it pulls in
  `serde_derive` and a proc-macro compile step for four fields read once per
  import, and because a mirrored struct makes the app reject a document that
  only adds a field it does not care about.
- **`channels.xml` with `quick-xml`.** SomaFM publishes the same data as XML,
  so the dependency could be an XML parser instead. Rejected because
  radio-browser speaks only JSON, so the JSON reader is needed anyway and a
  second parser would be a second dependency for the same data.
- **A hand-written JSON reader.** No dependency at all. Rejected: the input is
  untrusted and the parser is the risky part, and a correct one is more code
  than the import itself.
- **No import, only radio-browser search.** One integration instead of two.
  Rejected because SomaFM is the directory the original foobar2000 playlist was
  built from, so its stations are the ones that matter most.
