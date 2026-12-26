use super::*;
use crate::import::run;
use skald_core::{assets::Folder, files::Workspace, scene::SceneDesc};
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_8};

fn yard() -> Vec<u8> {
    let mut g = Glb::default();
    let (post, sign) = (quad(&mut g, false), quad(&mut g, false));
    let of = |k: usize| json!({"KHR_lights_punctual": {"light": k}});
    let turn = [0.0, FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2];
    let down = [-FRAC_PI_8.sin(), 0.0, 0.0, FRAC_PI_8.cos()];
    g.build(json!({"meshes": [{"primitives": [post]}, {"primitives": [sign]}], "materials": [{}],
        "extensions": {"KHR_lights_punctual": {"lights": [
            {"type": "point", "intensity": 50}, {"type": "directional", "intensity": 5}]}},
        "cameras": [{"type": "perspective", "perspective": {"yfov": 0.5}}],
        "nodes": [
            {"name": "Post", "mesh": 0, "translation": [1, 0, 2]},
            {"name": "Post.001", "mesh": 0, "translation": [4, 0, 0], "rotation": turn, "scale": [2, 2, 2]},
            {"name": "Post.002", "mesh": 0, "translation": [0, 0, 5], "scale": [-1, 1, 1]},
            {"name": "Sign", "mesh": 1},
            {"name": "Lamp", "translation": [0, 3, 1], "extensions": of(0)},
            {"name": "Sun", "rotation": down, "extensions": of(1)},
            {"name": "Front", "translation": [0, 1, 4], "camera": 0}]}))
}
#[test]
fn a_file_becomes_a_scene() {
    let root = std::env::temp_dir().join(format!("skald-import-whole-{}", std::process::id()));
    let root = Workspace::flat(root);
    let game = root.game("probe");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("game.toml"), "title = \"Probe\"\nstart = \"plaza\"\n").unwrap();
    std::fs::write(root.join("yard.glb"), yard()).unwrap();
    let bring = || run(&root, "probe", &Opts { file: root.join("yard.glb"), scene: Some("plaza".into()), ..opts() });
    bring().unwrap();
    let load = || SceneDesc::load(&Folder::open(&root, "probe").unwrap(), "plaza").unwrap();
    let s = load();

    let p = &s.place[0];
    assert_eq!((s.place.len(), p.models.as_slice(), p.rows.len()), (1, &["yard_post".to_string()][..], 2));
    assert!(p.base.collider.is_some());
    assert!(near(p.rows[0].pos, Vec3::new(-1.0, 0.0, -2.0)) && near(p.rows[1].pos, Vec3::new(-4.0, 0.0, 0.0)));
    assert!((p.rows[1].rot[0] - 90.0).abs() < 0.01 && near(p.rows[1].scale, Vec3::splat(2.0)));
    let names: Vec<&str> = s.entity.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["yard_post_2", "yard_sign", "yard_lamp", "yard_front"]);
    let text = std::fs::read_to_string(game.join("scenes/plaza/yard.toml")).unwrap();
    assert!(text.contains("[[object]]") && !text.contains("[[entity]]") && !text.contains("[[light]]"), "{text}");
    for m in s.models() {
        assert!(game.join(format!("models/{m}.skraw")).exists(), "{m}");
    }
    let lamp = s.entity[2].light.as_ref().unwrap();
    assert!(lamp.power == Some(50.0) && near(s.entity[2].pos, Vec3::new(0.0, 3.0, -1.0)));
    assert_eq!(s.height.as_deref(), Some("none"));
    assert!((s.env.sun_angle - 270.0).abs() < 0.2 && (s.env.sun_height - 45.0).abs() < 0.2);
    assert!(near(s.camera.pos, Vec3::new(0.0, 1.0, -4.0)) && s.camera.target.z > -4.0);
    assert!(near(s.entity[3].pos, s.camera.pos) && (s.entity[3].rot[0].abs() - 180.0).abs() < 0.01);
    assert!(game.join("scripts/plaza.luau").exists());

    bring().unwrap();
    let file = game.join("scenes/plaza/yard.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("yard_sign\"\nmodel", "mine\"\nmodel")).unwrap();
    bring().unwrap();
    assert!(load().entity.iter().any(|e| e.name == "mine"));

    std::fs::remove_file(&file).unwrap();
    std::fs::write(game.join("scenes/plaza/more.toml"), "[[light]]\npos = [0, 2, 0]\n").unwrap();
    bring().unwrap();
    let s = load();
    assert_eq!((s.entity.len(), s.light.len()), (3, 2), "a scene of the old form stays one");
    std::fs::remove_dir_all(&*root).ok();
}
