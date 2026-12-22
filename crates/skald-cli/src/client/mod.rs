//! Befehle von der Kommandozeile an den laufenden Dev-Modus.
mod args;
mod pretty;

pub use pretty::pretty;

use crate::{
    commands::{find, help},
    dev,
};
use anyhow::{Context, Result};
use std::path::Path;

/// `words`: Name des Befehls und seine Angaben
pub fn call(root: &Path, words: &[String]) -> Result<()> {
    let c = find(&words[0])
        .with_context(|| format!("Unknown command '{}'. 'skald docs commands' lists all of them", words[0]))?;
    if words[1..].iter().any(|w| w == "--help" || w == "-h") {
        print!("{}", help(c));
        return Ok(());
    }
    let v = dev::ask(root, c.name, args::args(c, &words[1..])?)?;
    println!("{}", pretty(&v));
    if v["errors"].as_array().is_some_and(|e| !e.is_empty()) {
        std::process::exit(1);
    }
    Ok(())
}
