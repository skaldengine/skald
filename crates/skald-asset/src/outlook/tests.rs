use super::*;

fn plain(color: [f32; 3], emissive: f32) -> Arc<Skin> {
    let swatch = Some(Arc::new(Swatch::plain([color[0], color[1], color[2], 1.0, 0.7, 0.0, 1.0])));
    let a = Layer { swatch, size: 1.0, uv: false, tint: [1.0; 3], rough: 1.0, metal: 1.0 };
    Arc::new(Skin { a, b: None, emissive: [emissive, emissive * 0.5, 0.0], glow_mask: 0.0 })
}
/// Würfel mit der Kante `size` als Rohnetz
fn cube(size: f32) -> RawMesh {
    let mut m = RawMesh { materials: vec!["wall".into()], ..Default::default() };
    for k in 0..6 {
        let mut n = Vec3::ZERO;
        n[k / 2] = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (u, first) = (n.yzx(), m.vertices.len() as u32);
        let v = n.cross(u);
        for (a, b) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
            m.vertices.push(Vertex {
                pos: ((n * 0.5 + u * a + v * b) * size).into(),
                normal: pack_normal(n),
                color: [255, 255, 128, 0],
                ..Default::default()
            });
        }
        m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        m.tri_material.extend([0, 0]);
    }
    m
}
/// Seine Dreiecke an einem Ort
pub(super) fn block(at: Vec3, size: f32, thing: u32) -> Vec<Tri> {
    let t = Thing {
        model: 0,
        at: Mat4::from_translation(at),
        looks: vec![Look::Bake(plain([0.5; 3], 0.0))],
        tint: [1.0; 3],
        glow: 1.0,
    };
    let mut all = gather(&[cube(size)], &[vec![false]], &[t], 0.01).unwrap().0;
    all.iter_mut().for_each(|t| t.thing = thing);
    all
}
use glam::Vec3Swizzles;

#[test]
fn a_hamlet_becomes_one_mesh_with_its_own_colours() {
    let at =
        |x: f32, size: f32| Mat4::from_scale_rotation_translation(Vec3::splat(size), Default::default(), Vec3::X * x);
    let thing = |at, look| Thing { model: 0, at, looks: vec![look], tint: [1.0; 3], glow: 1.0 };
    let (red, blue) = (plain([0.8, 0.1, 0.1], 0.0), plain([0.1, 0.1, 0.8], 4.0));
    let all = [
        thing(at(0.0, 8.0), Look::Bake(red.clone())),
        // Steckt ganz im ersten
        thing(at(0.0, 3.0), Look::Bake(blue.clone())),
        thing(at(30.0, 6.0), Look::Bake(blue)),
        thing(at(60.0, 5.0), Look::Keep("leaf".into())),
        // Viel zu klein, um von weitem zu zählen
        thing(at(45.0, 0.02), Look::Bake(red)),
        thing(at(80.0, 9.0), Look::Gone),
    ];
    let fine = Fine { error: 0.1, triangles: 5000, texel: 0.2, edge: 512 };
    let o = outlook("far", &[cube(1.0)], &[vec![false]], &all, &fine).unwrap();
    assert_eq!(o.mesh.materials, ["leaf", "far"]);
    let of = |m: u32| o.mesh.tri_material.iter().filter(|t| **t == m).count();
    // Zwei Würfel ohne Boden, und einer, den niemand bemalt
    // Beim Verschweißen darf eine Kante ein Dreieck mehr brauchen
    assert!(of(0) == 12 && (20..=22).contains(&of(1)), "{} {}", of(0), of(1));
    assert_eq!(o.glow, [4.0, 2.0, 0.0]);
    let shine = |x: f32| o.mesh.vertices.iter().filter(|v| (v.pos[0] - x).abs() < 5.0).map(|v| v.color[2]).max();
    assert_eq!((shine(0.0), shine(30.0)), (Some(0), Some(255)));
    let uv = |v: &Vertex| v.uv.iter().all(|u| (0.0..=1.0).contains(u));
    assert!(o.mesh.vertices.iter().filter(|v| v.pos[0] < 40.0).all(uv));
    assert!(o.sets[0].size[0].is_power_of_two() && o.sets[0].size == o.sets[2].size);
    // Rot und Blau halten sich ungefähr die Waage, Grün fehlt
    let mean = o.sets[0].mean;
    assert!(mean[0] > mean[1] * 1.5 && mean[2] > mean[1] * 1.5, "{mean:?}");
    // Und es lässt sich aufbereiten wie jedes andere Modell
    let m = o.mesh.cook(&[], &[]).unwrap();
    assert_eq!(m.info.materials, ["leaf", "far"]);
}
#[test]
fn too_much_becomes_coarser_until_it_fits() {
    let look = Look::Bake(plain([0.5; 3], 0.0));
    let all: Vec<Thing> = (0..400)
        .map(|k| Thing {
            model: 0,
            at: Mat4::from_scale_rotation_translation(
                Vec3::splat(0.3 + (k % 20) as f32 * 0.2),
                Default::default(),
                Vec3::new((k % 20) as f32 * 8.0, 0.0, (k / 20) as f32 * 8.0),
            ),
            looks: vec![look.clone()],
            tint: [1.0; 3],
            glow: 1.0,
        })
        .collect();
    let fine = Fine { error: 0.05, triangles: 2000, texel: 0.05, edge: 256 };
    let o = outlook("far", &[cube(1.0)], &[vec![false]], &all, &fine).unwrap();
    assert!(o.mesh.tri_material.len() <= 2000 && o.error > 0.05);
    assert!(o.sets[0].size[0] <= 256);
}
