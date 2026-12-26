#![allow(dead_code)]
pub mod horse;
pub mod puppet;

use skald_asset::{Bone, MeshInfo};
use skald_core::{assets::Assets, files::Workspace, input::Input, script::Game};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

const GAME: &str = "title = \"t\"\nstart = \"s\"\n[packages]\ncars = \"0.1\"\n";
const CARS: &str = "format = 2\nname = \"cars\"\nversion = \"0.1.0\"\nnative = [\"cars\"]\n";

fn brought(package: &str) -> Vec<(String, String)> {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages").join(package);
    assert!(from.is_dir(), "packages/{package} is missing. Run: python scripts/packages.py");
    let scripts = std::fs::read_dir(from.join("scripts")).unwrap().map(|f| f.unwrap().path());
    let one = |p: PathBuf| {
        let rel = p.strip_prefix(&from).unwrap().to_string_lossy().replace('\\', "/");
        (format!("packages/{package}/{rel}"), std::fs::read_to_string(&p).unwrap())
    };
    scripts.chain([from.join("package.toml")]).map(one).collect()
}
fn packages(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let asks = |package: &str| files.iter().any(|f| f.1.contains(&format!("require(\"@{package}")));
    let mut all = vec![];
    if asks("cars") || asks("racing") {
        all.extend(brought("cars"));
    }
    if asks("racing") {
        all.push(("game.toml".into(), format!("{GAME}racing = \"0.1\"\n")));
        all.extend(brought("racing"));
    }
    all
}
pub fn game(name: &str, files: &[(&str, &str)]) -> Assets {
    let own = packages(files);
    let own = own.iter().map(|(f, t)| (f.as_str(), t.as_str()));
    let root: PathBuf = std::env::temp_dir().join(format!("skald_game_{name}"));
    std::fs::remove_dir_all(&root).ok();
    let base = [
        ("game.toml", GAME),
        ("packages/cars/package.toml", CARS),
        ("materials.toml", ""),
        ("../../cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#),
    ];
    for (f, t) in base.into_iter().chain(own).chain(files.iter().copied()) {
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
    a.models.insert("worm".into(), Arc::new(m));
    a
}
pub fn frame() -> Input {
    Input { dt: 1.0 / 60.0, ..Default::default() }
}
pub fn run(g: &mut Game, a: &Assets, n: usize) {
    (0..n).for_each(|_| g.tick(a, frame(), [1920, 1080]).unwrap());
}
