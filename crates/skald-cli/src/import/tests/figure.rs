//! Eine Figur ohne Hals und Schlüsselbeine bekommt ein Skelett, mit dem die Engine arbeiten kann.
use super::*;
use glam::Mat4;

/// `stand`: Lage der ganzen Figur, ein Knoten über ihrem Skelett
fn human(stand: Option<Value>) -> Vec<u8> {
    // T-Haltung ohne Hals und Schlüsselbeine, Figur schaut nach +z, links ist +x
    let j: [(&str, i32, [f32; 3]); 16] = [
        ("Hips", -1, [0.0, 1.0, 0.0]),
        ("Spine", 0, [0.0, 0.1, 0.0]),
        ("Chest", 1, [0.0, 0.2, 0.0]),
        ("Head", 2, [0.0, 0.3, 0.0]),
        ("LeftArm", 2, [0.2, 0.1, 0.0]),
        ("LeftForeArm", 4, [0.3, 0.0, 0.0]),
        ("LeftHand", 5, [0.25, 0.0, 0.0]),
        ("RightArm", 2, [-0.2, 0.1, 0.0]),
        ("RightForeArm", 7, [-0.3, 0.0, 0.0]),
        ("RightHand", 8, [-0.25, 0.0, 0.0]),
        ("LeftUpLeg", 0, [0.1, -0.05, 0.0]),
        ("LeftLeg", 10, [0.0, -0.45, 0.0]),
        ("LeftFoot", 11, [0.0, -0.4, 0.0]),
        ("RightUpLeg", 0, [-0.1, -0.05, 0.0]),
        ("RightLeg", 13, [0.0, -0.45, 0.0]),
        ("RightFoot", 14, [0.0, -0.4, 0.0]),
    ];
    let mut at = [Vec3::ZERO; 16];
    let mut nodes = vec![];
    for (i, (n, p, t)) in j.iter().enumerate() {
        at[i] = Vec3::from(*t) + if *p >= 0 { at[*p as usize] } else { Vec3::ZERO };
        let kids: Vec<usize> = (0..16).filter(|k| j[*k].1 == i as i32).collect();
        nodes.push(json!({"name": n, "translation": t, "children": kids}));
    }
    nodes.push(json!({"mesh": 0, "skin": 0, "translation": [9, 9, 9]}));
    let mut g = Glb::default();
    // Ein Dreieck je Gelenk, in Gelenklage gebaut, und eines auf dem Boden
    let (mut pos, mut jn, mut wt) = (vec![], vec![], vec![]);
    for (i, p) in at.iter().enumerate() {
        for d in [Vec3::ZERO, Vec3::X * 0.05, Vec3::Y * 0.05] {
            pos.extend((*p + d - if i == 12 { Vec3::Y * p.y } else { Vec3::ZERO }).to_array());
            jn.extend([i as u8, 0, 0, 0]);
            wt.extend([1.0f32, 0.0, 0.0, 0.0]);
        }
    }
    let a = json!({
        "POSITION": g.floats("VEC3", 3, &pos),
        "JOINTS_0": g.bytes("VEC4", 4, &jn),
        "WEIGHTS_0": g.floats("VEC4", 4, &wt),
    });
    let inv: Vec<f32> = at.iter().flat_map(|p| Mat4::from_translation(-*p).to_cols_array()).collect();
    let inv = g.floats("MAT4", 16, &inv);
    let top = if stand.is_some() { 17 } else { 0 };
    nodes.extend(stand);
    g.build(json!({
        "scenes": [{"nodes": [top, 16]}],
        "nodes": nodes,
        "meshes": [{"primitives": [{"attributes": a}]}],
        "skins": [{"joints": (0..16).collect::<Vec<_>>(), "inverseBindMatrices": inv}],
    }))
}
#[test]
fn humans_get_a_working_rig() {
    let b = human(None);
    let i = load(&b, &opts()).unwrap();
    assert!(i.human);
    let rig = skald_core::anim::Rig::new(&i.mesh.bones).unwrap();
    let p = |n: &str| rig.bind[rig.bone(n).unwrap()];
    assert!(
        near(p("hand_l"), Vec3::new(-0.75, 1.4, 0.0)) && near(p("foot_r"), Vec3::new(0.1, 0.1, 0.0)),
        "{} {}",
        p("hand_l"),
        p("foot_r")
    );
    assert!(p("neck").y > p("chest").y && p("neck").y < p("head").y && p("clav_l").x < 0.0);
    // Ecken hängen am richtigen Knochen, auch nach dem Umsortieren
    for (k, v) in i.mesh.vertices.iter().enumerate().filter(|(k, _)| k / 3 != 12) {
        let s = i.mesh.skin[k];
        assert!(
            s.weights == [255, 0, 0, 0] && rig.bind[s.joints[0] as usize].distance(v.pos.into()) < 0.06,
            "vertex {k}"
        );
    }
    let s = load(&b, &Opts { rigid: true, ..opts() }).unwrap().mesh;
    assert!(s.bones.is_empty() && s.skin.is_empty() && s.vertices.len() == 48);
}
#[test]
fn a_figure_stands_in_the_scene_where_it_was() {
    let half = 15f32.to_radians();
    let stand = json!({"name": "Anna", "children": [0], "translation": [5, 0.5, 3],
        "rotation": [0, half.sin(), 0, half.cos()]});
    let root = std::env::temp_dir().join(format!("skald-import-figure-{}", std::process::id()));
    let root = skald_core::files::Workspace::flat(root);
    let game = root.game("probe");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("game.toml"), "title = \"Probe\"\nstart = \"hall\"\n").unwrap();
    std::fs::write(root.join("house.glb"), human(Some(stand))).unwrap();
    let o = Opts { file: root.join("house.glb"), scene: Some("hall".into()), ..opts() };
    crate::import::run(&root, "probe", &o).unwrap();
    let folder = skald_core::assets::Folder::open(&root, "probe").unwrap();
    let s = skald_core::scene::SceneDesc::load(&folder, "hall").unwrap();
    let e = &s.entity[0];
    assert_eq!((s.entity.len(), e.name.as_str(), e.character.as_deref()), (1, "house_anna", Some("house_anna")));
    // glTF schaut nach +z, Skald nach −z: Der Ort dreht sich um, der Blick zur Seite bleibt
    assert!(near(e.pos, Vec3::new(-5.0, 0.5, -3.0)) && (e.rot[0] - 30.0).abs() < 0.05, "{} {:?}", e.pos, e.rot);
    assert!(game.join("characters/house_anna.toml").exists() && game.join("models/house_anna.skraw").exists());
    std::fs::remove_dir_all(&*root).ok();
}
