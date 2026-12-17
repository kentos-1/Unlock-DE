//! Embed `assets/app.ico` as the installer exe icon via the `winresource`
//! crate, which drives the Windows SDK resource compiler when present.
//! Skips (with a warning) when the icon or SDK is unavailable, so builds
//! stay working on machines without the Windows SDK.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if !cfg!(windows) {
        return;
    }

    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let ico = manifest.join("assets").join("app.ico");
    if !ico.is_file() {
        println!("cargo:warning=app icon not found at {}; building without it", ico.display());
        return;
    }

    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(&ico.to_string_lossy());
    if let Err(e) = resource.compile() {
        println!("cargo:warning=cannot compile app icon ({e}); building without it");
    }
}
