//! Ein vollständiger Materialsatz aus einzelnen Bildern: laden, prüfen, zusammenlegen, verkleinern.
use super::{Format, Plane, Texture, pack};
use crate::room::with_room;
use anyhow::{Result, bail, ensure};
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use std::path::{Path, PathBuf};

/// So viele Bytes je Bildpunkt braucht das Aufbereiten höchstens: zwei Karten mit ihren Stufen und das Packen
const NEEDS: u64 = 52;

/// [Farbe+Höhe, Normale, ORM+Maske].
///
/// Bei 4096 × 4096 belegt eine Karte beim Rechnen 270 MB. Deshalb liegen nie mehr als nötig zugleich im Speicher: erst
/// die Farbe, dann Normale und ORM, und jede geht, sobald sie gepackt ist.
pub fn cook_set(dir: &Path, name: &str) -> Result<[Texture; 3]> {
    let f = |k: &str| dir.join(format!("{name}_{k}.png"));
    let size = Plane::size(&f("base"))?;
    let [w, h] = size;
    if !w.is_power_of_two() || !h.is_power_of_two() {
        bail!("{name}: the edge length must be a power of two, it is {w}×{h}");
    }
    for k in ["norm", "orm", "height", "alpha", "mask"].into_iter().filter(|k| !EXTRA.contains(k) || f(k).exists()) {
        let s = Plane::size(&f(k))?;
        ensure!(s == size, "{name}: {k} is {}×{}, the colour is {w}×{h}", s[0], s[1]);
    }
    with_room(w as u64 * h as u64 * NEEDS, || cook(&f))
}
fn cook(f: &(impl Fn(&str) -> PathBuf + Sync)) -> Result<[Texture; 3]> {
    // Ausgeschnittenes (Blätter) trägt dort, wo sonst die Höhe steht, seine Deckkraft
    let cut = f("alpha").exists();
    let color = {
        let mut base = Plane::load(&f("base"), true)?;
        base.fill_alpha(&f(if cut { "alpha" } else { "height" }))?;
        let mean = base.mean();
        let mut all = base.chain();
        if cut {
            keep_cover(&mut all);
        }
        pack(all, Format::Bc7Srgb, mean)
    };
    let mut orm = Plane::load(&f("orm"), false)?;
    if f("mask").exists() {
        orm.fill_alpha(&f("mask"))?;
    }
    let mean = orm.mean();
    let mut norm = Plane::load(&f("norm"), false)?;
    norm.each(to_vector);
    let mut vectors = norm.chain();
    let mut orms = orm.chain();
    orms.iter_mut().zip(&vectors).for_each(|(o, v)| roughen(o, v));
    vectors.iter_mut().for_each(|v| v.each(to_color));
    let normal = pack(vectors, Format::Bc5, [0.5, 0.5, 1.0, 0.0]);
    Ok([color, normal, pack(orms, Format::Bc7, mean)])
}
/// Ein Satz aus schon fertigen Bildern: Farbe mit Höhe, dazu Verdeckung, Rauheit, Metall und Maske. Seine Fläche ist glatt
pub(crate) fn pack_set(color: Plane, orm: Plane) -> [Texture; 3] {
    let (w, h, means) = (color.w, color.h, [color.mean(), orm.mean()]);
    let flat = Plane { w, h, px: vec![[0.5, 0.5, 0.0, 0.0]; w * h] };
    [
        pack(color.chain(), Format::Bc7Srgb, means[0]),
        pack(flat.chain(), Format::Bc5, [0.5, 0.5, 1.0, 0.0]),
        pack(orm.chain(), Format::Bc7, means[1]),
    ]
}
/// Gibt es nicht zu jedem Satz
const EXTRA: [&str; 2] = ["alpha", "mask"];

/// Normalen als Vektoren, damit man sie mitteln kann
fn to_vector(p: &mut [f32; 4]) {
    let e = Vec2::new(p[0], p[1]) * 2.0 - 1.0;
    let z = (1.0 - e.length_squared()).max(0.0).sqrt();
    *p = [e.x, e.y, z, 0.0];
}
fn to_color(n: &mut [f32; 4]) {
    let m = Vec3::new(n[0], n[1], n[2]).normalize_or(Vec3::Z);
    *n = [m.x * 0.5 + 0.5, m.y * 0.5 + 0.5, 0.0, 0.0];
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
