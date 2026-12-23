//! Durchsichtiges, Lack und die übrigen Materialerweiterungen: Es zählt, was am Ende in materials.toml steht.
use super::*;
use skald_render::MaterialDesc;

/// Material aus einer Datei mit einem Quadrat. `alpha`: Deckkraft des Farbbilds, von links nach rechts
fn made(m: Value, alpha: Option<fn(u32) -> u8>) -> (MaterialDesc, Import) {
    let mut g = Glb::default();
    let p = quad(&mut g, false);
    if let Some(a) = alpha {
        g.picture(|x| [90, 140, 60, a(x)]);
    }
    let b = g.build(json!({"meshes": [{"primitives": [p]}], "nodes": [{"mesh": 0}], "materials": [m]}));
    let i = load(&b, &opts()).unwrap();
    let d = toml::from_str(&i.materials[0].1).unwrap_or_else(|e| panic!("{e}\n{}", i.materials[0].1));
    (d, i)
}
fn leaf(mode: &str) -> Value {
    json!({"alphaMode": mode, "alphaCutoff": 0.25,
        "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0}})
}

#[test]
fn shapes_are_cut_out() {
    let half: fn(u32) -> u8 = |x| if x < 10 { 0 } else { 255 };
    let (d, i) = made(leaf("MASK"), Some(half));
    assert!(d.cutout && d.sss > 0.0 && d.veil.is_none());
    assert_eq!(i.sets[0].cut, Some(0.25));
    assert!(i.mesh.vertices.iter().any(|v| v.color[3] > 0), "leaves sway");
    // Viele Programme schreiben für Blätter BLEND
    let (d, i) = made(leaf("BLEND"), Some(half));
    assert!(d.cutout && i.sets[0].cut == Some(0.5));
    // Ein Drahtzaun ist aus Metall und hält still
    let mut fence = leaf("MASK");
    fence["pbrMetallicRoughness"]["metallicFactor"] = 1.into();
    let (d, i) = made(fence, Some(half));
    assert!(d.cutout && d.sss == 0.0 && i.mesh.vertices.iter().all(|v| v.color[3] == 0));
    // Nichts ist unter der Grenze
    let (d, _) = made(leaf("MASK"), Some(|_| 200));
    assert!(!d.cutout);
}
#[test]
fn blended_materials_become_glass_or_veils() {
    let pane = json!({"alphaMode": "BLEND", "doubleSided": true,
        "pbrMetallicRoughness": {"baseColorFactor": [0, 0, 0, 0.5], "roughnessFactor": 0.1, "metallicFactor": 0}});
    let (d, i) = made(pane, None);
    let g = d.glass.as_ref().unwrap();
    assert!(d.bare() && !d.two_sided && i.sets.is_empty(), "a pane needs no textures");
    assert_eq!((g.color, g.thin, g.rough), ([0.5; 3], 0.004, 0.1));
    let smoke = json!({"alphaMode": "BLEND",
        "pbrMetallicRoughness": {"baseColorFactor": [1, 0.5, 1, 0.3], "roughnessFactor": 1}});
    let (d, _) = made(smoke, None);
    assert_eq!((d.veil.unwrap().opacity, d.a.tint, d.a.set.as_str()), (0.3, [1.0, 0.5, 1.0], "plain_white"));
    let solid = json!({"alphaMode": "BLEND", "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 1]}});
    let (d, _) = made(solid, None);
    assert!(d.glass.is_none() && d.veil.is_none());
    let (d, i) = made(leaf("BLEND"), Some(|x| (x * 12) as u8));
    assert!(d.veil.is_some() && i.notes.iter().any(|n| n.contains("average")), "{:?}", i.notes);
}
#[test]
fn transmission_becomes_a_body_or_a_pane() {
    let e = json!({"KHR_materials_transmission": {"transmissionFactor": 1}, "KHR_materials_ior": {"ior": 1.33},
        "KHR_materials_volume": {"thicknessFactor": 0.1, "attenuationDistance": 0.05,
            "attenuationColor": [0.5, 1, 0]}});
    let (d, _) = made(json!({"pbrMetallicRoughness": {"roughnessFactor": 0}, "extensions": e}), None);
    let g = d.glass.unwrap();
    assert!(g.thin == 0.0 && g.depth == 0.1 && g.ior == 1.33 && g.rough == 0.0);
    assert!((g.color[0] - 0.25).abs() < 1e-3 && g.color[1] == 1.0 && g.color[2] < 1e-3, "{:?}", g.color);
    let e = json!({"KHR_materials_transmission": {"transmissionFactor": 0.6}, "KHR_materials_ior": {"ior": 0}});
    let (d, _) = made(json!({"extensions": e}), Some(|_| 255));
    let g = d.glass.unwrap();
    assert!(g.thin > 0.0 && g.ior < 4.0 && (g.haze - 0.4).abs() < 1e-3 && g.rough == 1.0);
}
#[test]
fn clear_coats_become_paint_and_sheen_becomes_cloth() {
    let coat = json!({"KHR_materials_clearcoat": {"clearcoatFactor": 1, "clearcoatRoughnessFactor": 0.1}});
    let car = json!({"pbrMetallicRoughness": {"baseColorFactor": [0.8, 0, 0, 1], "roughnessFactor": 0.4,
        "metallicFactor": 0.2}, "extensions": coat});
    let (d, _) = made(car, None);
    let p = d.paint.as_ref().unwrap();
    assert!(d.bare());
    assert_eq!((p.color, p.metal, p.rough, p.coat_rough, p.flakes), ([0.8, 0.0, 0.0], 0.2, 0.4, 0.1, 0.0));
    let (d, _) = made(json!({"extensions": {"KHR_materials_sheen": {"sheenColorFactor": [0.2, 0.2, 0.2]}}}), None);
    assert!(d.cloth);
    let (d, i) = made(json!({"extensions": {"KHR_materials_unlit": {}, "KHR_materials_iridescence": {}}}), None);
    assert_eq!((d.a.rough, d.a.metal), (1.0, 0.0));
    assert!(i.notes.iter().any(|n| n.contains("iridescence")) && i.notes.iter().any(|n| n.contains("unlit")));
}
