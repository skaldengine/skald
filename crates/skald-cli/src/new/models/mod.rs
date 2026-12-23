//! Modelle des Startspiels: hier steht die Liste, gebaut wird in den Dateien daneben.
mod bridge;
mod crystal;
mod ground;
mod meadow;
mod mesh;
mod puppet;
mod solid;
mod stones;
mod tree;

use anyhow::Result;
use glam::Vec3;
use meadow::meadow;
use rayon::prelude::*;
use skald_asset::RawMesh;
use std::path::Path;
use stones::{column, menhir, rock};
use tree::tree;

type Make = fn() -> RawMesh;
const ALL: [(&str, Make); 21] = [
    ("terrain", ground::terrain),
    ("mountains", ground::mountains),
    ("rock0", || rock(3, Vec3::new(0.95, 0.70, 0.80), 44)),
    ("rock1", || rock(8, Vec3::new(0.70, 0.62, 0.95), 44)),
    ("rock2", || rock(14, Vec3::new(1.10, 0.52, 0.85), 44)),
    ("menhir0", || menhir(1, Vec3::new(0.56, 1.45, 0.32))),
    ("menhir1", || menhir(5, Vec3::new(0.46, 1.62, 0.36))),
    ("menhir2", || menhir(9, Vec3::new(0.68, 1.22, 0.30))),
    ("column", || column(2, None)),
    ("column_broken", || column(6, Some(1.7))),
    ("lintel", stones::lintel),
    ("pedestal", stones::pedestal),
    ("stairs", bridge::stairs),
    ("bridge", bridge::bridge),
    ("slab", bridge::slab),
    ("crystal", crystal::crystal),
    ("meadow0", || meadow(2, 0)),
    ("meadow1", || meadow(5, 9)),
    ("tree0", || tree(1, 9.5)),
    ("tree1", || tree(4, 7.0)),
    ("wanderer", puppet::puppet),
];

pub fn write(dir: &Path) -> Result<()> {
    ALL.par_iter().try_for_each(|(n, f)| f().save(&dir.join(format!("{n}.skraw"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Alle Startmodelle lassen sich aufbereiten, und die Figur hat das Skelett, das die Engine will.
    #[test]
    fn starter_models_cook() {
        let d = std::env::temp_dir().join(format!("skald_new_{}", std::process::id()));
        write(&d).unwrap();
        for f in std::fs::read_dir(&d).unwrap().flatten() {
            let m = RawMesh::load(&f.path()).unwrap().cook(&[], &[]).unwrap();
            if f.file_name() == "wanderer.skraw" {
                skald_core::anim::Rig::new(&m.info.bones).unwrap();
            }
        }
        std::fs::remove_dir_all(d).ok();
    }
}
