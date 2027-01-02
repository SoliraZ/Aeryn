//! Writes `res/NOTICES.txt`, the licences of everything that is in the program, and fails when the file no longer says what
//! it should. What is in the program is asked of Cargo, and the texts are the files the libraries come with.
//!
//! After a change to the dependencies: `UPDATE_NOTICES=1 cargo test -p smooth-shell --test notices`
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The processors there is a program for.
const TARGETS: [(&str, &str); 2] = [("x86_64-pc-windows-msvc", "x64"), ("aarch64-pc-windows-msvc", "ARM64")];
/// Longer lines are broken, so that the program can show every line as one.
const WIDTH: usize = 80;

const HEAD: &str = "\
Ailune
A shell for Windows 11.
Copyright (c) Smooth contributors. Changes copyright (c) Ailune contributors.

Ailune is free software: you can redistribute it and/or modify it under the
terms of the GNU General Public License, version 3 (GPL-3.0-only). It comes with
ABSOLUTELY NO WARRANTY; without even the implied warranty of MERCHANTABILITY or
FITNESS FOR A PARTICULAR PURPOSE. The licence is at the end of this text.

Source code: https://github.com/SoliraZ/Ailune
The source of each version is that of its tag there.

== Smooth

Ailune is a modified version of Smooth (https://github.com/fursonek/smooth),
changed since December 2026, starting from Smooth 0.7.2.
Copyright (c) Smooth contributors. GPL-3.0-only.

Its libraries smooth-compose, smooth-motion and smooth-shapes are offered under
MIT or Apache-2.0. The Apache License 2.0 is further down.
";

/// `{rust}` stands for the version that builds the program: it is not the same on every computer, so `build.rs` and the
/// release workflow put it in.
const STD: &str = "\
== Rust standard library

The program contains the standard library of Rust {rust} and what that is
built from, under MIT or Apache-2.0 for the most part. Copyright (c) The Rust
Project Contributors. Its copyright notice:
https://github.com/rust-lang/rust/blob/{rust}/COPYRIGHT
All authors and licences are in share/doc/rust/COPYRIGHT-library.html of that
version of Rust.
";

struct Library {
    license: String,
    source: String,
    folder: PathBuf,
    /// The programs it is in.
    on: BTreeSet<&'static str>,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn metadata(target: &str) -> Value {
    let out = Command::new(env!("CARGO")).args(["metadata", "--format-version", "1", "--locked", "--filter-platform", target]).current_dir(root()).output().expect("cargo runs");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).expect("cargo writes JSON")
}

/// The libraries of others that end up in the program: what `ailune` needs to run, and what that needs. What only serves to
/// build it (build scripts, macros and tests) is left out.
fn libraries() -> BTreeMap<(String, String), Library> {
    let mut found = BTreeMap::new();
    for (target, arch) in TARGETS {
        let m = metadata(target);
        let packages: BTreeMap<&str, &Value> = m["packages"].as_array().unwrap().iter().map(|p| (p["id"].as_str().unwrap(), p)).collect();
        let nodes: BTreeMap<&str, &Value> = m["resolve"]["nodes"].as_array().unwrap().iter().map(|n| (n["id"].as_str().unwrap(), n)).collect();
        let shell = packages.values().find(|p| p["name"] == "smooth-shell").expect("the program")["id"].as_str().unwrap();
        let (mut open, mut seen) = (vec![shell], BTreeSet::new());
        while let Some(id) = open.pop() {
            let p = packages[id];
            let is_macro = p["targets"].as_array().unwrap().iter().any(|t| t["kind"].as_array().unwrap().iter().any(|k| k == "proc-macro"));
            if is_macro || !seen.insert(id) {
                continue;
            }
            for d in nodes[id]["deps"].as_array().unwrap() {
                // No kind is an ordinary dependency.
                if d["dep_kinds"].as_array().unwrap().iter().any(|k| k["kind"].is_null()) {
                    open.push(d["pkg"].as_str().unwrap());
                }
            }
            // Those of this repository have no source.
            if p["source"].is_null() {
                continue;
            }
            let text = |k: &str| p[k].as_str().unwrap_or("").to_string();
            found
                .entry((text("name"), text("version")))
                .or_insert_with(|| Library {
                    license: text("license"),
                    source: text("repository"),
                    folder: Path::new(p["manifest_path"].as_str().unwrap()).parent().unwrap().to_path_buf(),
                    on: BTreeSet::new(),
                })
                .on
                .insert(arch);
        }
    }
    found
}

/// A text as it is put in: no marks of the system it was written on, and no line too long to show.
fn clean(text: &str) -> String {
    let mut out = String::new();
    for line in text.trim_start_matches('\u{feff}').replace('\t', "    ").lines() {
        let line: String = line.chars().filter(|c| !c.is_control()).collect();
        let line = line.trim_end();
        let indent = &line[..line.len() - line.trim_start().len()];
        let indent = if indent.len() < WIDTH / 2 { indent } else { "" };
        let mut row = String::new();
        for word in line.split_whitespace() {
            if !row.is_empty() && indent.len() + row.chars().count() + 1 + word.chars().count() > WIDTH {
                out += &format!("{indent}{row}\n");
                row.clear();
            }
            if !row.is_empty() {
                row.push(' ');
            }
            row += word;
        }
        // Short lines stay exactly as they are, with their runs of spaces.
        if line.chars().count() <= WIDTH {
            out += line;
        } else {
            out += &format!("{indent}{row}");
        }
        out.push('\n');
    }
    format!("{}\n", out.trim_matches('\n'))
}

fn read(path: &Path) -> String {
    clean(&fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
}

/// The files that go with a library. Where it offers a choice, MIT is taken, or else Apache.
fn texts(name: &str, lib: &Library) -> Vec<String> {
    let mut files: Vec<(String, PathBuf)> = fs::read_dir(&lib.folder)
        .expect("the library is there")
        .flatten()
        .filter(|f| f.path().is_file())
        .map(|f| (f.file_name().to_string_lossy().to_lowercase(), f.path()))
        .filter(|(n, _)| ["license", "licence", "copying", "copyright", "notice", "unlicense"].iter().any(|s| n.starts_with(s)))
        .collect();
    files.sort();
    let offers: Vec<&str> = lib.license.split(" OR ").flat_map(|l| l.split('/')).map(str::trim).collect();
    if !lib.license.contains(" AND ") {
        if let Some(mark) = [("MIT", "mit"), ("Apache-2.0", "apache")].iter().find(|(l, _)| offers.contains(l)).map(|(_, mark)| *mark) {
            let chosen: Vec<_> = files.iter().filter(|(n, _)| n.contains(mark) || n.starts_with("notice")).cloned().collect();
            if chosen.iter().any(|(n, _)| !n.starts_with("notice")) {
                files = chosen;
            }
        }
    }
    assert!(!files.is_empty(), "{name} comes without the text of its licence ({})", lib.license);
    files.iter().map(|(_, p)| read(p)).collect()
}

fn notices() -> String {
    let libs = libraries();
    let phosphor = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/phosphor/LICENSE");
    let mut out = clean(HEAD);
    out += &format!("\n== Phosphor Icons 2.1.1\n\nSome of the signs on the screen. https://phosphoricons.com\n\n{}", read(&phosphor));

    out += "\n== Rust libraries\n\n";
    // The same text is printed once, with all it belongs to.
    let mut shared: Vec<(String, Vec<String>)> = vec![];
    for ((name, version), lib) in &libs {
        let only = if lib.on.len() < TARGETS.len() { format!(", {} only", lib.on.iter().copied().collect::<Vec<_>>().join(", ")) } else { String::new() };
        out += &clean(&format!("{name} {version} ({}{only})\n    {}", lib.license, lib.source));
        for text in texts(name, lib) {
            let of = format!("{name} {version}");
            match shared.iter_mut().find(|(t, _)| *t == text) {
                Some((_, all)) => all.push(of),
                None => shared.push((text, vec![of])),
            }
        }
    }
    for (text, of) in shared {
        out += &format!("\n== Licence of {}\n\n", of[0]);
        if of.len() > 1 {
            out += &format!("{}\n", clean(&format!("The same text applies to {}.", of[1..].join(", "))));
        }
        out += &text;
    }
    out += "\n";
    out += &clean(STD);

    // The text as the foundation publishes it, from a library that brings it along.
    let serde = libs.iter().find(|((name, _), _)| name == "serde").expect("serde").1;
    out += &format!("\n== Apache License 2.0\n\n{}", read(&serde.folder.join("LICENSE-APACHE")));
    out += &format!("\n== GNU General Public License, version 3\n\n{}", read(&root().join("LICENSE")));
    out
}

#[test]
fn the_notices_are_up_to_date() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("res/NOTICES.txt");
    let now = notices();
    if std::env::var_os("UPDATE_NOTICES").is_some() {
        fs::write(&path, &now).expect("the notices can be written");
    }
    let kept = fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    let differs = kept.lines().zip(now.lines()).position(|(a, b)| a != b).unwrap_or_else(|| kept.lines().count().min(now.lines().count()));
    assert!(kept == now, "res/NOTICES.txt is out of date from line {}: UPDATE_NOTICES=1 cargo test -p smooth-shell --test notices", differs + 1);
}

#[test]
fn long_lines_are_broken_at_words() {
    let long = format!("  {}", "word ".repeat(30));
    let broken = clean(&long);
    assert!(broken.lines().count() > 1 && broken.lines().all(|l| l.len() <= WIDTH && l.starts_with("  word")), "{broken}");
    assert_eq!(clean("a    b\r\n\r\n"), "a    b\n");
}
