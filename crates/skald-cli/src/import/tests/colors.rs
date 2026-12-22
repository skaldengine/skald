//! Streifen, Fächer, flache Normalen und Eckenfarben.
use super::*;
use crate::import::tones::palette;
use skald_asset::unpack_normal;

#[test]
fn strips_fans_colors_and_flat_normals() {
    for mode in [5, 6] {
        let mut g = Glb::default();
        let mut quad = QUAD;
        if mode == 5 {
            (6..9).for_each(|k| quad.swap(k, k + 3));
        }
        let pos = g.floats("VEC3", 3, &quad);
        let b = g.build(json!({
            "meshes": [{"primitives": [{"attributes": {"POSITION": pos}, "mode": mode}]}],
            "nodes": [{"mesh": 0}],
        }));
        let m = load(&b, &opts()).unwrap().mesh;
        assert_eq!(m.indices.len(), 6);
        assert!(m.vertices.iter().all(|v| near(unpack_normal(v.normal), Vec3::NEG_Z)));
    }
    let colors = |c: &[f32], masks: bool| {
        let mut g = Glb::default();
        let mut p = quad(&mut g, false);
        p["attributes"]["COLOR_0"] = g.floats("VEC4", 4, c).into();
        load(
            &g.build(json!({"materials": [{}], "meshes": [{"primitives": [p]}], "nodes": [{"mesh": 0}]})),
            &Opts { masks, ..opts() },
        )
        .unwrap()
    };
    let grey = colors(
        &[[1.0, 1.0, 1.0, 1.0], [0.5, 0.5, 0.5, 1.0], [1.0, 1.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0]].concat(),
        false,
    );
    assert_eq!((grey.materials.len(), grey.mesh.vertices[1].color), (1, [128, 0, 128, 0]));
    let red = colors(&[[1.0, 0.0, 0.0, 1.0]; 4].concat(), false);
    assert!(red.materials.len() == 1 && red.materials[0].1.contains("tint = [1, 0, 0]"), "{}", red.materials[0].1);
    let mask = colors(&[[1.0, 0.0, 0.2, 0.4]; 4].concat(), true);
    assert_eq!((mask.materials.len(), mask.mesh.vertices[0].color), (1, [255, 0, 51, 102]));
    let many: Vec<Vec3> =
        (0..500).map(|k| Vec3::new(k as f32 / 500.0, (k % 7) as f32 / 7.0, (k % 3) as f32 / 3.0)).collect();
    let (c, w) = palette(&many);
    assert!(c.len() <= 16 && w.len() == 500 && w.iter().all(|k| *k < c.len()));
}
