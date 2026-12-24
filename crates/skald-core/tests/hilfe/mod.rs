//! Kleine Spiele aus Textdateien, für die Tests nebenan. Nicht jeder braucht alles davon.
#![allow(dead_code)]
pub mod pferd;
pub mod puppe;

use skald_asset::{Bone, MeshInfo};
use skald_core::{assets::Assets, files::Workspace, input::Input, script::Game};
use std::{path::PathBuf, sync::Arc};

/// Legt ein Spiel mit diesen Dateien an, dazu ein Schlangenskelett als Modell "wurm".
pub fn game(name: &str, files: &[(&str, &str)]) -> Assets {
    let root: PathBuf = std::env::temp_dir().join(format!("skald_spiel_{name}"));
    std::fs::remove_dir_all(&root).ok();
    let base = [
        ("game.toml", "title = \"t\"\nstart = \"s\""),
        ("materials.toml", ""),
        ("../../cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#),
    ];
    for (f, t) in base.iter().chain(files) {
        let p = match f.strip_prefix("../../") {
            Some(f) => root.join(f),
            None => root.join("games/t").join(f),
        };
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }
    let mut a = Assets::open(&Workspace::flat(root), "t").unwrap();
    let mut m = MeshInfo::default();
    m.bones = (0..4)
        .map(|i| Bone {
            name: format!("spine_{i}"),
            parent: i - 1,
            pos: [0.0, 0.0, 1.0].into(),
            rot: Default::default(),
        })
        .collect();
    a.models.insert("wurm".into(), Arc::new(m));
    a
}
pub fn frame() -> Input {
    Input { dt: 1.0 / 60.0, ..Default::default() }
}
pub fn run(g: &mut Game, a: &Assets, n: usize) {
    (0..n).for_each(|_| g.tick(a, frame(), [1920, 1080]).unwrap());
}
