//! Prüft, ob gröbere Detailstufen irgendwo Fläche verlieren: `cargo run --release --example lod -- modell.skraw [achse]`
use glam::Vec3;
use std::collections::BTreeMap;
fn main() -> anyhow::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let m = skald_asset::RawMesh::load(std::path::Path::new(&a[1]))?.cook(&[], &[])?;
    let ax: usize = a.get(2).map_or(2, |s| s.parse().unwrap());
    let area = |e: f32| {
        let mut r: BTreeMap<(u32, i32), f32> = BTreeMap::new();
        for c in m.clusters.iter().filter(|c| c.lod_error <= e && c.parent_error > e) {
            for t in 0..(c.counts >> 8 & 0xff) {
                let w = m.cluster_tris[(c.tri_off + t) as usize];
                let v = [0, 1, 2].map(|k| {
                    Vec3::from(m.vertices[m.cluster_verts[(c.vert_off + (w >> (8 * k) & 0xff)) as usize] as usize].pos)
                });
                *r.entry((c.counts >> 16, (v[0][ax] / 2.0).floor() as i32)).or_default() +=
                    (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5;
            }
        }
        r
    };
    let full = area(0.0);
    for e in [0.002f32, 0.005, 0.01, 0.02, 0.04, 0.08] {
        let now = area(e);
        println!("error {e}");
        for (k, v) in full.iter().filter(|(_, v)| **v > 0.5) {
            let n = now.get(k).copied().unwrap_or(0.0);
            if n < v * 0.6 {
                println!("  {} at {} m: {:.0} % of the area", m.info.materials[k.0 as usize], k.1 * 2, n / v * 100.0);
            }
        }
    }
    Ok(())
}
