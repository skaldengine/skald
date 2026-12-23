//! Farben der Ecken: überall gleich → Farbton, grau → Verdeckung, bunt → je Dreieck ein Farbton.
use super::fields::{Field, Fields};
use anyhow::Result;
use glam::Vec3;
use skald_asset::make::srgb;
use std::collections::BTreeSet;

pub struct Paint {
    /// Skald-Masken je Ecke: Verdeckung, Schnee, Streuung, zweite Schicht
    pub color: Vec<[u8; 4]>,
    /// Farbton je Dreieck
    pub tones: Vec<Vec3>,
}
/// `masks`: Farben der Datei unverändert als Masken übernehmen
pub fn paint(f: &Fields, idx: &[u32], masks: bool, notes: &mut BTreeSet<String>) -> Result<Paint> {
    let mut p = Paint { color: vec![[255, 0, 128, 0]; f.n], tones: vec![Vec3::ONE; idx.len() / 3] };
    // Beim Übersetzen aus anderen Formaten wurden aus den Zahlen Farben. Masken wollen die Zahlen
    let raw = if masks { f.read("_COLOR_STORED")? } else { None };
    match raw.map_or_else(|| f.read("COLOR_0"), |r| Ok(Some(r)))? {
        Some(c) if masks => {
            for (o, v) in p.color.iter_mut().zip(c.v.chunks_exact(c.width)) {
                o.iter_mut().zip(v).for_each(|(o, v)| *o = (v * 255.0).round() as u8);
            }
        }
        Some(c) if f.n > 0 => p.tint(&c, f.n, idx, notes),
        _ => {}
    }
    Ok(p)
}
impl Paint {
    fn tint(&mut self, field: &Field, n: usize, idx: &[u32], notes: &mut BTreeSet<String>) {
        // Eine Unzahl ist zu jeder Farbe gleich weit weg, damit fände `palette` nie ein Ende
        let good = |c: Vec3| if c.is_finite() { c.clamp(Vec3::ZERO, Vec3::splat(100.0)) } else { Vec3::ONE };
        let c: Vec<Vec3> = (0..n).map(|i| good(field.vec(i))).collect();
        let top = c.iter().map(|c| c.max_element()).fold(0.0, f32::max);
        if c.iter().all(|x| x.distance(c[0]) < 0.004) {
            self.tones.fill(c[0]);
        } else if c.iter().all(|c| c.max_element() - c.min_element() < 0.02) {
            self.tones.fill(Vec3::splat(top));
            self.color.iter_mut().zip(&c).for_each(|(o, c)| o[0] = (c.x / top * 255.0).round() as u8);
            notes.insert("Grey vertex colours are used as occlusion".into());
        } else {
            for (o, t) in self.tones.iter_mut().zip(idx.chunks_exact(3)) {
                *o = t.iter().map(|i| c[*i as usize]).sum::<Vec3>() / 3.0;
            }
        }
    }
}

/// Ähnliche Farben zusammenlegen, höchstens 16. Verglichen wird, wie das Auge es sieht (sRGB).
pub fn palette(t: &[Vec3]) -> (Vec<Vec3>, Vec<usize>) {
    let eye = |c: Vec3| Vec3::from(c.to_array().map(srgb));
    let mut near = 0.03;
    loop {
        let mut c: Vec<(Vec3, Vec3, f32)> = vec![];
        let mut w = Vec::with_capacity(t.len());
        for t in t {
            let e = eye(*t);
            let k = c.iter().position(|c| c.0.distance(e) < near).unwrap_or_else(|| {
                c.push((e, Vec3::ZERO, 0.0));
                c.len() - 1
            });
            c[k].1 += *t;
            c[k].2 += 1.0;
            w.push(k);
            if c.len() > 16 {
                break;
            }
        }
        if c.len() <= 16 {
            return (c.iter().map(|c| c.1 / c.2).collect(), w);
        }
        near *= 1.4;
    }
}
