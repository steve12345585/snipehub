//! Windows only: embed the app icon and version info (VERSIONINFO) into `snipe-hub.exe`.
//!
//! On every other target this does nothing. A missing resource compiler is a warning, so a
//! cross-compile from macOS or Linux still links, unless `SNIPE_HUB_REQUIRE_WINRES=1` (set
//! by the release packaging) turns it into an error.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/snipe-hub.ico");
    println!("cargo:rerun-if-env-changed=SNIPE_HUB_REQUIRE_WINRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/app-icon/snipe-hub.ico")
        .set("ProductName", "SnipeHub")
        .set("FileDescription", "SnipeHub")
        .set("CompanyName", "Snipe Group Limited")
        .set("LegalCopyright", "Copyright (c) the SnipeHub authors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "snipe-hub.exe")
        .set("InternalName", "snipe-hub");
    if let Err(e) = res.compile() {
        if std::env::var_os("SNIPE_HUB_REQUIRE_WINRES").is_some() {
            println!("cargo:warning=embedding Windows resources failed: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=snipe-hub.exe built without icon/version resources: {e}");
    }
}
