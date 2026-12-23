//! Mehrere Szenen, Abzüge und Lampen.
use super::*;
use crate::import::run;

#[test]
fn copies_become_part_of_the_model() {
    let mut g = Glb::default();
    let p = quad(&mut g, false);
    let at = g.floats("VEC3", 3, &[0.0, 0.0, 0.0, 4.0, 0.0, 0.0, 0.0, 0.0, 8.0]);
    let b = g.build(json!({"meshes": [{"primitives": [p]}], "materials": [{}], "scenes": [{"nodes": [0]}, {}],
        "nodes": [{"name": "Post", "mesh": 0, "extensions": {
            "EXT_mesh_gpu_instancing": {"attributes": {"TRANSLATION": at}}}}]}));
    let i = load(&b, &opts()).unwrap();
    assert_eq!(i.mesh.tri_material.len(), 6);
    assert!(i.mesh.vertices.iter().any(|v| near(v.pos.into(), Vec3::new(-5.0, 0.0, 0.0))));
    assert!(i.notes.iter().any(|n| n.contains("3 copies of 'Post'")) && i.notes.iter().any(|n| n.contains("--scene")));
    let doc = Doc::parse(&b, Path::new(".")).unwrap();
    let one = convert(&doc, "ding", &opts(), Some(0)).unwrap();
    assert_eq!(one.mesh.tri_material.len(), 2, "--split brings the thing itself");
}
#[test]
fn lamps_come_as_a_prefab() {
    let mut g = Glb::default();
    let p = quad(&mut g, false);
    let of = |k: usize| json!({"KHR_lights_punctual": {"light": k}});
    let b = g.build(json!({"meshes": [{"primitives": [p]}], "materials": [{}],
        "extensions": {"KHR_lights_punctual": {"lights": [
            {"type": "spot", "name": "Head light", "intensity": 300, "spot": {"outerConeAngle": 0.7}},
            {"type": "directional", "intensity": 5}]}},
        "nodes": [{"mesh": 0}, {"translation": [1, 2, 3], "extensions": of(0)}, {"extensions": of(1)}]}));
    let root = std::env::temp_dir().join(format!("skald-import-lamps-{}", std::process::id()));
    let root = skald_core::files::Workspace::flat(root);
    let game = root.game("probe");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("game.toml"), "").unwrap();
    std::fs::write(root.join("car.glb"), b).unwrap();
    run(&root, "probe", &Opts { file: root.join("car.glb"), ..opts() }).unwrap();
    let text = std::fs::read_to_string(game.join("prefabs/car.toml")).unwrap();
    let t: toml::Table = text.parse().unwrap();
    assert_eq!(t["entity"][0]["model"].as_str(), Some("car"));
    let mut lamp = t["light"][0].as_table().unwrap().clone();
    assert_eq!((t["light"].as_array().unwrap().len(), lamp.remove("name")), (1, Some("head_light".into())));
    let l: skald_core::scene::LightDesc = toml::Value::Table(lamp).try_into().unwrap();
    // glTF schaut nach +z, Skald nach −z
    assert!(near(l.pos, Vec3::new(-1.0, 2.0, -3.0)) && near(l.dir, Vec3::Z), "{} {}", l.pos, l.dir);
    assert!((l.outer - 40.1).abs() < 0.1 && l.power == Some(300.0));
    std::fs::remove_dir_all(&*root).ok();
}
