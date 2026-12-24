//! Die Programme ohne Dev-Teile: Sie kommen mit der Engine. Nur wer sie selbst übersetzt, übersetzt auch diese.
use super::system::System;
use anyhow::{Context, Result, bail, ensure};
use memchr::memmem::find;
use std::{
    env::consts::EXE_SUFFIX,
    path::{Path, PathBuf},
    process::Command,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const SITE: &str = env!("CARGO_PKG_REPOSITORY");

/// Rückgabe: fertige Programmdatei des Spiels. `root`: Ordner der Engine
pub fn player(root: &Path) -> Result<PathBuf> {
    let own = root.join("player").join(format!("skald-player{EXE_SUFFIX}"));
    if own.is_file() {
        return Ok(own);
    }
    ensure!(root.join("crates").is_dir(), "{} is missing. Unpack Skald again.", own.display());
    println!("Compiling the player from the sources of the engine …");
    compile(root, "skald", &["skald-cli", "--no-default-features"])
}
/// Dasselbe für einen Server, auch für ein anderes System als dieses. `given`: Datei, die jemand selbst nennt
pub fn server(root: &Path, on: System, given: Option<&Path>) -> Result<PathBuf> {
    let own = root.join("player").join(on.server());
    let exe = match given {
        Some(p) => p.into(),
        None if own.is_file() => own,
        None if on == System::HERE && root.join("crates").is_dir() => {
            println!("Compiling the server from the sources of the engine …");
            return compile(root, "skald-server", &["skald-server"]);
        }
        None => bail!(
            "The server program for {on} is not here. Download {} from {SITE}/releases/tag/v{VERSION} into {}, \
             or name your own one with --program. See: skald docs your-own-server",
            on.server(),
            root.join("player").display()
        ),
    };
    let b = std::fs::read(&exe).with_context(|| format!("could not read {}", exe.display()))?;
    fits(&b, on).with_context(|| format!("{} cannot be used", exe.display()))?;
    Ok(exe)
}
/// Eine Datei von irgendwoher: das richtige Programm, für dieses System, aus dieser Fassung?
fn fits(exe: &[u8], on: System) -> Result<()> {
    let is = System::of(exe).context("it is not a program for a server")?;
    ensure!(is == on, "it is for {is}, and this server is for {on}. Choose with --server, for example --server linux");
    let (before, after) = skald_server::MARK.split_once(VERSION).context("the mark has no version")?;
    let at = find(exe, before.as_bytes()).context("it is not skald-server")? + before.len();
    let rest = &exe[at..exe.len().min(at + 60)];
    let version = String::from_utf8_lossy(&rest[..find(rest, after.as_bytes()).unwrap_or(0)]);
    ensure!(
        version == VERSION,
        "it belongs to Skald {version}, and this is {VERSION}. Get the one from {SITE}/releases/tag/v{VERSION}"
    );
    Ok(())
}
/// `what`: Paket und seine Merkmale. Rückgabe: das Programm `name` daraus
fn compile(root: &Path, name: &str, what: &[&str]) -> Result<PathBuf> {
    let target = root.join("target/spiel");
    // Meldungen im Programm nennen Quelldateien. Der Name des Benutzers und seine Ordner gehen Spieler nichts an.
    // Bei mehreren Treffern gilt der letzte
    let home = std::env::home_dir().unwrap_or_default();
    let remap: Vec<_> = [(home.as_path(), "~"), (root, "skald")]
        .iter()
        .filter(|(p, _)| p.components().count() > 1)
        .map(|(p, n)| format!("--remap-path-prefix={}={n}", p.display()))
        .collect();
    let ok = Command::new("cargo")
        .args(["build", "--profile", "dist", "--target-dir"])
        .arg(&target)
        .arg("-p")
        .args(what)
        .env("CARGO_ENCODED_RUSTFLAGS", remap.join("\x1f"))
        .current_dir(root)
        .status()
        .context("could not start cargo")?;
    ensure!(ok.success(), "The program could not be built");
    Ok(target.join("dist").join(format!("{name}{EXE_SUFFIX}")))
}

#[test]
fn only_the_right_program_becomes_a_server() {
    let linux: System = "linux".parse().unwrap();
    let mut b = vec![0; 64];
    b[..4].copy_from_slice(b"\x7fELF");
    b[18] = 62;
    let with = |t: &str| fits(&[&b[..], t.as_bytes(), b"\n..."].concat(), linux).map_err(|e| e.to_string());
    assert_eq!(with(skald_server::MARK), Ok(()));
    assert!(with("something else").unwrap_err().contains("not skald-server"));
    let old = skald_server::MARK.replace(VERSION, "0.0.7");
    assert!(with(&old).unwrap_err().contains("belongs to Skald 0.0.7"));
    let e = fits(&b, "linux-arm".parse().unwrap()).unwrap_err().to_string();
    assert!(e.contains("it is for Linux (x86_64)"), "{e}");
    assert!(fits(b"PK", linux).is_err());
}
