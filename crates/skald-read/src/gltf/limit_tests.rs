//! Dateien, die mehr behaupten, als sie sein können, oder an jeder einzelnen Stelle kaputt sind.
use super::tests::{doc, glb};
use super::*;
use serde_json::json;

fn says(j: Value, what: &str) {
    let e = format!("{:#}", doc(j, &[]).err().expect(what));
    assert!(e.contains(what), "{e}");
}
/// `n` Knoten, jeder hängt am vorigen
fn chain(n: usize) -> Value {
    let nodes: Vec<Value> = (1..=n).map(|i| if i < n { json!({"children": [i]}) } else { json!({}) }).collect();
    json!({"asset": {"version": "2.0"}, "scenes": [{"nodes": [0]}], "nodes": nodes})
}

#[test]
fn too_much_is_refused_in_one_sentence() {
    says(json!({"asset": {"version": "2.0"}, "nodes": vec![json!({}); 200_001]}), "200001 objects");
    says(json!({"asset": {"version": "2.0"}, "materials": vec![json!({}); 10_001]}), "10001 materials");
    let shapes = json!([{"primitives": [{"targets": vec![json!({}); 1025]}]}]);
    says(json!({"asset": {"version": "2.0"}, "meshes": shapes}), "1025 shapes");
    says(chain(1001), "hang below each other");
    assert_eq!(doc(chain(1000), &[]).unwrap().nodes().len(), 1000);
}
#[test]
fn names_cannot_carry_control_characters() {
    let long = "ä".repeat(500);
    let d = doc(
        json!({"asset": {"version": "2.0"}, "nodes": [{"name": "a\u{1b}[2Jb\nc"}, {"name": long}],
            "meshes": [{"extras": {"targetNames": ["x\ty", 3]}}], "materials": 7}),
        &[],
    )
    .unwrap();
    let n = d.nodes();
    assert_eq!((n[0].name.as_str(), n[1].name.chars().count()), ("a [2Jb c", 120));
    assert_eq!(d.j["meshes"][0]["extras"]["targetNames"][0], "x y");
}
#[test]
fn numbers_too_large_for_the_card_count_as_missing() {
    assert_eq!(floats(&json!([1e300, 2, 3]), [9.0; 3]), [9.0, 2.0, 3.0]);
    assert_eq!((float(&json!(-1e99), 0.5), float(&json!("x"), 0.5)), (0.5, 0.5));
}

/// Eine kleine Datei, in der von jeder Sorte etwas vorkommt
fn all() -> (Value, Vec<u8>) {
    let mut bin: Vec<u8> =
        [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0].iter().flat_map(|x| x.to_le_bytes()).collect();
    bin.extend([0u8, 1, 2, 0]);
    let j = json!({"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0], "name": "s"}],
        "buffers": [{"byteLength": 40}],
        "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": 36, "byteStride": 12},
            {"buffer": 0, "byteOffset": 36, "byteLength": 4}],
        "accessors": [
            {"bufferView": 0, "byteOffset": 0, "componentType": 5126, "count": 3, "type": "VEC3"},
            {"bufferView": 1, "componentType": 5121, "count": 3, "type": "SCALAR"},
            {"componentType": 5126, "count": 3, "type": "VEC3", "sparse": {"count": 1,
                "indices": {"bufferView": 1, "byteOffset": 1, "componentType": 5121},
                "values": {"bufferView": 0, "byteOffset": 12}}}],
        "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "indices": 1, "mode": 4,
            "targets": [{"POSITION": 2}]}]}],
        "images": [{"bufferView": 1, "name": "p"}], "textures": [{"source": 0}],
        "extensions": {"KHR_lights_punctual": {"lights": [{"type": "spot", "intensity": 3, "range": 4,
            "color": [1, 1, 1], "spot": {"innerConeAngle": 0.1, "outerConeAngle": 0.2}}]}},
        "nodes": [{"mesh": 0, "children": [1], "scale": [1, 1, 1], "rotation": [0, 0, 0, 1]},
            {"translation": [0, 1, 0], "extensions": {"KHR_lights_punctual": {"light": 0},
                "EXT_mesh_gpu_instancing": {"attributes": {"TRANSLATION": 0}}}}]});
    (j, bin)
}
/// Alles lesen, was es zu lesen gibt. Ob es gelingt, ist gleich
fn read_all(b: &[u8]) {
    let Ok(d) = Doc::parse(b, Path::new(".")) else { return };
    let nodes = d.nodes();
    d.lamps(&nodes);
    d.scenes();
    nodes.iter().for_each(|n| drop(d.instances(n.index)));
    (0..d.list("accessors").len()).for_each(|i| drop(d.read(i)));
    (0..d.list("textures").len()).for_each(|i| drop(d.image(i)));
}
/// Wege zu allen Werten einer Datei, auch zu Listen und Objekten
fn places(v: &Value, at: &str, out: &mut Vec<String>) {
    out.push(at.into());
    match v {
        Value::Object(o) => o.iter().for_each(|(k, v)| places(v, &format!("{at}/{k}"), out)),
        Value::Array(a) => a.iter().enumerate().for_each(|(k, v)| places(v, &format!("{at}/{k}"), out)),
        _ => {}
    }
}
#[test]
fn no_wrong_value_crashes_the_reader() {
    let (j, bin) = all();
    assert_eq!(doc(j.clone(), &bin).unwrap().read(2).unwrap().1[3..6], [1.0, 0.0, 0.0]);
    let mut at = vec![];
    places(&j, "", &mut at);
    for p in at.iter().filter(|p| !p.is_empty()) {
        for wrong in [json!(null), json!(-1), json!(1), json!(1.5), json!(1e12), json!(u64::MAX), json!([]), json!({})]
        {
            let mut j = j.clone();
            *j.pointer_mut(p).unwrap() = wrong;
            read_all(&glb(j, &bin));
        }
    }
}
#[test]
fn no_cut_or_flipped_byte_crashes_the_reader() {
    let (j, bin) = all();
    let b = glb(j, &bin);
    for i in 0..b.len() {
        read_all(&b[..i]);
        for flip in [0x80, 0xFF] {
            let mut b = b.clone();
            b[i] ^= flip;
            read_all(&b);
        }
    }
}
