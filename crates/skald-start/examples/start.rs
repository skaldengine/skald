//! Zum Bauen der Vorlagen, ohne das ganze Programm:
//!   cargo run --release -p skald-start --example start -- <Art> <Ordner>
//! schreibt ein Spiel. Mit `assets` als drittem Wort nur Modelle, Oberflächen und Klänge.
use anyhow::{Context, Result};
use std::path::PathBuf;

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let k = skald_start::kind(a.first().context("start <kind> <folder> [assets]")?)?;
    let dir = PathBuf::from(a.get(1).context("start <kind> <folder> [assets]")?);
    let name = dir.file_name().and_then(|n| n.to_str()).context("the folder needs a name")?.to_string();
    match a.get(2).map(|s| &s[..]) {
        Some("assets") => skald_start::assets(&dir, k),
        _ => skald_start::create(&dir, &name, k),
    }
}
