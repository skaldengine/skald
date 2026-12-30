use super::cook_models;
use glam::{Vec3, Vec3Swizzles};
use skald_asset::{Bone, RawMesh, Skin, Vertex, pack_normal};
use skald_core::{
    assets::{Assets, Needs},
    files::Workspace,
};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

const BEFORE: Duration = Duration::from_secs(1_000_000_000);

fn cube() -> RawMesh {
    let mut m = RawMesh { materials: vec!["plaster".into()], ..Default::default() };
    for k in 0..6 {
        let mut n = Vec3::ZERO;
        n[k / 2] = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (u, first) = (n.yzx(), m.vertices.len() as u32);
        let v = n.cross(u);
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let pos = (n + u * a + v * b).into();
            m.vertices.push(Vertex { pos, normal: pack_normal(n), ..Default::default() });
        }
        m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        m.tri_material.extend([0, 0]);
    }
    m
}
fn figure() -> RawMesh {
    let mut m = cube();
    m.skin = vec![Skin { joints: [0; 4], weights: [255, 0, 0, 0] }; m.vertices.len()];
    m.bones = vec![Bone { name: "hips".into(), parent: -1, pos: Default::default(), rot: Default::default() }];
    m
}
fn game(root: &Path) {
    let models = root.join("games/t/models");
    fs::remove_dir_all(root).ok();
    fs::create_dir_all(&models).unwrap();
    fs::create_dir_all(root.join("cache/cooked")).unwrap();
    fs::write(root.join("games/t/game.toml"), "title = \"t\"\nstart = \"s\"\n").unwrap();
    fs::write(root.join("games/t/materials.toml"), "").unwrap();
    fs::write(root.join("cache/cooked/font.json"), r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#).unwrap();
    cube().save(&models.join("house.skraw")).unwrap();
    figure().save(&models.join("guard.skraw")).unwrap();
}
fn build(root: &Path) -> Vec<PathBuf> {
    let mut a = Assets::open(&Workspace::flat(root), "t").unwrap();
    let models = ["guard", "house"].map(String::from);
    let files = models.iter().map(|m| a.cook.mesh_files(m).1).collect();
    cook_models(&mut a, &Needs { models: models.into(), ..Default::default() }).unwrap();
    files
}
fn age(f: &Path) {
    fs::File::options().write(true).open(f).unwrap().set_modified(SystemTime::UNIX_EPOCH + BEFORE).unwrap();
}
fn is_old(f: &Path) -> bool {
    fs::metadata(f).unwrap().modified().unwrap() == SystemTime::UNIX_EPOCH + BEFORE
}

#[test]
fn a_build_cooks_what_older_rules_made_and_nothing_else() {
    let root = std::env::temp_dir().join(format!("skald_build_rules_{}", std::process::id()));
    game(&root);
    for f in build(&root) {
        let key = f.with_extension("key");
        let now = fs::read_to_string(&key).unwrap();
        age(&f);
        build(&root);
        assert!(is_old(&f), "{} is up to date and was cooked again", f.display());
        fs::write(&key, format!("{now}-older")).unwrap();
        build(&root);
        assert!(!is_old(&f), "{} was made by older rules and stayed", f.display());
        assert_eq!(fs::read_to_string(&key).unwrap(), now);
    }
    fs::remove_dir_all(root).unwrap();
}
