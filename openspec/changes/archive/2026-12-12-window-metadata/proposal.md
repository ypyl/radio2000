# The executable names its author (L2)

## Why

A listener who downloads the zip gets a file with no version resource: Properties
then Details shows no description, company or copyright, Explorer draws the
generic application icon, and Task Manager shows a bare `radio2000`. Search the
binary for the author and nothing answers.

Windows also says the publisher is unknown before it runs. That warning is about
the missing signature, not about the missing metadata: a version resource cannot
make Windows trust the file, and only a code-signing certificate, or Microsoft's
Trusted Signing, changes the name SmartScreen shows. The maintainer cannot sign
the build, so this change does the part that is free: the file names its author
and its version, and the release publishes a hash a listener can verify.

The decision, and its limits, are in `adr/0007-windows-metadata.md`.

## What Changes

- The build embeds a Windows version resource: product `radio2000`, description
  `radio2000 - a radio player for Windows`, company `Yauhen Pyl`, copyright
  `© 2026 Yauhen Pyl`, original filename `radio2000.exe`, and a comment that
  carries the maintainer's email and the project page.
- The same resource carries the app's icon, so Explorer and Task Manager show the
  broadcast mark instead of a generic executable.
- The version comes from `RADIO2000_VERSION`, which the release workflow sets from
  the tag. A local build without it says 0.0.0. The repository still has no
  version file.
- The release notes gain the zip's SHA-256 and one line saying the app is not
  code-signed, so Windows may warn on first run.
- The user page says how to unblock the zip before extracting, which is the part a
  listener can do about the warning without a certificate.

## Capabilities

**New Capabilities:** none.

**Modified Capabilities:** none. The app does not change. The requirement the
build leaves intact is `station-list`'s "The window opens on a station list the
app carries".

## Impact

- `Cargo.toml`: one build dependency, `winresource`.
- `build.rs`, new: the version resource and the icon.
- `.github/workflows/release.yml`: the version in the environment, the hash in the
  notes.
- `docs/index.html`: the unblock step.
- `CHANGELOG.md`, one entry under `## Unreleased`.
- `Cargo.lock` gains the build dependency's tree.

## Routing

0. **Observable behavior.** The app behaves as before. The file's properties, its
   Explorer icon and its Task Manager entry change, and those are visible to a
   person.
1. **Undoable easily.** One commit, and a rebuild restores the old binary. No data
   and no published contract.
2. **Can a machine prove it correct.** Yes: after a build, Windows' own version
   reader prints the fields, so a check can read `FileDescription`, `CompanyName`,
   `LegalCopyright` and the version back from the exe.
3. **Does anything outside depend on it.** The release workflow, which must pass
   the version through; and a new build dependency, which is why this is L2.

Level **L2**, `x-level: L2`, `skip_specs: true`, one gate on the ADR.

## Approval

- Gate: L2 ADR
- Approved by: Yauhen Pyl
- Approved at: 2026-12-12
- Artifact: adr/0007-windows-metadata.md sha256:d52eafe781c9282dcb14a22dd362fb13c1e3024b078eeb24fb29280854b1f7c7
- Artifact: openspec/changes/window-metadata/proposal.md sha256:71de563ffb171bcc2bd62db4aae2bf6fe8289301f4b2cbc4943dc273a20913f0
- Words: "(none)"
