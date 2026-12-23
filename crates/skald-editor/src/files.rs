//! Eigene Dateien des Editors in cache/editor: erst daneben schreiben, dann umbenennen.
use anyhow::{Context, Result};
use serde::{Serialize, de::DeserializeOwned};
use std::path::Path;

/// Ganz oder gar nicht
pub fn write(p: &Path, b: &[u8]) -> Result<()> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, b).with_context(|| format!("{} cannot be written", tmp.display()))?;
    std::fs::rename(&tmp, p).with_context(|| format!("{} cannot be written", p.display()))
}
pub fn write_json(p: &Path, v: &impl Serialize) -> Result<()> {
    write(p, &serde_json::to_vec_pretty(v)?)
}
/// Fehlt die Datei oder passt sie nicht mehr, gilt der Standard
pub fn read_json<T: DeserializeOwned + Default>(p: &Path) -> T {
    std::fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
