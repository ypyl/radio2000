# Design

## The resource

`build.rs` runs on every build and hands `winresource` a generated `.rc` file. The
crate compiles it with the MSVC resource compiler it finds through the installed
Windows SDK, and the linker embeds the result. Nothing at runtime reads it: the
resource exists for Explorer, Task Manager and the file's Properties dialog.

The fields:

| Field | Value |
|---|---|
| `ProductName` | `radio2000` |
| `FileDescription` | `radio2000 - a radio player for Windows` (the Task Manager name) |
| `CompanyName` | `Yauhen Pyl` |
| `LegalCopyright` | `© 2026 Yauhen Pyl` |
| `OriginalFilename` | `radio2000.exe` |
| `Comments` | `yauhen.pyl@gmail.com · https://ypyl.github.io/radio2000/` |
| `FileVersion`, `ProductVersion` | `RADIO2000_VERSION`, else `0.0.0` |
| `FILEVERSION`, `PRODUCTVERSION` | the same version packed as four 16-bit words |
| Icon | `assets/icon/radio2000.ico`, the same mark the window sets at runtime |

The ASCII hyphen in `FileDescription` is deliberate: a resource string is compiled
into the code page the `.rc` declares, and the description must survive every
Windows locale. The copyright sign is written as `\u{a9}` inside a wide string in
the `.rc` the crate generates, and is checked by reading the built file back.

## The version

The repository has no version file: a version belongs to a release tag. The
release workflow already computes `<version>` from `radio2000-v<version>`; it now
exports `RADIO2000_VERSION` to the build step, and `build.rs`:

- sets the string fields to that value,
- parses `major.minor.patch` and packs it into the numeric `FILEVERSION` and
  `PRODUCTVERSION`,
- falls back to `0.0.0` when the variable is absent, which is what a local build
  and a test build say.

A tag with a suffix other than `major.minor.patch` is not expected; a part that is
not a number becomes 0 rather than failing the build, because a wrong version is a
cosmetic defect and a broken build is not.

## What this does not do

It does not sign anything. SmartScreen reads the Authenticode signature, not the
version resource, so the first run of a downloaded exe still says "unknown
publisher" and offers "More info" then "Run anyway". No field in the resource
changes that. A self-signed certificate does not either.

The free mitigations that go beside it:

- the release notes publish the zip's SHA-256, so a listener can check what they
  downloaded;
- the user page says to unblock the zip before extracting (right-click the zip,
  Properties, Unblock), because a file without the Mark-of-the-Web does not get the
  SmartScreen download check at all.

## Cost

One build dependency and a build script. `winresource` pulls a small tree; it is
compiled for the host only, so it does not enter the binary. The build gains a
resource compile step of well under a second.

## Checking it

After `cargo build`, Windows' own reader prints the fields:

```
(Get-Item .\target\debug\radio2000.exe).VersionInfo
```

That is the machine check: `FileDescription`, `CompanyName`, `LegalCopyright`,
`FileVersion` and `ProductVersion` are non-empty and equal to the values above,
and the version matches `RADIO2000_VERSION` when it was set.
