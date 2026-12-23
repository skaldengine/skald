//! Gras: so viel, dass jede Stelle nur einen Blick wert ist. Boden und Höhe kommen von einem engen Gitter je Stück.
use super::{Flora, Plant};
use crate::{
    land::{Land, Use},
    mask::patch,
    noise::{hash, next, smooth},
};
use glam::{Vec2, Vec3};

/// Abstand der Punkte, zwischen denen Höhe und Boden gemischt werden
const STEP: f32 = 0.5;

struct Lattice {
    lo: Vec2,
    n: usize,
    y: Vec<f32>,
    /// Anteil der Böden, auf denen es wächst
    share: Vec<f32>,
}
impl Lattice {
    fn mix(&self, v: &[f32], p: Vec2) -> f32 {
        let u = ((p - self.lo) / STEP).clamp(Vec2::ZERO, Vec2::splat(self.n as f32 - 1.001));
        let (i, j) = (u.x as usize, u.y as usize);
        let t = u - Vec2::new(i as f32, j as f32);
        let k = j * self.n + i;
        let m = |a: f32, b: f32, t: f32| a + (b - a) * t;
        m(m(v[k], v[k + 1], t.x), m(v[k + self.n], v[k + self.n + 1], t.x), t.y)
    }
    fn slope(&self, p: Vec2) -> Vec2 {
        let h = |x: f32, z: f32| self.mix(&self.y, p + Vec2::new(x, z));
        Vec2::new(h(0.4, 0.0) - h(-0.4, 0.0), h(0.0, 0.4) - h(0.0, -0.4)) / 0.8
    }
}
impl Flora {
    /// Halme der Sorte `k` in einem Quadrat ab `lo`. `kind` der Pflanzen ist diese Nummer, eine `id` haben sie nicht
    pub fn grass(&self, land: &Land, k: usize, lo: Vec2, edge: f32) -> Vec<Plant> {
        let g = &self.grasses[k];
        let area = &land.desc.biome[g.biome];
        let n = (edge / STEP).ceil() as usize + 1;
        let place = |q: usize| lo + Vec2::new((q % n) as f32, (q / n) as f32) * STEP;
        let mut l = Lattice { lo, n, y: vec![], share: vec![] };
        l.y = (0..n * n).map(|q| land.height(place(q), land.desc.cell, Use::Walk)).collect();
        let own = land.setting();
        l.share = (0..n * n)
            .map(|q| {
                let p = place(q);
                let f = own.facts_on(p, l.y[q], l.slope(p));
                let steep = 1.0 - smooth(g.desc.slope - 4.0, g.desc.slope + 4.0, f.slope);
                let area = area.share.min(1.0) * g.area.broken(p, &f, &own, STEP);
                if steep * area <= 0.0 {
                    return 0.0;
                }
                let w = land.paint(p, &f, STEP);
                (0..w.len()).filter(|i| g.grounds >> i & 1 != 0).map(|i| w[i]).sum::<f32>() * steep * area
            })
            .collect();
        if l.share.iter().all(|s| *s <= 0.0) {
            return vec![];
        }
        let step = 1.0 / g.desc.per_m2.clamp(0.05, 60.0).sqrt();
        let (a, b) = ((lo / step).ceil().as_ivec2(), ((lo + edge) / step).ceil().as_ivec2());
        let mut out = vec![];
        for j in a.y..b.y {
            for i in a.x..b.x {
                let mut dice = hash(i, j, land.desc.seed ^ (0x6A55 + k as u32 * 977));
                let p =
                    (Vec2::new(i as f32, j as f32) + (Vec2::new(next(&mut dice), next(&mut dice)) - 0.5) * 0.96) * step;
                let mut want = l.mix(&l.share, p);
                if let Some([size, part]) = g.desc.patches {
                    want *= patch(p, size, part, 4400 + k as u32);
                }
                let luck = next(&mut dice);
                if luck >= want || !self.blade(land, p, l.mix(&l.y, p)) {
                    continue;
                }
                let s = g.desc.scale[0] + (g.desc.scale[1] - g.desc.scale[0]) * next(&mut dice);
                let tilt = l.slope(p) * 0.6;
                out.push(Plant {
                    id: 0,
                    kind: k as u16,
                    model: ((next(&mut dice) * g.desc.models.len() as f32) as usize).min(g.desc.models.len() - 1)
                        as u16,
                    pos: Vec3::new(p.x, l.mix(&l.y, p) - 0.02, p.y),
                    yaw: next(&mut dice) * 360.0,
                    // Am Rand der Wiese ist es kürzer
                    scale: s * (0.6 + 0.4 * want.min(1.0)),
                    girth: 1.0,
                    hue: 0.5,
                    lean: -tilt / (1.0 + tilt.length_squared()).sqrt(),
                });
            }
        }
        out
    }
    fn blade(&self, land: &Land, p: Vec2, height: f32) -> bool {
        for l in land.lines.iter().filter(|l| !l.bare()) {
            let gap = if l.river.is_some() || l.widest <= 0.0 { 0.0 } else { l.desc.shoulder() * 0.4 };
            if l.widest > 0.0
                && let Some(n) = l.way.within(p, l.widest * 0.5 + gap)
                && n.away < l.way.at(n.s).width * 0.5 + gap
            {
                return false;
            }
        }
        land.water(p).is_none_or(|w| height > w + 0.03) && !land.open(p)
    }
}
