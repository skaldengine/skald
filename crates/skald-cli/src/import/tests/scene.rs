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
    assert!(
        i.notes.iter().any(|n| n.contains("3 copies of 'Post'")) && i.notes.iter().any(|n| n.contains("--file-scene"))
    );
    let doc = Doc::parse(&b, Path::new(".")).unwrap();
    let one = convert(&doc, &opts(), Cut::One(0)).unwrap();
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
    assert!(near(l.pos, Vec3::new(-1.0, 2.0, -3.0)) && near(l.dir, Vec3::Z), "{} {}", l.pos, l.dir);
    assert!((l.outer - 40.1).abs() < 0.1 && l.power == Some(300.0));

    let game = root.game("fresh");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("game.toml"), "format = 2\n").unwrap();
    run(&root, "fresh", &Opts { file: root.join("car.glb"), ..opts() }).unwrap();
    let t: toml::Table = std::fs::read_to_string(game.join("prefabs/car.toml")).unwrap().parse().unwrap();
    assert_eq!(t["root"]["model"].as_str(), Some("car"));
    let lamp = &t["object"][0];
    assert_eq!((lamp["name"].as_str(), lamp["light"]["kind"].as_str()), (Some("head_light"), Some("spot")));
    std::fs::remove_dir_all(&*root).ok();
}
#[test]
fn every_object_of_a_split_file_keeps_its_own_material() {
    let mut g = Glb::default();
    let mut part = |material: usize, color: [f32; 3]| {
        let mut p = quad(&mut g, false);
        p["attributes"]["COLOR_0"] = g.floats("VEC3", 3, &color.repeat(4)).into();
        p["material"] = material.into();
        json!({"primitives": [p]})
    };
    let meshes = [part(0, [1.0; 3]), part(1, [1.0; 3]), part(1, [1.0, 0.0, 0.0]), part(1, [1.0; 3])];
    let b = g.build(json!({"meshes": meshes, "materials": [{"name": "Oak"}, {"name": "Iron"}],
        "nodes": [{"mesh": 0}, {"mesh": 1}, {"mesh": 2}, {"mesh": 3}]}));
    let (doc, o) = (Doc::parse(&b, Path::new(".")).unwrap(), opts());
    let mut file = Source::new(&doc, "thing", &o).unwrap();
    let names: Vec<_> = (0..4).map(|k| file.convert(Cut::One(k)).unwrap().mesh.materials).collect();
    assert_eq!(names, [["thing_oak"], ["thing_iron"], ["thing_iron_f1"], ["thing_iron"]]);
}
