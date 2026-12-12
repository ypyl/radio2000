//! Embeds the Windows version resource.
//!
//! The resource is what Explorer, Task Manager and the file's Properties dialog
//! read: the product, the author, the copyright, the version and the icon. It is
//! not a signature, and it does not make Windows trust the file.
//!
//! The version comes from `RADIO2000_VERSION`, which the release workflow sets
//! from the tag. A local build without it says 0.0.0, because the repository has
//! no version file.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon/radio2000.ico");
    println!("cargo:rerun-if-env-changed=RADIO2000_VERSION");

    #[cfg(windows)]
    {
        let version = std::env::var("RADIO2000_VERSION").unwrap_or_else(|_| "0.0.0".to_string());

        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("assets/icon/radio2000.ico")
            .set("ProductName", "radio2000")
            .set("FileDescription", "radio2000 - a radio player for Windows")
            .set("CompanyName", "Yauhen Pyl")
            .set("LegalCopyright", "\u{a9} 2026 Yauhen Pyl")
            .set("OriginalFilename", "radio2000.exe")
            .set(
                "Comments",
                "yauhen.pyl@gmail.com \u{b7} https://ypyl.github.io/radio2000/",
            )
            .set("FileVersion", &version)
            .set("ProductVersion", &version);
        resource.set_version_info(winresource::VersionInfo::FILEVERSION, packed(&version));
        resource.set_version_info(winresource::VersionInfo::PRODUCTVERSION, packed(&version));

        if let Err(err) = resource.compile() {
            panic!("cannot write the Windows version resource: {err}");
        }
    }
}

/// `major.minor.patch` as the four 16-bit words a VERSIONINFO holds.
///
/// A part that is not a number is 0 rather than an error: a wrong version is a
/// cosmetic defect, and a build that refuses to start is not.
#[cfg(windows)]
fn packed(version: &str) -> u64 {
    let mut parts = version.split('.').map(|part| part.trim().parse::<u64>());
    let mut next = || parts.next().and_then(Result::ok).unwrap_or(0).min(0xffff);
    let (major, minor, patch) = (next(), next(), next());
    (major << 48) | (minor << 32) | (patch << 16)
}
