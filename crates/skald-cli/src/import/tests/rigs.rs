use super::*;
use glam::Mat4;

pub type Bones = Vec<(String, i32, Vec3)>;
pub struct Slide {
    pub bone: &'static str,
    pub by: Vec3,
}

fn add(j: &mut Bones, name: String, up: &str, at: [f32; 3]) {
    let up = j.iter().position(|b| b.0 == up).map_or(-1, |p| p as i32);
    j.push((name, up, at.into()));
}
fn line(j: &mut Bones, all: &[(&str, &str, [f32; 3])]) {
    all.iter().for_each(|(n, up, at)| add(j, n.to_string(), up, *at));
}
fn sides(j: &mut Bones, all: &[(&str, &str, [f32; 3])]) {
    for (s, x) in [("l", 1.0), ("r", -1.0)] {
        for (n, up, at) in all {
            let own = format!("{up}_{s}");
            let up = if j.iter().any(|b| b.0 == own) { own } else { up.to_string() };
            add(j, format!("{n}_{s}"), &up, [at[0] * x, at[1], at[2]]);
        }
    }
}
pub fn dog(helpers: bool) -> Bones {
    let mut j = vec![];
    line(
        &mut j,
        &[
            ("root", "", [0.0; 3]),
            ("pelvis", "root", [0.0, 0.6, -0.35]),
            ("spine_01", "pelvis", [0.0, 0.62, -0.1]),
            ("spine_02", "spine_01", [0.0, 0.62, 0.15]),
            ("neck_01", "spine_02", [0.0, 0.7, 0.3]),
            ("head", "neck_01", [0.0, 0.85, 0.45]),
            ("tail_01", "pelvis", [0.0, 0.6, -0.45]),
            ("tail_02", "tail_01", [0.0, 0.5, -0.6]),
        ],
    );
    sides(
        &mut j,
        &[
            ("lip", "head", [0.04, 0.78, 0.6]),
            ("upperarm", "spine_02", [0.09, 0.5, 0.2]),
            ("forearm", "upperarm", [0.09, 0.35, 0.15]),
            ("hand", "forearm", [0.09, 0.12, 0.17]),
            ("fingers", "hand", [0.09, 0.03, 0.21]),
            ("thigh", "pelvis", [0.09, 0.55, -0.35]),
            ("shin", "thigh", [0.09, 0.35, -0.28]),
            ("foot", "shin", [0.09, 0.17, -0.42]),
            ("toes", "foot", [0.09, 0.03, -0.38]),
        ],
    );
    if helpers {
        sides(&mut j, &[("carpus", "forearm", [0.09, 0.1, 0.17]), ("elbow", "spine_02", [0.09, 0.12, 0.12])]);
    }
    j
}
pub fn person(coat: bool) -> Bones {
    let mut j = vec![];
    line(
        &mut j,
        &[
            ("pelvis", "", [0.0, 1.0, 0.0]),
            ("spine_01", "pelvis", [0.0, 1.15, 0.0]),
            ("spine_02", "spine_01", [0.0, 1.35, 0.0]),
            ("neck_01", "spine_02", [0.0, 1.5, 0.02]),
            ("head", "neck_01", [0.0, 1.65, 0.05]),
        ],
    );
    sides(
        &mut j,
        &[
            ("lip", "head", [0.03, 1.6, 0.12]),
            ("clavicle", "spine_02", [0.05, 1.45, 0.0]),
            ("upperarm", "clavicle", [0.2, 1.45, 0.0]),
            ("lowerarm", "upperarm", [0.47, 1.45, 0.0]),
            ("hand", "lowerarm", [0.72, 1.45, 0.0]),
            ("upperarm_twist_01", "upperarm", [0.33, 1.45, 0.0]),
            ("wrist_fix", "lowerarm", [0.71, 1.42, 0.0]),
            ("thigh", "pelvis", [0.1, 0.95, 0.0]),
            ("calf", "thigh", [0.1, 0.5, 0.0]),
            ("foot", "calf", [0.1, 0.08, 0.0]),
            ("ball", "foot", [0.1, 0.02, 0.12]),
            ("thigh_twist_01", "thigh", [0.1, 0.7, 0.0]),
            ("heel_fix", "calf", [0.1, 0.05, -0.05]),
            ("knee_fix", "pelvis", [0.1, 0.12, 0.05]),
        ],
    );
    if coat {
        sides(
            &mut j,
            &[
                ("coat_01", "pelvis", [0.12, 0.9, -0.12]),
                ("coat_02", "coat_01", [0.12, 0.6, -0.15]),
                ("coat_03", "coat_02", [0.12, 0.3, -0.18]),
            ],
        );
    }
    j
}
pub fn file(j: &Bones, slide: Option<Slide>) -> Vec<u8> {
    let mut g = Glb::default();
    let own = |i: usize| j[i].2 - if j[i].1 >= 0 { j[j[i].1 as usize].2 } else { Vec3::ZERO };
    let kids = |i: usize| (0..j.len()).filter(|k| j[*k].1 == i as i32).collect::<Vec<_>>();
    let node = |i: usize| json!({"name": j[i].0, "translation": own(i).to_array(), "children": kids(i)});
    let mut nodes: Vec<Value> = (0..j.len()).map(node).collect();
    nodes.push(json!({"mesh": 0, "skin": 0}));
    let (mut pos, mut jn, mut wt) = (vec![], vec![], vec![]);
    for (i, b) in j.iter().enumerate() {
        for d in [Vec3::ZERO, Vec3::X * 0.02, Vec3::Y * 0.02] {
            pos.extend((b.2 + d).to_array());
            jn.extend([i as u8, 0, 0, 0]);
            wt.extend([1.0f32, 0.0, 0.0, 0.0]);
        }
    }
    let a = json!({
        "POSITION": g.floats("VEC3", 3, &pos),
        "JOINTS_0": g.bytes("VEC4", 4, &jn),
        "WEIGHTS_0": g.floats("VEC4", 4, &wt),
    });
    let inv: Vec<f32> = j.iter().flat_map(|b| Mat4::from_translation(-b.2).to_cols_array()).collect();
    let inv = g.floats("MAT4", 16, &inv);
    let mut all = json!({
        "scenes": [{"nodes": [0, j.len()]}],
        "nodes": nodes,
        "meshes": [{"primitives": [{"attributes": a}]}],
        "skins": [{"joints": (0..j.len()).collect::<Vec<_>>(), "inverseBindMatrices": inv}],
    });
    if let Some(s) = slide {
        let find = |n: &str| j.iter().position(|b| b.0 == n).unwrap();
        let (neck, lip, half) = (find("neck_01"), find(s.bone), 10f32.to_radians());
        let t = g.floats("SCALAR", 1, &[0.0, 0.5, 1.0]);
        let still = [0.0, 0.0, 0.0, 1.0];
        let turn = [still, [half.sin(), 0.0, 0.0, half.cos()], still].concat();
        let way = [own(lip), own(lip) + s.by, own(lip)].map(|p| p.to_array()).concat();
        let (turn, way) = (g.floats("VEC4", 4, &turn), g.floats("VEC3", 3, &way));
        all["animations"] = json!([{
            "name": "snarl",
            "samplers": [{"input": t, "output": turn}, {"input": t, "output": way}],
            "channels": [
                {"sampler": 0, "target": {"node": neck, "path": "rotation"}},
                {"sampler": 1, "target": {"node": lip, "path": "translation"}},
            ],
        }]);
    }
    g.build(all)
}
