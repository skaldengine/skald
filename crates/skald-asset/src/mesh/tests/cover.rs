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
    assert!(near(info.cover[0].hides, [0.5, 0.0]), "{:?}", info.cover);
    assert!(near(info.cover[1].hides, [0.0, 0.8 * std::f32::consts::FRAC_2_PI]), "{:?}", info.cover);
}
#[test]
fn many_sheets_in_one_place_cover_no_more_than_their_box() {
    let mut m = RawMesh { materials: vec!["mat".into()], ..Default::default() };
    for k in 0..6 {
        sheet(&mut m, 0, Vec3::X * (1.0 - k as f32 * 0.01), Vec3::Z);
    }
    let info = m.cook(&["mat".into()], &[]).unwrap().info;
    assert!(near(info.cover[0].hides, [1.0, 0.0]), "{:?}", info.cover);
}
#[test]
fn a_leaf_remembers_which_part_of_its_picture_it_shows() {
    let mut m = RawMesh { materials: vec!["leaf".into()], ..Default::default() };
    sheet(&mut m, 0, Vec3::X * 0.3, Vec3::Z * 0.1);
    sheet(&mut m, 0, Vec3::X * 0.1, Vec3::Y * 0.1);
    for (k, v) in m.vertices.iter_mut().enumerate() {
        v.uv = [v.uv[0] * 0.25 + 1.5, v.uv[1] * 0.25 + if k < 4 { 0.0 } else { 0.5 }];
        v.color = if k < 4 { [255, 0, 0, 0] } else { [51, 0, 255, 0] };
    }
    let one = m.clone().cook(&["leaf".into()], &[]).unwrap().info.cover.remove(0);
    let spots: Vec<_> = one.spots.iter().map(|s| s.map(|v| v as f32 / 65535.0)).collect();
    assert_eq!(spots.len(), 64);
    assert!(spots.iter().all(|s| (0.49..=0.76).contains(&s[0]) && (s[1] < 0.26 || (0.49..0.76).contains(&s[1]))));
    assert_eq!(spots.iter().filter(|s| s[1] > 0.4).count(), 16);
    let middle = spots.iter().map(|s| s[0]).sum::<f32>() / 64.0;
    assert!((middle - 0.625).abs() < 0.02, "{middle}");
    assert!((one.ao - 0.8).abs() < 1e-3 && (one.tone - 0.25).abs() < 1e-3, "{one:?}");
    m.vertices.iter_mut().for_each(|v| v.pos = v.pos.map(|x| x * 40.0));
    let large = m.cook(&["leaf".into()], &[]).unwrap().info.cover.remove(0);
    assert!(large.spots.is_empty() && large.hides[0] > 40.0);
}
