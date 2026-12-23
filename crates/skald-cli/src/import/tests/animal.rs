//! Ein Vierbeiner mit den Knochennamen eines Menschen bekommt trotzdem vier Beine und schaut nach vorne.
use super::*;

#[test]
fn four_feet_on_the_ground_are_an_animal() {
    // Schaut wie in glTF üblich nach +z. Die Vorderbeine heißen wie Arme
    let mut j: Vec<(String, i32, [f32; 3])> = [
        ("Hips", -1, [0.0, 0.7, -0.4]),
        ("Spine", 0, [0.0, 0.0, 0.3]),
        ("Chest", 1, [0.0, 0.0, 0.3]),
        ("Neck", 2, [0.0, 0.15, 0.2]),
        ("Head", 3, [0.0, 0.12, 0.12]),
        ("Tail1", 0, [0.0, 0.0, -0.1]),
        ("Tail2", 5, [0.0, -0.1, -0.1]),
        ("Tail3", 6, [0.0, -0.1, -0.1]),
    ]
    .map(|(n, p, t)| (n.to_string(), p, t))
    .into();
    for (side, x) in [("Left", 0.1), ("Right", -0.1)] {
        for (up, names, z) in [(2, ["Arm", "ForeArm", "Hand"], 0.05), (0, ["UpLeg", "Leg", "Foot"], -0.05)] {
            let n = j.len() as i32;
            j.push((format!("{side}{}", names[0]), up, [x, -0.05, 0.0]));
            j.push((format!("{side}{}", names[1]), n, [0.0, -0.3, z]));
            j.push((format!("{side}{}", names[2]), n + 1, [0.0, -0.3, -z]));
        }
    }
    let mut at = vec![Vec3::ZERO; j.len()];
    let mut nodes = vec![];
    for (i, (n, p, t)) in j.iter().enumerate() {
        at[i] = Vec3::from(*t) + if *p >= 0 { at[*p as usize] } else { Vec3::ZERO };
        let kids: Vec<usize> = (0..j.len()).filter(|k| j[*k].1 == i as i32).collect();
        nodes.push(json!({"name": n, "translation": t, "children": kids}));
    }
    nodes.push(json!({"mesh": 0, "skin": 0}));
    let mut g = Glb::default();
    let (mut pos, mut jn, mut wt) = (vec![], vec![], vec![]);
    for (i, p) in at.iter().enumerate() {
        for d in [Vec3::ZERO, Vec3::X * 0.02, Vec3::Y * 0.02] {
            pos.extend((*p + d).to_array());
            jn.extend([i as u8, 0, 0, 0]);
            wt.extend([1.0f32, 0.0, 0.0, 0.0]);
        }
    }
    let a = json!({
        "POSITION": g.floats("VEC3", 3, &pos),
        "JOINTS_0": g.bytes("VEC4", 4, &jn),
        "WEIGHTS_0": g.floats("VEC4", 4, &wt),
    });
    let inv: Vec<f32> = at.iter().flat_map(|p| glam::Mat4::from_translation(-*p).to_cols_array()).collect();
    let inv = g.floats("MAT4", 16, &inv);
    let b = g.build(json!({
        "scenes": [{"nodes": [0, j.len()]}],
        "nodes": nodes,
        "meshes": [{"primitives": [{"attributes": a}]}],
        "skins": [{"joints": (0..j.len()).collect::<Vec<_>>(), "inverseBindMatrices": inv}],
    }));
    let i = load(&b, &opts()).unwrap();
    let beast = i.beast.expect("not seen as an animal");
    assert!(!i.human && beast.legs() == 4 && beast.turn == 180.0 && beast.kind == "dog", "{beast:?}");
    // Der Kopf liegt danach vorne, bei −z
    let head = i.mesh.bones.iter().position(|b| b.name == "head").unwrap();
    assert!(i.mesh.vertices[head * 3].pos[2] < -0.3);
    assert!(beast.roles().starts_with("4 legs"), "{}", beast.roles());
}
