//! Ein vollständiger Materialsatz aus einzelnen Bildern: laden, prüfen, zusammenlegen, verkleinern.
use super::{Format, Plane, Texture, pack};
use anyhow::{Result, bail, ensure};
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use std::path::Path;

/// [Farbe+Höhe, Normale, ORM+Maske].
pub fn cook_set(dir: &Path, name: &str) -> Result<[Texture; 3]> {
    let f = |k: &str| dir.join(format!("{name}_{k}.png"));
    let mut base = Plane::load(&f("base"), true)?;
    let norm = Plane::load(&f("norm"), false)?;
    let mut orm = Plane::load(&f("orm"), false)?;
    let height = Plane::load(&f("height"), false)?;
    if !base.w.is_power_of_two() || !base.h.is_power_of_two() {
        bail!("{name}: the edge length must be a power of two, it is {}×{}", base.w, base.h);
    }
    let same_size = |k: &str, p: &Plane| -> Result<()> {
        ensure!((p.w, p.h) == (base.w, base.h), "{name}: {k} is {}×{}, the colour is {}×{}", p.w, p.h, base.w, base.h);
        Ok(())
    };
    for (k, p) in [("norm", &norm), ("orm", &orm), ("height", &height)] {
        same_size(k, p)?;
    }
    // Ausgeschnittenes (Blätter) trägt dort, wo sonst die Höhe steht, seine Deckkraft
    let cut = f("alpha").exists();
    let height = if cut { Plane::load(&f("alpha"), false)? } else { height };
    same_size("alpha", &height)?;
    base.px.par_iter_mut().zip(&height.px).for_each(|(b, h)| b[3] = h[0]);
    if f("mask").exists() {
        let m = Plane::load(&f("mask"), false)?;
        orm.px.par_iter_mut().zip(&m.px).for_each(|(o, m)| o[3] = m[0]);
    }
    let (mean_base, mean_orm) = (base.mean(), orm.mean());

    let vectors = to_vectors(&norm).chain();
    let mut orms = orm.chain();
    orms.iter_mut().zip(&vectors).for_each(|(o, v)| roughen(o, v));
    let normals: Vec<Plane> = vectors.iter().map(to_colors).collect();
    let mut bases = base.chain();
    if cut {
        keep_cover(&mut bases);
    }
    Ok([
        pack(&bases, Format::Bc7Srgb, mean_base),
        pack(&normals, Format::Bc5, [0.5, 0.5, 1.0, 0.0]),
        pack(&orms, Format::Bc7, mean_orm),
    ])
}

/// Normalen als Vektoren, damit man sie mitteln kann
fn to_vectors(norm: &Plane) -> Plane {
    norm.map(|p| {
        let e = Vec2::new(p[0], p[1]) * 2.0 - 1.0;
        let z = (1.0 - e.length_squared()).max(0.0).sqrt();
        [e.x, e.y, z, 0.0]
    })
}
fn to_colors(vectors: &Plane) -> Plane {
    vectors.map(|n| {
        let m = Vec3::new(n[0], n[1], n[2]).normalize_or(Vec3::Z);
        [m.x * 0.5 + 0.5, m.y * 0.5 + 0.5, 0.0, 0.0]
    })
}

/// Die Streuung gemittelter Normalen wird in Rauheit umgerechnet, dadurch glitzern feine Strukturen in der Ferne nicht.
fn roughen(orm: &mut Plane, vectors: &Plane) {
    orm.px.par_iter_mut().zip(&vectors.px).for_each(|(o, n)| {
        let len = Vec3::new(n[0], n[1], n[2]).length().clamp(1e-3, 1.0);
        let kappa_inv = (1.0 - len * len) / (len * (3.0 - len * len));
        let a = o[1] * o[1];
        o[1] = (a * a + 2.0 * kappa_inv.min(0.3)).min(1.0).powf(0.25);
    });
}

/// Anteil der Bildpunkte, deren Deckkraft über der Grenze liegt
fn cover(p: &Plane, limit: f32) -> f32 {
    p.px.par_iter().filter(|c| c[3] > limit).count() as f32 / p.px.len() as f32
}

/// Kleinere Stufen verlieren sonst Fläche: Bäume würden mit der Entfernung kahl
fn keep_cover(mips: &mut [Plane]) {
    let full = cover(&mips[0], 0.5);
    for p in &mut mips[1..] {
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..10 {
            let mid = (lo + hi) * 0.5;
            if cover(p, mid) > full { lo = mid } else { hi = mid }
        }
        let k = 0.5 / hi.max(0.05);
        p.px.par_iter_mut().for_each(|c| c[3] = (c[3] * k).min(1.0));
    }
}
