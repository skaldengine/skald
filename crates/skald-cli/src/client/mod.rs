//! Befehle von der Kommandozeile an den laufenden Dev-Modus.
mod args;
mod pretty;

pub use pretty::pretty;

use crate::{
    boot,
    commands::{find, help},
    dev, hitch, perf,
};
use anyhow::{Context, Result};
use std::path::Path;

/// `words`: Name des Befehls und seine Angaben
pub fn call(root: &Path, game: &str, words: &[String]) -> Result<()> {
    let c = find(&words[0])
        .with_context(|| format!("Unknown command '{}'. 'skald docs commands' lists all of them", words[0]))?;
    if words[1..].iter().any(|w| w == "--help" || w == "-h") {
        print!("{}", help(c));
        return Ok(());
    }
    let a = args::args(c, &words[1..])?;
    // Aufgezeichnete Ruckler und Messungen liegen auf der Platte, dafür muss kein Spiel laufen
    let text = |k: &str| a.get(k).and_then(|w| w.as_str());
    let v = match (c.name, text("what")) {
        ("perf", Some("hitches")) => {
            hitch::list::list(&boot::notes_dir(root), a.get("nr").and_then(|n| n.as_u64()).map(|n| n as u32))?
        }
        ("perf", Some("history")) => perf::history::show(root, game, text("scene"))?,
        _ => dev::ask(root, c.name, a)?,
    };
    println!("{}", pretty(&v));
    if v["errors"].as_array().is_some_and(|e| !e.is_empty()) {
        std::process::exit(1);
    }
    Ok(())
}
