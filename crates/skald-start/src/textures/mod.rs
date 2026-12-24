//! Oberflächen der Startspiele: eine Funktion je Textursatz, hier steht die Liste.
mod craft;
mod grass;
mod ground;
mod industry;
mod paving;
mod stone;

use anyhow::{Context, Result};
use rayon::prelude::*;
use skald_asset::make::Surface;
use std::path::Path;

type Make = fn() -> Surface;
const ALL: [(&str, Make); 13] = [
    ("grass", grass::grass),
    ("earth", ground::earth),
    ("rock", stone::rock),
    ("stone", stone::stone),
    ("moss", ground::moss),
    ("wood", craft::wood),
    ("cloth", craft::cloth),
    ("concrete", industry::concrete),
    ("steel", industry::steel),
    ("paint", industry::paint),
    ("metal", industry::metal),
    ("cobble", paving::cobble),
    ("tiles", paving::tiles),
];
pub fn find(name: &str) -> Option<Make> {
    ALL.iter().find(|a| a.0 == name).map(|a| a.1)
}
pub fn write(dir: &Path, names: &[impl AsRef<str> + Sync]) -> Result<()> {
    names.par_iter().map(AsRef::as_ref).try_for_each(|n| {
        find(n).with_context(|| format!("there is no texture set '{n}'"))?().save(dir, n)?;
        crate::progress::step();
        Ok(())
    })
}
