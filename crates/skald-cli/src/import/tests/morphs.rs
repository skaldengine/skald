//! Formziele kommen mit Namen, in Skald-Lage und mit Normalen an.
use super::*;

/// Ein Quadrat an einem Knochen. Ziel 0 hat Normalen, Ziel 1 nicht. Größe 2 am Knoten.
fn face(skin: bool) -> Vec<u8> {
    let mut g = Glb::default();
    let mut p = quad(&mut g, true);
    let up = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1, 0.0, 0.0, 0.0, 0.0];
    let turn = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, -0.5, 0.0, 0.0, 0.0];
    let bend = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
    p["targets"] = json!([
        {"POSITION": g.floats("VEC3", 3, &up), "NORMAL": g.floats("VEC3", 3, &turn)},
        {"POSITION": g.floats("VEC3", 3, &bend)},
    ]);
    if skin {
        p["attributes"]["JOINTS_0"] = g.bytes("VEC4", 4, &[0; 16]).into();
        p["attributes"]["WEIGHTS_0"] = g.floats("VEC4", 4, &[1.0, 0.0, 0.0, 0.0].repeat(4)).into();
    }
    let node = if skin { json!({"mesh": 0, "skin": 0}) } else { json!({"mesh": 0}) };
    let mut j = json!({
        "materials": [{}],
        "meshes": [{"primitives": [p], "extras": {"targetNames": ["mouthSmileLeft"]}}],
        "nodes": [node, {"name": "root", "scale": [2, 2, 2]}],
        "scenes": [{"nodes": [0, 1]}],
    });
    if skin {
        j["skins"] = json!([{"joints": [1]}]);
    }
    g.build(j)
}

#[test]
fn morph_targets_arrive_in_place() {
    let i = load(&face(true), &opts()).unwrap();
    let m = &i.mesh.morphs;
    m.check(i.mesh.vertices.len()).unwrap();
    assert_eq!(m.targets.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["mouthSmileLeft", "morph1"]);
    // Nur die eine Ecke bewegt sich, in doppelter Größe. Die halbe Drehung um y dreht auch die Normale
    let t = &m.targets[0];
    assert_eq!(t.slots.len(), 1);
    assert!(near(t.pos[0].into(), Vec3::Y * 0.2), "{:?}", t.pos);
    assert!(near(t.normal[0].into(), Vec3::new(-0.5, 0.0, 0.5)), "{:?}", t.normal);
    // Ohne Normalen in der Datei entstehen sie aus der Form: die Fläche kippt um 45 Grad
    let t = &m.targets[1];
    assert_eq!(t.slots.len(), 4);
    let s = std::f32::consts::FRAC_1_SQRT_2;
    assert!(t.normal.iter().all(|n| near((*n).into(), Vec3::new(0.0, -s, 1.0 - s))), "{:?}", t.normal);
}

#[test]
fn a_thing_without_joints_can_still_change_its_shape() {
    let i = load(&face(false), &opts()).unwrap();
    assert!(i.puppet && i.mesh.morphs.targets.len() == 2);
    i.mesh.morphs.check(i.mesh.vertices.len()).unwrap();
    // So viel braucht `body = "body"` in characters/<name>.toml
    skald_core::anim::Rig::creature(&i.mesh.bones, "body", &[]).unwrap();
    assert!(i.mesh.skin.iter().all(|s| s.joints[0] == 0 && s.weights == [255, 0, 0, 0]));
    let i = load(&face(false), &Opts { rigid: true, ..opts() }).unwrap();
    assert!(i.mesh.morphs.targets.is_empty() && i.notes.iter().any(|n| n.contains("--static")));
}
