//! Was sich in der Datei ohne Skelett bewegt, bewegt sich auch in der Szene.
use super::*;
use crate::import::run;
use skald_core::{assets::Folder, files::Workspace, scene::SceneDesc};

/// Mühle mit Rad, Tür mit Klinke, zwei Pfosten, von denen einer fährt, und eine Kamera, die sich nähert
fn mill() -> Vec<u8> {
    let mut g = Glb::default();
    let p = quad(&mut g, false);
    let two = g.floats("SCALAR", 1, &[1.0, 3.0]);
    let three = g.floats("SCALAR", 1, &[0.0, 1.0, 2.0]);
    let round = g.floats("VEC4", 4, &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0]);
    let ajar = g.floats("VEC4", 4, &[0.0, 0.0, 0.0, 1.0, 0.0, 0.70711, 0.0, 0.70711]);
    let away = g.floats("VEC3", 3, &[4.0, 0.0, 0.0, 4.0, 0.0, 6.0]);
    let closer = g.floats("VEC3", 3, &[0.0, 1.0, 9.0, 0.0, 1.0, 5.0]);
    let clip = |name: &str, node: usize, path: &str, times: usize, out: usize| {
        json!({"name": name, "samplers": [{"input": times, "output": out}],
            "channels": [{"sampler": 0, "target": {"node": node, "path": path}}]})
    };
    g.build(json!({"meshes": [{"primitives": [p]}], "materials": [{}],
        "cameras": [{"type": "perspective", "perspective": {"yfov": 0.5}}],
        "nodes": [
            {"name": "Wheel", "mesh": 0, "translation": [0, 2, 0]},
            {"name": "Door", "mesh": 0, "translation": [2, 0, 0], "children": [2]},
            {"name": "Handle", "mesh": 0, "translation": [0.5, 1, 0], "scale": [0.1, 0.1, 0.1]},
            {"name": "Post", "mesh": 0, "translation": [4, 0, 0]},
            {"name": "Post.001", "mesh": 0, "translation": [6, 0, 0]},
            {"name": "Eye", "translation": [0, 1, 9], "camera": 0}],
        "animations": [clip("Turn", 0, "rotation", three, round), clip("Swing", 1, "rotation", two, ajar),
            clip("Drive", 3, "translation", two, away), clip("Fly", 5, "translation", two, closer)]}))
}
#[test]
fn what_moves_in_the_file_moves_in_the_scene() {
    let root = std::env::temp_dir().join(format!("skald-import-moving-{}", std::process::id()));
    let root = Workspace::flat(root);
    let game = root.game("probe");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("game.toml"), "title = \"Probe\"\nstart = \"plaza\"\n").unwrap();
    std::fs::write(root.join("mill.glb"), mill()).unwrap();
    let o = Opts { file: root.join("mill.glb"), scene: Some("plaza".into()), ..opts() };
    run(&root, "probe", &o).unwrap();
    let s = SceneDesc::load(&Folder::open(&root, "probe").unwrap(), "plaza").unwrap();
    let of = |n: &str| {
        let e = s.entity.iter().find(|e| e.name == n).unwrap_or_else(|| panic!("{n} is missing"));
        e.parts.get("clip").cloned().unwrap_or_default()
    };
    assert_eq!(of("mill_wheel")["file"], "clips/mill");
    assert_eq!((&of("mill_wheel")["play"], &of("mill_wheel")["use"]), (&Value::Null, &Value::Null));
    assert_eq!((&of("mill_door")["use"], &of("mill_door")["play"]), (&json!("Open"), &json!("once")));
    assert_eq!(of("mill_handle")["needs"], json!(["mill_door"]));
    // Alle benutzen dasselbe Netz, der stehende Pfosten auch dasselbe Modell wie ein anderes Ding
    assert!(s.entity.iter().any(|e| e.parts.is_empty() && near(e.pos, Vec3::new(-6.0, 0.0, 0.0))));

    let read = |p: &str| std::fs::read_to_string(game.join(p)).unwrap();
    let t: toml::Table = read("clips/mill.toml").parse().unwrap();
    let track = |n: &str| {
        let all = t["track"].as_array().unwrap();
        all.iter().find(|t| t["thing"].as_str() == Some(n)).unwrap_or_else(|| panic!("{n} has no track")).clone()
    };
    let last = |v: &toml::Value, n: usize| -> Vec<f64> {
        let v = v.as_array().unwrap();
        let of = |x: &toml::Value| x.as_float().or(x.as_integer().map(|i| i as f64)).unwrap();
        v[v.len() - n..].iter().map(of).collect()
    };
    assert_eq!(
        (track("mill_wheel")["loop"].as_bool(), track("mill_door")["loop"].as_bool()),
        (Some(true), Some(false))
    );
    assert_eq!(track("mill_door")["secs"].as_integer(), Some(2));
    let turn = last(&track("mill_door")["turn"], 5);
    assert!((turn[2].abs() - 0.7071).abs() < 1e-3 && (turn[4].abs() - 0.7071).abs() < 1e-3, "{turn:?}");
    let way = |n: &str| last(&track(n)["pos"], 4);
    // Skald schaut nach −z, und der Pfosten fährt in der Datei nach +z
    let post = t["track"].as_array().unwrap().iter().find(|t| t["clip"].as_str() == Some("drive")).unwrap();
    let post = last(&post["pos"], 4);
    assert!((post[3] + 6.0).abs() < 1e-3, "{post:?}");
    assert_eq!(way("mill_handle").len(), 4, "the handle travels with its door");

    let flight: toml::Table = read("cutscenes/mill_eye.toml").parse().unwrap();
    let keys = flight["shot"][0]["key"].as_array().unwrap().clone();
    let end = last(&keys[keys.len() - 1]["pos"], 3);
    assert!((end[2] + 5.0).abs() < 1e-3, "{end:?}");
    assert!(read("scripts/plaza.luau").contains("story.play(\"mill_eye\")"));
    std::fs::remove_dir_all(&*root).ok();
}
