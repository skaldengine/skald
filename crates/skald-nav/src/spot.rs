//! Orte auf dem Netz: der nächste zu einem Punkt im Raum, und wie hoch es dort ist.
use crate::{
    flat,
    mesh::{Mesh, Spot, join, split},
    tile::Tile,
};
use glam::Vec3;

impl Mesh {
    /// Höhe des Netzes an dieser Stelle eines Vielecks
    pub fn height(&self, s: Spot) -> f32 {
        let Some((t, p)) = self.get(s.poly) else { return s.at.y };
        let (i, j) = self.square(t, s.at);
        let plane = t.plane(p, s.at);
        let mut best: Option<f32> = None;
        for (di, dj) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            let own = t.stand(i + di, j + dj).filter(|e| e.1 as usize == split(s.poly).1).map(|e| e.0);
            let other = t.stand(i + di, j + dj).map(|e| e.0).filter(|y| (y - plane).abs() < 0.6);
            best = own.chain(other).next();
            if best.is_some() {
                break;
            }
        }
        best.unwrap_or(plane)
    }
    fn square(&self, t: &Tile, p: Vec3) -> (i32, i32) {
        let s = self.raster.size();
        let f = |v: f32, k: i32| ((v - k as f32 * s) / t.field.max(1e-3)).floor() as i32;
        (f(p.x, t.at.0), f(p.z, t.at.1))
    }
    /// Nächste Stelle des Netzes, höchstens `wide` Meter daneben und `high` darüber oder darunter
    pub fn nearest(&self, p: Vec3, wide: f32, high: f32) -> Option<Spot> {
        let step = self.raster.cell * 2.0;
        let rings = (wide / step).ceil() as i32;
        let mut best: Option<(f32, Spot)> = None;
        for r in 0..=rings {
            // Weiter außen kann nichts Näheres liegen
            if best.is_some_and(|b| ((r - 1) as f32 * step).max(0.0).powi(2) > b.0) {
                break;
            }
            for i in -r..=r {
                let across = if i.abs() == r { 1 } else { (2 * r).max(1) };
                for j in (-r..=r).step_by(across as usize) {
                    let q = p + Vec3::new(i as f32 * step, 0.0, j as f32 * step);
                    self.probe(p, q, high, wide, &mut best);
                }
            }
        }
        best.map(|b| b.1)
    }
    fn probe(&self, p: Vec3, q: Vec3, high: f32, wide: f32, best: &mut Option<(f32, Spot)>) {
        let Some(s) = self.slot((self.raster.tile(q.x), self.raster.tile(q.z))) else { return };
        let Some(t) = &self.slots[s].tile else { return };
        let (i, j) = self.square(t, q);
        for (y, n) in t.stand(i, j) {
            let dy = (y - p.y).abs();
            if dy > high {
                continue;
            }
            let at = t.clamp(&t.polys[n as usize], p);
            let d = flat(at - p).length_squared();
            // Höhe zählt mit, damit unter einer Brücke das richtige Stockwerk gewinnt
            let bad = d + (dy - 0.4).max(0.0).powi(2);
            if d.sqrt() <= wide && best.is_none_or(|b| bad < b.0) {
                *best = Some((bad, Spot { at: Vec3::new(at.x, y, at.z), poly: join(s, n) }));
            }
        }
    }
}
