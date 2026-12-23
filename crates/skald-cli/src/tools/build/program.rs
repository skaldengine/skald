//! Das Programm ohne Dev-Teile übersetzen.
use anyhow::{Context, Result};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

/// Rückgabe: fertige Programmdatei
/// `icon`: eigenes Symbol als .ico-Datei
pub fn program(root: &Path, icon: Option<PathBuf>) -> Result<PathBuf> {
    let target = root.join("target/spiel");
    // Meldungen im Programm nennen Quelldateien. Der Name des Benutzers und seine Ordner gehen Spieler nichts an.
    // Bei mehreren Treffern gilt der letzte
    let home = std::env::home_dir().unwrap_or_default();
    let remap: Vec<_> = [(home.as_path(), "~"), (root, "skald")]
        .iter()
        .filter(|(p, _)| p.components().count() > 1)
        .map(|(p, n)| format!("--remap-path-prefix={}={n}", p.display()))
        .collect();
    let mut c = Command::new("cargo");
    if let Some(i) = icon {
        c.env("SKALD_ICON", i);
    }
    let ok = c
        .args(["build", "--profile", "dist", "-p", "skald-cli", "--no-default-features", "--target-dir"])
        .arg(&target)
        .env("CARGO_ENCODED_RUSTFLAGS", remap.join("\x1f"))
        .current_dir(root)
        .status()
        .context("could not start cargo")?;
    anyhow::ensure!(ok.success(), "The program could not be built");
    Ok(target.join("dist").join(format!("skald{}", std::env::consts::EXE_SUFFIX)))
}
