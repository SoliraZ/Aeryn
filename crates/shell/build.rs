//! Gives the program its icon, its manifest and what Explorer says about it.
use std::path::Path;
use std::process::Command;
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=res");
    notices();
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

/// The licences name the version of Rust whose standard library is in the program.
fn notices() {
    let said = Command::new(env::var("RUSTC").expect("cargo says which")).arg("--version").output().expect("rustc runs");
    let said = String::from_utf8_lossy(&said.stdout);
    let version = said.split_whitespace().nth(1).expect("rustc says its version");
    let kept = fs::read_to_string("res/NOTICES.txt").expect("res/NOTICES.txt");
    let out = env::var("OUT_DIR").expect("cargo says where to");
    fs::write(Path::new(&out).join("NOTICES.txt"), kept.replace("{rust}", version)).expect("the notices can be written");
}
