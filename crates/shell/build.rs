//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/ailune.ico")
        .set_manifest_file("res/ailune.manifest")
        .set("ProductName", "Ailune")
        .set("FileDescription", "Ailune")
        .set("CompanyName", "Ailune contributors")
        .set("OriginalFilename", "ailune.exe")
        .set("InternalName", "ailune")
        .set("LegalCopyright", "Smooth contributors and Ailune contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
