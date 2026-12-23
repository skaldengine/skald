//! Was eine Art von Spiel außer Modellen, Oberflächen und Klängen braucht, zum Beispiel Höhenkarten oder Bilder.
//! Jede Datei hier hat ein `write`, das in den Ordner des neuen Spiels schreibt. Genannt wird sie in `kind.toml`:
//! `art = ["meadow"]`
mod meadow;

use anyhow::{Context, Result};
use std::path::Path;

type Make = fn(&Path) -> Result<()>;
const ALL: &[(&str, Make)] = &[("meadow", meadow::write)];

pub fn find(name: &str) -> Option<Make> {
    ALL.iter().find(|a| a.0 == name).map(|a| a.1)
}
pub fn write(dir: &Path, names: &[impl AsRef<str>]) -> Result<()> {
    names.iter().map(AsRef::as_ref).try_for_each(|n| {
        find(n).with_context(|| format!("there is no art '{n}'"))?(dir)?;
        crate::progress::step();
        Ok(())
    })
}
