//! Prüft Szenen, Abzüge, Lampen und verborgene Knoten.
use super::{tests::doc, *};
use glam::Vec3;
use serde_json::json;

#[test]
fn another_scene_can_be_chosen() {
    let mut d = doc(
        json!({"asset": {"version": "2.0"}, "scene": 1, "scenes": [{"nodes": [0]}, {"name": "inside", "nodes": [1]}],
            "nodes": [{"name": "a"}, {"name": "b"}]}),
        &[],
    )
    .unwrap();
    assert_eq!(d.scenes(), ["scene_0", "inside"]);
    assert_eq!(d.nodes()[0].name, "b");
    d.choose("scene_0").unwrap();
    assert_eq!(d.nodes()[0].name, "a");
    assert!(d.choose("roof").unwrap_err().to_string().contains("inside"));
}
#[test]
fn hidden_nodes_hide_their_children() {
    let dark = json!({"KHR_node_visibility": {"visible": false}});
    let d = doc(
        json!({"asset": {"version": "2.0"}, "nodes": [
            {"mesh": 0, "children": [1], "extensions": dark}, {"mesh": 0}, {"mesh": 0}]}),
        &[],
    )
    .unwrap();
    assert_eq!(d.nodes().iter().map(|n| n.mesh).collect::<Vec<_>>(), [None, None, Some(0)]);
}
#[test]
fn instances_have_places() {
    let bin: Vec<u8> = [0f32, 0.0, 0.0, 4.0, 5.0, 6.0].iter().flat_map(|x| x.to_le_bytes()).collect();
    let many = |attributes: Value| json!({"extensions": {"EXT_mesh_gpu_instancing": {"attributes": attributes}}});
    let field = |count: usize| json!({"bufferView": 0, "componentType": 5126, "count": count, "type": "VEC3"});
    let d = doc(
        json!({"asset": {"version": "2.0"}, "buffers": [{"byteLength": 24}],
            "extensionsRequired": ["EXT_mesh_gpu_instancing"],
            "bufferViews": [{"buffer": 0, "byteLength": 24}],
            "accessors": [field(2), field(1)],
            "nodes": [many(json!({"TRANSLATION": 0})), many(json!({"TRANSLATION": 0, "SCALE": 1})),
                many(json!({"TRANSLATION": 7})), {}]}),
        &bin,
    )
    .unwrap();
    let at: Vec<Vec3> = d.instances(0).unwrap().unwrap().iter().map(place).collect();
    assert_eq!(at, [Vec3::ZERO, Vec3::new(4.0, 5.0, 6.0)]);
    assert!(d.instances(1).unwrap_err().to_string().contains("different counts"));
    assert!(d.instances(2).is_err() && d.instances(3).unwrap().is_none());
}
#[test]
fn cameras_have_place_and_direction() {
    let h = std::f32::consts::FRAC_1_SQRT_2;
    let d = doc(
        json!({"asset": {"version": "2.0"},
            "cameras": [{"type": "perspective", "perspective": {"yfov": 0.5235988}}, {"type": "orthographic"}],
            "nodes": [{"name": "Front", "camera": 0, "translation": [1, 2, 3], "rotation": [0, h, 0, h]},
                {"camera": 1}, {"camera": 9}]}),
        &[],
    )
    .unwrap();
    let c = d.cameras(&d.nodes());
    assert_eq!((c.len(), c[0].name.as_str(), c[0].pos), (1, "Front", Vec3::new(1.0, 2.0, 3.0)));
    assert!(c[0].dir.distance(Vec3::NEG_X) < 1e-5 && (c[0].fov - 30.0).abs() < 1e-3);
}
#[test]
fn lamps_have_place_direction_and_strength() {
    let of = |k: usize| json!({"KHR_lights_punctual": {"light": k}});
    let d = doc(
        json!({"asset": {"version": "2.0"},
            "extensions": {"KHR_lights_punctual": {"lights": [
                {"type": "spot", "intensity": 200, "color": [1, 0.5, 0], "range": 9,
                 "spot": {"outerConeAngle": 0.5235988}},
                {"type": "area"}]}},
            "nodes": [{"name": "Bulb", "translation": [1, 2, 3], "extensions": of(0)},
                {"extensions": of(1)}, {"extensions": of(7)}]}),
        &[],
    )
    .unwrap();
    let l = d.lamps(&d.nodes());
    assert_eq!(l.len(), 1, "unknown kinds and lamps that do not exist are left out");
    assert_eq!((l[0].name.as_str(), l[0].pos, l[0].dir), ("Bulb", Vec3::new(1.0, 2.0, 3.0), Vec3::NEG_Z));
    assert_eq!((l[0].power, l[0].range), (200.0, Some(9.0)));
    let Shape::Spot([inner, outer]) = l[0].shape else { panic!("{:?}", l[0].shape) };
    assert!(inner == 0.0 && (outer - 30.0).abs() < 1e-3);
}
