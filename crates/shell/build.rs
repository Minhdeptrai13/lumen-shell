//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/lumen.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "Lumen Shell")
        .set("FileDescription", "Lumen Shell for Windows 11")
        .set("CompanyName", "Lumen Shell contributors")
        .set("OriginalFilename", "lumen.exe")
        .set("InternalName", "lumen")
        .set("LegalCopyright", "Copyright Smooth contributors; Lumen Shell contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
