//! Oberflächen des Startspiels: eine Funktion je Textursatz, hier steht die Liste.
mod craft;
mod grass;
mod ground;
mod stone;

use anyhow::Result;
use rayon::prelude::*;
use skald_asset::make::Surface;
use std::path::Path;

const ALL: [(&str, fn() -> Surface); 7] = [
    ("grass", grass::grass),
    ("earth", ground::earth),
    ("rock", stone::rock),
    ("stone", stone::stone),
    ("moss", ground::moss),
    ("wood", craft::wood),
    ("cloth", craft::cloth),
];

pub fn write(dir: &Path) -> Result<()> {
    ALL.par_iter().try_for_each(|(n, f)| f().save(dir, n))
}
