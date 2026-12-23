//! Höhenkarte der Wiese zwischen Bergen, passend zu den Modellen `terrain` und `mountains`.
use crate::terrain;
use anyhow::Result;
use skald_asset::make::save_height;
use std::path::Path;

pub fn write(dir: &Path) -> Result<()> {
    save_height(&dir.join("terrain.hgt"), 481, -120.0, 0.5, terrain::height)
}
