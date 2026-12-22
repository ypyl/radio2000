fn main() {
    println!("cargo:rerun-if-env-changed=RADIO2000_VERSION");
    println!("cargo:rerun-if-changed=assets/icon/radio2000.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let version = std::env::var("RADIO2000_VERSION").unwrap_or_else(|_| "0.0.0".to_string());
    let mut res = winresource::WindowsResource::new();
    res.set_icon_with_id("assets/icon/radio2000.ico", "101");
    res.set("FileDescription", "radio2000 - a radio player for Windows");
    res.set("ProductName", "radio2000");
    res.set("OriginalFilename", "radio2000.exe");
    res.set("InternalName", "radio2000");
    res.set("CompanyName", "Yauhen Pyl");
    res.set("LegalCopyright", "Copyright (c) 2026 Yauhen Pyl");
    res.set("FileVersion", &version);
    res.set("ProductVersion", &version);
    if let Some((a, b, c)) = parse_version(&version) {
        let v = ((a as u64) << 48) | ((b as u64) << 32) | ((c as u64) << 16);
        res.set_version_info(winresource::VersionInfo::FILEVERSION, v);
        res.set_version_info(winresource::VersionInfo::PRODUCTVERSION, v);
    }
    res.compile().expect("compile Windows resource");
}

fn parse_version(text: &str) -> Option<(u16, u16, u16)> {
    let mut parts = text.split('.').filter_map(|p| p.parse::<u16>().ok());
    Some((
        parts.next()?,
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    ))
}
