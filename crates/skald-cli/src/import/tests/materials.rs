//! Aus einem Material mit fünf Bildern werden ein Textursatz und TOML, auch beim zweiten Import nur einmal.
use super::*;
use crate::import::run;
use skald_asset::RawMesh;

#[test]
fn pictures_of_the_game_with_the_same_name_stay() {
    let mut g = Glb::default();
    let p = quad(&mut g, false);
    g.image([200, 100, 50]);
    let b = g.build(json!({
        "meshes": [{"primitives": [p]}],
        "nodes": [{"mesh": 0}],
        "materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}],
    }));
    let root = std::env::temp_dir().join(format!("skald-import-own-{}", std::process::id()));
    let root = skald_core::files::Workspace::flat(root);
    let game = root.game("probe");
    std::fs::create_dir_all(game.join("textures")).unwrap();
    std::fs::write(game.join("game.toml"), "").unwrap();
    std::fs::write(game.join("materials.toml"), "[wood]\na = { set = \"wood\", size = 2 }\n").unwrap();
    std::fs::write(game.join("textures/wood_base.png"), "mine").unwrap();
    std::fs::write(root.join("wood.glb"), b).unwrap();
    // Beim zweiten Mal heißt es wieder so
    for _ in 0..2 {
        run(&root, "probe", &Opts { file: root.join("wood.glb"), ..opts() }).unwrap();
        let t: toml::Table = std::fs::read_to_string(game.join("materials.toml")).unwrap().parse().unwrap();
        assert_eq!(t.keys().collect::<Vec<_>>(), ["wood", "wood_2"]);
        assert_eq!(t["wood_2"]["a"]["set"].as_str(), Some("wood_2"));
    }
    assert_eq!(std::fs::read(game.join("textures/wood_base.png")).unwrap(), b"mine");
    assert!(game.join("textures/wood_2_base.png").exists());
    std::fs::remove_dir_all(&*root).ok();
}
#[test]
fn materials_become_sets_and_toml() {
    let mut g = Glb::default();
    let p = quad(&mut g, false);
    for c in [[200, 100, 50], [128, 200, 230], [0, 60, 90], [100, 0, 0], [0, 255, 0]] {
        g.image(c);
    }
    let b = g.build(json!({
        "meshes": [{"primitives": [p]}],
        "nodes": [{"mesh": 0}],
        "materials": [{
            "name": "Green paint", "doubleSided": true, "alphaMode": "MASK",
            "pbrMetallicRoughness": {
                "baseColorTexture": {"index": 0}, "baseColorFactor": [0.5, 1, 1, 1],
                "metallicRoughnessTexture": {"index": 2}, "roughnessFactor": 0.7, "metallicFactor": 0.25,
            },
            "normalTexture": {"index": 1, "scale": 0.8},
            "occlusionTexture": {"index": 3, "strength": 0.5},
            "emissiveTexture": {"index": 4}, "emissiveFactor": [1, 1, 1],
            "extensions": {"KHR_materials_emissive_strength": {"emissiveStrength": 3}},
        }],
    }));
    let root = std::env::temp_dir().join(format!("skald-import-{}", std::process::id()));
    let root = skald_core::files::Workspace::flat(root);
    let game = root.game("probe");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("game.toml"), "").unwrap();
    std::fs::write(game.join("materials.toml"), "[alt]\nwear = 1").unwrap();
    std::fs::write(root.join("Mein Ding.glb"), b).unwrap();
    let o = Opts { file: root.join("Mein Ding.glb"), ..opts() };
    run(&root, "probe", &o).unwrap();
    run(&root, "probe", &o).unwrap();
    let t: toml::Table = std::fs::read_to_string(game.join("materials.toml")).unwrap().parse().unwrap();
    assert_eq!(t.keys().collect::<Vec<_>>(), ["alt", "mein_ding"], "a second import must not add anything twice");
    let d: skald_render::MaterialDesc = t["mein_ding"].clone().try_into().unwrap();
    assert_eq!(
        (d.a.set.as_str(), d.a.uv, d.a.tint, d.a.rough, d.a.metal, d.a.bump),
        ("mein_ding", true, [0.5, 1.0, 1.0], 0.7, 0.25, 0.8)
    );
    assert_eq!((d.two_sided, d.emissive, d.glow_mask), (true, [0.0, 3.0, 0.0], 1.0));
    let px = |k: &str| {
        let i = image::open(game.join(format!("textures/mein_ding_{k}.png"))).unwrap().into_rgb8();
        assert_eq!(i.dimensions(), (16, 16), "power of two");
        i.get_pixel(7, 9).0
    };
    assert_eq!(
        (px("base"), px("norm"), px("orm"), px("mask")),
        ([200, 100, 50], [128, 55, 230], [178, 60, 90], [255; 3])
    );
    skald_asset::cook_set(&game.join("textures"), "mein_ding").unwrap();
    let m = RawMesh::load(&game.join("models/mein_ding.skraw")).unwrap();
    assert_eq!((m.tri_material.len(), m.cook(&[], &[]).unwrap().info.materials), (2, vec!["mein_ding".to_string()]));
    std::fs::remove_dir_all(&*root).ok();
}
#[test]
fn split_objects_keep_their_own_looks_and_names() {
    let mut g = Glb::default();
    let p = quad(&mut g, false);
    let mut q = p.clone();
    q["material"] = 1.into();
    let of = |name: &str, rough: f32| json!({"name": name, "pbrMetallicRoughness": {"roughnessFactor": rough}});
    let b = g.build(json!({"meshes": [{"primitives": [p]}, {"primitives": [q]}],
        "nodes": [{"name": "Rock", "mesh": 0}, {"name": "rock", "mesh": 1}, {"name": "Bush", "mesh": 1}],
        "materials": [of("Skin", 0.25), of("skin", 0.75)]}));
    let root = std::env::temp_dir().join(format!("skald-import-split-{}", std::process::id()));
    let root = skald_core::files::Workspace::flat(root);
    let game = root.game("probe");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("game.toml"), "").unwrap();
    std::fs::write(root.join("pack.glb"), b).unwrap();
    run(&root, "probe", &Opts { file: root.join("pack.glb"), split: true, ..opts() }).unwrap();
    let t: toml::Table = std::fs::read_to_string(game.join("materials.toml")).unwrap().parse().unwrap();
    for (model, material, rough) in
        [("pack_rock", "pack_skin", 0.25), ("pack_rock_2", "pack_skin_2", 0.75), ("pack_bush", "pack_skin_2", 0.75)]
    {
        let m = RawMesh::load(&game.join(format!("models/{model}.skraw"))).unwrap();
        assert_eq!(m.materials, [material], "{model}");
        let d: skald_render::MaterialDesc = t[material].clone().try_into().unwrap();
        assert_eq!(d.a.rough, rough, "{model}");
    }
    std::fs::remove_dir_all(&*root).ok();
}
