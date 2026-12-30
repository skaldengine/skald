use super::*;

fn sheet(m: &mut RawMesh, material: u32, a: Vec3, b: Vec3) {
    let first = m.vertices.len() as u32;
    let normal = pack_normal(a.cross(b).normalize());
    for (k, p) in [-a - b, a - b, a + b, b - a].iter().enumerate() {
        let uv = [(k == 1 || k == 2) as u8 as f32, (k > 1) as u8 as f32];
        m.vertices.push(Vertex { pos: (*p * 0.5).into(), normal, uv, color: [255; 4], ..Default::default() });
    }
    m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| i + first));
    m.tri_material.extend([material; 2]);
}
fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3)
}

#[test]
fn a_leaf_that_lies_covers_from_above_and_a_blade_from_the_side() {
    let mut m = RawMesh { materials: vec!["leaf".into(), "blade".into()], ..Default::default() };
    sheet(&mut m, 0, Vec3::X, Vec3::Z * 0.5);
    for k in 0..8 {
        let (z, x) = (k as f32 * std::f32::consts::PI / 8.0).sin_cos();
        sheet(&mut m, 1, Vec3::new(x, 0.0, z) * 0.1, Vec3::Y);
    }
    let info = m.cook(&[], &[]).unwrap().info;
    assert!(near(info.cover[0], [0.5, 0.0]), "{:?}", info.cover);
    assert!(near(info.cover[1], [0.0, 0.8 * std::f32::consts::FRAC_2_PI]), "{:?}", info.cover);
}
#[test]
fn many_sheets_in_one_place_cover_no_more_than_their_box() {
    let mut m = RawMesh { materials: vec!["mat".into()], ..Default::default() };
    for k in 0..6 {
        sheet(&mut m, 0, Vec3::X * (1.0 - k as f32 * 0.01), Vec3::Z);
    }
    let info = m.cook(&["mat".into()], &[]).unwrap().info;
    assert!(near(info.cover[0], [1.0, 0.0]), "{:?}", info.cover);
}
