use super::*;

/// Eine Figur mit unebener Haut, auf Wunsch mit so vielen losen Haaren
fn figure(hairs: u32) -> RawMesh {
    let mut m = bumpy(260);
    m.materials.push("hair".into());
    for k in 0..hairs {
        let (u, v) = ((k % 250) as f32 / 25.0, (k / 250) as f32 / 25.0);
        let n = m.vertices.len() as u32;
        for p in [[u, 0.3, v], [u + 0.002, 0.3, v], [u, 0.5, v + 0.05], [u + 0.002, 0.5, v + 0.05]] {
            m.vertices.push(Vertex { pos: p, normal: pack_normal(Vec3::Y), color: [255; 4], ..Default::default() });
        }
        m.indices.extend([n, n + 1, n + 2, n + 1, n + 3, n + 2]);
        m.tri_material.extend([2; 2]);
    }
    m.skin = vec![Skin { joints: [0; 4], weights: [255, 0, 0, 0] }; m.vertices.len()];
    m
}

/// Haare haben für Strahlen ein eigenes Kontingent: Die Haut darunter bleibt so fein wie ohne sie
#[test]
fn hair_leaves_the_skin_its_triangles() {
    let bald = figure(0).cook(&[], &[]).unwrap();
    let hairy = figure(60_000).cook(&[], &[]).unwrap();
    let (a, b) = (bald.info.rt_error, hairy.info.rt_error);
    assert!(b <= a * 1.5 + 1e-4, "the skin is off by {b} m with hair, by {a} m without");
    let near = &hairy.rt_materials[..hairy.info.rt_far as usize];
    assert!(near.contains(&2), "rays do not see the hair");
    assert!(near.len() < 100_000, "{} triangles are too many to move every frame", near.len());
}
