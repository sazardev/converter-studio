//! Embed the flat Converter Studio icon and version metadata in the Windows
//! executable so Explorer, the taskbar, and shortcuts show the product identity
//! instead of the default Rust resources.

const ICON_PATH: &str = "../../assets/branding/converter-studio.ico";

fn main() {
    println!("cargo:rerun-if-changed={ICON_PATH}");

    #[cfg(windows)]
    {
        // Cross-compiling from a non-Windows host skips resource compilation;
        // native Windows builds and CI embed the icon and version strings.
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut resource = winresource::WindowsResource::new();
            resource.set_icon(ICON_PATH);
            resource.set("FileDescription", "Converter Studio");
            resource.set("ProductName", "Converter Studio");
            resource.set("ProductVersion", env!("CARGO_PKG_VERSION"));
            resource.set("FileVersion", env!("CARGO_PKG_VERSION"));
            resource.set("CompanyName", "sazardev");
            resource.set("LegalCopyright", "Copyright (c) 2026 sazardev");
            resource.set("OriginalFilename", "converter-studio.exe");
            if let Err(err) = resource.compile() {
                eprintln!("failed to embed Windows resources: {err}");
                std::process::exit(1);
            }
        }
    }
}
