use anyhow::{Context, Result};
use glam::Vec3;
use skald_asset::{Mesh, RawMesh};
use std::path::{Path, PathBuf};

const ERRORS: [f32; 8] = [0.0, 0.005, 0.01, 0.02, 0.04, 0.08, 0.16, 0.32];

fn models(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for f in std::fs::read_dir(dir).with_context(|| dir.display().to_string())? {
        let p = f?.path();
        if p.is_dir() {
            models(&p, out)?;
        } else if p.extension().is_some_and(|e| e == "skraw") {
            out.push(p);
        }
    }
    Ok(())
}

fn areas(m: &Mesh) -> Vec<[f32; ERRORS.len()]> {
    let mut all = vec![[0.0; ERRORS.len()]; m.info.materials.len()];
    for c in &m.clusters {
        let corner = |w: u32, k: u32| {
            let i = m.cluster_verts[(c.vert_off + (w >> (8 * k) & 0xff)) as usize];
            Vec3::from(m.vertices[i as usize].pos)
        };
        let area: f32 = m.cluster_tris[c.tri_off as usize..][..(c.counts >> 8 & 0xff) as usize]
            .iter()
            .map(|w| [0, 1, 2].map(|k| corner(*w, k)))
            .map(|v| (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5)
            .sum();
        for (sum, e) in all[(c.counts >> 16) as usize].iter_mut().zip(ERRORS) {
            *sum += if c.lod_error <= e && c.parent_error > e { area } else { 0.0 };
        }
    }
    all
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let names = |k: usize| -> Vec<String> {
        a.get(k).map_or("", String::as_str).split(',').filter(|n| !n.is_empty()).map(String::from).collect()
    };
    let dir = a.get(1).context("Name the folder with the models, then the materials with cutout and those with fur")?;
    let (dir, cut, fur) = (Path::new(dir), names(2), names(3));
    let mut all = vec![];
    models(dir, &mut all)?;
    all.sort();
    println!("model\tmaterial\t{}", ERRORS.map(|e| e.to_string()).join("\t"));
    for f in all {
        let name = f.strip_prefix(dir)?.with_extension("").to_string_lossy().replace('\\', "/");
        let m = RawMesh::load(&f).and_then(|m| m.cook(&cut, &fur)).with_context(|| name.clone())?;
        for (material, area) in m.info.materials.iter().zip(areas(&m)) {
            println!("{name}\t{material}\t{}", area.map(|a| format!("{a:.4}")).join("\t"));
        }
    }
    Ok(())
}
