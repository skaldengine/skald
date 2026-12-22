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
