//! Das Programm ohne Dev-Teile: Es kommt mit der Engine. Nur wer sie selbst übersetzt, übersetzt auch dieses.
use anyhow::{Context, Result, ensure};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

/// Rückgabe: fertige Programmdatei. `root`: Ordner der Engine
pub fn program(root: &Path) -> Result<PathBuf> {
    let own = root.join("player").join(format!("skald-player{}", std::env::consts::EXE_SUFFIX));
    if own.is_file() {
        return Ok(own);
    }
    ensure!(root.join("crates").is_dir(), "{} is missing. Unpack Skald again.", own.display());
    println!("Compiling the player from the sources of the engine …");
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
        .args(["build", "--profile", "dist", "-p", "skald-cli", "--no-default-features", "--target-dir"])
        .arg(&target)
        .env("CARGO_ENCODED_RUSTFLAGS", remap.join("\x1f"))
        .current_dir(root)
        .status()
        .context("could not start cargo")?;
    ensure!(ok.success(), "The program could not be built");
    Ok(target.join("dist").join(format!("skald{}", std::env::consts::EXE_SUFFIX)))
}
