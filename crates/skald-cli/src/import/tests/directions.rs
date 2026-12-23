//! Vorne, Umlaufsinn und Tangenten stimmen mit der Engine überein, auch gespiegelt.
use super::*;
use skald_asset::unpack_normal;

#[test]
fn directions_match_the_engine() {
    for (tangent, mirror) in [(true, false), (false, false), (true, true), (false, true)] {
        let mut g = Glb::default();
        let p = quad(&mut g, tangent);
        let s: f32 = if mirror { -2.0 } else { 2.0 };
        let b = g.build(json!({
            "materials": [{}],
            "meshes": [{"primitives": [p]}],
            "nodes": [{"translation": [0, 1, 3], "children": [1]}, {"mesh": 0, "scale": [s, 2, 2]}],
            "scenes": [{"nodes": [0]}],
        }));
        let i = load(&b, &opts()).unwrap();
        let m = &i.mesh;
        for t in m.indices.chunks_exact(3) {
            let v = [0, 1, 2].map(|k| m.vertices[t[k] as usize]);
            let p = v.map(|v| Vec3::from(v.pos));
            // Vorderseite zeigt nach −z, Umlaufsinn und Normale sind sich einig
            assert!(near((p[1] - p[0]).cross(p[2] - p[0]).normalize(), Vec3::NEG_Z));
            assert!(p.iter().all(|p| (p.z + 3.0).abs() < 1e-5 && (1.0..=3.0).contains(&p.y)));
            for v in v {
                let (n, t) = (unpack_normal(v.normal), unpack_normal(v.tangent & !1));
                let b = n.cross(t) * if v.tangent & 1 == 1 { -1.0 } else { 1.0 };
                assert!(near(n, Vec3::NEG_Z) && near(t, Vec3::X * -s.signum()), "{n} {t}");
                // Zweite Richtung läuft mit dem Bild nach unten
                assert!(near(b, Vec3::NEG_Y), "{b}, tangent {tangent}, mirrored {mirror}");
            }
        }
    }
}
#[test]
fn tangents_turn_with_the_normal_map() {
    let mut g = Glb::default();
    let p = quad(&mut g, true);
    g.image([200, 100, 50]);
    g.image([128, 128, 255]);
    let turned =
        json!({"index": 1, "extensions": {"KHR_texture_transform": {"rotation": std::f32::consts::FRAC_PI_2}}});
    let b = g.build(json!({"meshes": [{"primitives": [p]}], "nodes": [{"mesh": 0}],
        "materials": [{"normalTexture": turned, "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}]}));
    let m = load(&b, &opts()).unwrap().mesh;
    for v in &m.vertices {
        let (n, t) = (unpack_normal(v.normal), unpack_normal(v.tangent & !1));
        let b = n.cross(t) * if v.tangent & 1 == 1 { -1.0 } else { 1.0 };
        // Rechts im gedrehten Bild ist am Netz oben, unten im Bild ist rechts
        assert!(near(t, Vec3::Y) && near(b, Vec3::NEG_X), "{t} {b}");
    }
}
#[test]
fn occlusion_on_its_own_uvs_reaches_the_corners() {
    let mut g = Glb::default();
    let mut p = quad(&mut g, false);
    p["attributes"]["TEXCOORD_1"] = g.floats("VEC2", 2, &UV).into();
    g.image([200, 100, 50]);
    g.picture(|x| if x < 10 { [0, 0, 0, 255] } else { [255; 4] });
    let b = g.build(json!({"meshes": [{"primitives": [p]}], "nodes": [{"mesh": 0}], "materials": [{
        "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}},
        "occlusionTexture": {"index": 1, "texCoord": 1, "strength": 0.6}}]}));
    let i = load(&b, &opts()).unwrap();
    assert_eq!(i.mesh.vertices.iter().map(|v| v.color[0]).collect::<Vec<_>>(), [102, 255, 255, 102]);
    assert!(i.sets[0].tex[3].is_none() && i.notes.iter().any(|n| n.contains("corners of the mesh")));
}
