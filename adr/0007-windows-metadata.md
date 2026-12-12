# 0007. Put the author's metadata in the executable, without signing it

- Status: Accepted
- Date: 2026-12-12

## Context

The release is an unsigned Windows executable. Windows SmartScreen says the
publisher is unknown, and the file carries no version resource at all: Properties
then Details shows no description, company or copyright, Explorer draws the
generic application icon, and nothing in the file names its author or its version.

A code-signing certificate is what replaces "Unknown publisher" with a name. It
costs money every year and needs identity verification, and the maintainer cannot
sign the build today. A self-signed certificate does not help: Windows trusts it
no more than no certificate at all.

## Decision

We will embed a Windows version resource at build time with `winresource`, a
build-only dependency, and keep the binary unsigned. The resource names the
author and the product: ProductName `radio2000`, FileDescription `radio2000 - a
radio player for Windows`, CompanyName `Yauhen Pyl`, LegalCopyright `© 2026
Yauhen Pyl`, OriginalFilename `radio2000.exe`, Comments with the maintainer's
email and the project page, the app's own icon, and the version taken from
`RADIO2000_VERSION`, which the release workflow sets from the tag (a local build
without it says 0.0.0). The release notes also publish the zip's SHA-256.

## Consequences

Easier: Properties, Task Manager and Explorer name the author, the product and the
version, and show the app's icon instead of a generic one; a release's version
comes from its tag, so the repository still has no version file; a listener can
check the download's hash. Harder: one build script and one build dependency, and
the resource has to be rebuilt when the icon or the version fields change.
Forbidden: treating the resource as trust. SmartScreen keeps saying "unknown
publisher" until the binary is signed, and only a certificate from a trusted
authority, or Microsoft's Trusted Signing, changes that.

## Alternatives

- No metadata: the status quo, an anonymous file.
- A self-signed certificate: still untrusted, and it looks broken rather than
  anonymous.
- Buy a code-signing certificate: the only way to change the publisher; it is a
  yearly cost and an identity check, so it waits for a decision to distribute
  widely.
- Ship an installer: its publisher is the same signer, so it solves nothing.
