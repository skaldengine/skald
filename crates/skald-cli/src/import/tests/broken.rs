//! Kaputte und bösartige Dateien: Es kommt ein Modell heraus oder ein Satz, nie ein Absturz.
use super::*;

/// Ein Quadrat mit Farben, Bild, Knochen und Formziel
fn all() -> (Value, Vec<u8>) {
    let mut g = Glb::default();
    let mut p = quad(&mut g, true);
    p["attributes"]["COLOR_0"] =
        g.floats("VEC3", 3, &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.5, 0.5, 0.0]).into();
    p["attributes"]["JOINTS_0"] = g.bytes("VEC4", 4, &[0; 16]).into();
    p["attributes"]["WEIGHTS_0"] = g.floats("VEC4", 4, &[1.0, 0.0, 0.0, 0.0].repeat(4)).into();
    p["targets"] = json!([{"POSITION": g.floats("VEC3", 3, &[0.1; 12])}]);
    let mut bind = [0.0; 16];
    (0..4).for_each(|k| bind[k * 5] = 1.0);
    let bind = g.floats("MAT4", 16, &bind);
    g.image([90, 80, 70]);
    let b = g.build(json!({
        "materials": [{"name": "m", "alphaMode": "MASK", "alphaCutoff": 0.4, "emissiveFactor": [1, 0, 0],
            "normalTexture": {"index": 0, "extensions": {"KHR_texture_transform": {"rotation": 0, "scale": [2, 2]}}},
            "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 1], "roughnessFactor": 0.5}}],
        "meshes": [{"primitives": [p], "extras": {"targetNames": ["t"]}}],
        "skins": [{"joints": [1], "inverseBindMatrices": bind}],
        "nodes": [{"mesh": 0, "skin": 0}, {"name": "root", "scale": [2, 2, 2], "children": [2]}, {"name": "tip"}],
        "scenes": [{"nodes": [0, 1]}],
    }));
    // Kopf 12, dann Länge und Art vor jedem Block
    let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    (serde_json::from_slice(&b[20..20 + n]).unwrap(), b[28 + n..].to_vec())
}
fn pack(j: &Value, bin: &[u8]) -> Vec<u8> {
    let mut j = serde_json::to_vec(j).unwrap();
    j.resize(j.len().next_multiple_of(4), b' ');
    let mut b = b"glTF\x02\0\0\0\0\0\0\0".to_vec();
    for (k, d) in [(0x4E4F_534Au32, &j[..]), (0x004E_4942, bin)] {
        b.extend((d.len() as u32).to_le_bytes());
        b.extend(k.to_le_bytes());
        b.extend(d);
    }
    b
}
/// Was herauskommt, muss das Spiel lesen können
fn try_it(b: &[u8], what: &str) {
    for o in [opts(), Opts { rigid: true, ..opts() }, Opts { masks: true, ..opts() }] {
        let Ok(i) = load(b, &o) else { continue };
        let n = i.mesh.vertices.len() as u32;
        assert!(i.mesh.indices.iter().all(|i| *i < n), "{what}");
        assert!(i.mesh.vertices.iter().all(|v| v.pos.iter().chain(&v.uv).all(|x| x.is_finite())), "{what}");
        assert!(i.mesh.bones.iter().all(|b| b.pos.is_finite()), "{what}");
    }
}
fn leaves(v: &Value, at: &str, out: &mut Vec<String>) {
    match v {
        Value::Object(o) => o.iter().for_each(|(k, v)| leaves(v, &format!("{at}/{k}"), out)),
        Value::Array(a) => a.iter().enumerate().for_each(|(k, v)| leaves(v, &format!("{at}/{k}"), out)),
        _ => out.push(at.into()),
    }
}

#[test]
fn no_wrong_number_crashes_the_import() {
    let (j, bin) = all();
    assert!(load(&pack(&j, &bin), &opts()).is_ok());
    let mut at = vec![];
    leaves(&j, "", &mut at);
    for p in &at {
        for wrong in [json!(null), json!(0), json!(-1), json!(1.5), json!(1_000_000_000_000u64), json!(1e38), json!({})]
        {
            let mut j = j.clone();
            *j.pointer_mut(p).unwrap() = wrong.clone();
            try_it(&pack(&j, &bin), &format!("{p} = {wrong}"));
        }
    }
}
#[test]
fn no_wrong_data_crashes_the_import() {
    let (j, bin) = all();
    for at in (0..bin.len() / 4 * 4).step_by(4) {
        for wrong in [f32::NAN.to_bits(), f32::INFINITY.to_bits(), 1e30f32.to_bits(), u32::MAX, 0] {
            let mut bin = bin.clone();
            bin[at..at + 4].copy_from_slice(&wrong.to_le_bytes());
            try_it(&pack(&j, &bin), &format!("byte {at} = {wrong:x}"));
        }
    }
}
#[test]
fn limits_are_named() {
    let says = |j: Value, bin: &[u8], what: &str| {
        let e = format!("{:#}", load(&pack(&j, bin), &opts()).map(|_| ()).unwrap_err());
        assert!(e.contains(what), "{e}");
    };
    let (j, bin) = all();
    let mut many = j.clone();
    many["nodes"].as_array_mut().unwrap().extend((0..300).map(|k| json!({"name": format!("b{k}")})));
    many["scenes"][0]["nodes"] = (0..303u32).filter(|k| *k != 2).collect();
    many["skins"][0] = json!({"joints": (1..303u32).collect::<Vec<_>>()});
    says(many, &bin, "302 bones are too many");
    let mut far = j;
    far["nodes"][1]["scale"] = json!([1e9, 1e9, 1e9]);
    says(far, &bin, "--scale");
}
