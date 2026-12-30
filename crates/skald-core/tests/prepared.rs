mod support;

use skald_asset::{RawMesh, Vertex, pack_normal};
use std::fs;
use support::game;

fn squares(count: usize, step: f32) -> RawMesh {
    let mut m = RawMesh { materials: vec!["stone".into()], ..Default::default() };
    for k in 0..count {
        let (x, z, i) = ((k % 20) as f32 * step, (k / 20) as f32 * step, m.vertices.len() as u32);
        for (x, z) in [(x, z), (x, z + 1.0), (x + 1.0, z + 1.0), (x + 1.0, z)] {
            m.vertices.push(Vertex { pos: [x, 0.0, z], normal: pack_normal(glam::Vec3::Y), ..Default::default() });
        }
        m.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
        m.tri_material.extend([0; 2]);
    }
    m
}

#[test]
fn after_the_update_only_plants_are_prepared_again() {
    let a = game("prepared", &[("scenes/s.toml", ""), ("scripts/s.luau", "")]);
    for (name, mesh, again) in [("floor", squares(300, 1.0), false), ("leaves", squares(300, 1.5), true)] {
        let (raw, out) = a.cook.mesh_files(name);
        fs::create_dir_all(raw.parent().unwrap()).unwrap();
        mesh.save(&raw).unwrap();
        a.cook.mesh(name).unwrap();
        let (key, made) = (out.with_extension("key"), || fs::metadata(&out).unwrap().modified().unwrap());
        let (now, first) = (fs::read_to_string(&key).unwrap(), made());
        assert!(now.ends_with("-fill-leaves"), "{now}");
        fs::write(&key, now.replace("-fill-leaves", "-fill-facing")).unwrap();
        a.cook.mesh(name).unwrap();
        assert_eq!((fs::read_to_string(&key).unwrap(), made() != first), (now, again), "{name}");
        let second = made();
        a.cook.mesh(name).unwrap();
        assert_eq!(made(), second, "{name} is ready now");
    }
}
