//! Welcher Teil der Straße liegt in der Nähe? Ein Gitter über der Karte zeigt auf die Stationen.
use super::road::{Place, Road};
use glam::{Vec2, Vec3};

const CELL: f32 = 12.0;
/// Jede vierte Station genügt: dazwischen wird gerechnet
const EACH: usize = 4;

#[derive(Clone, Debug, Default)]
pub struct Grid {
    low: Vec2,
    size: [usize; 2],
    from: Vec<u32>,
    list: Vec<u16>,
}
impl Grid {
    pub fn new(r: &Road) -> Self {
        let reach = |s: &super::road::Station| s.half + s.out[0].max(s.out[1]) + r.desc.blend + EACH as f32 * r.step;
        let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
        for s in &r.list {
            let p = Vec2::new(s.p.x, s.p.z);
            low = low.min(p - reach(s));
            high = high.max(p + reach(s));
        }
        let size = ((high - low) / CELL).ceil().max(Vec2::ONE);
        let size = [size.x as usize, size.y as usize];
        let mut cells = vec![vec![]; size[0] * size[1]];
        for (i, s) in r.list.iter().enumerate().step_by(EACH) {
            let (p, far) = (Vec2::new(s.p.x, s.p.z) - low, reach(s));
            let a = ((p - far) / CELL).max(Vec2::ZERO);
            let b = (p + far) / CELL;
            for y in a.y as usize..=(b.y as usize).min(size[1] - 1) {
                for x in a.x as usize..=(b.x as usize).min(size[0] - 1) {
                    let near =
                        p.clamp(Vec2::new(x as f32, y as f32) * CELL, Vec2::new(x as f32 + 1.0, y as f32 + 1.0) * CELL);
                    if near.distance(p) <= far {
                        cells[y * size[0] + x].push((i / EACH) as u16);
                    }
                }
            }
        }
        let mut from = vec![0];
        for c in &cells {
            from.push(from[from.len() - 1] + c.len() as u32);
        }
        Self { low, size, from, list: cells.concat() }
    }
    fn near(&self, x: f32, z: f32) -> &[u16] {
        let p = (Vec2::new(x, z) - self.low) / CELL;
        if p.x < 0.0 || p.y < 0.0 || p.x >= self.size[0] as f32 || p.y >= self.size[1] as f32 {
            return &[];
        }
        let i = p.y as usize * self.size[0] + p.x as usize;
        &self.list[self.from[i] as usize..self.from[i + 1] as usize]
    }
}
impl Road {
    /// Lot auf die Mittellinie, von der nächsten Station aus. Innen in engen Kurven springt das Newton-Verfahren hin und
    /// her, deshalb bleibt es zwischen den Nachbarn
    fn drop(&self, p: Vec2, mut s: f32) -> Place {
        let near = EACH as f32 * self.step;
        let (mut low, mut high) = (s - near * 1.5, s + near * 1.5);
        for _ in 0..12 {
            let (at, t, k) = self.foot(s);
            let d = p - at;
            let ahead = d.dot(t);
            if ahead > 0.0 {
                low = s
            } else {
                high = s
            }
            let mut next = s + ahead / (1.0 - k * d.dot(Vec2::new(-t.y, t.x))).max(0.25);
            if !(low..=high).contains(&next) {
                next = (low + high) * 0.5;
            }
            let go = next - s;
            s = next;
            if go.abs() < 1e-4 {
                break;
            }
        }
        let s = self.wrap(s);
        let c = self.at(s);
        Place { s, t: (p - Vec2::new(c.p.x, c.p.z)).dot(c.right()) }
    }
    /// Dasselbe, wenn `s` vom letzten Mal schon fast stimmt. Führt das Lot von dort zu weit weg, wird neu gesucht
    pub fn place_near(&self, p: Vec3, s: f32) -> Option<Place> {
        let at = self.drop(Vec2::new(p.x, p.z), s);
        let open = self.desc.closed || (at.s > 0.0 && at.s < self.len);
        if open && self.gap(s, at.s).abs() < EACH as f32 * self.step { Some(at) } else { self.place(p) }
    }
    /// Nächster Teil der Straße. Wo zwei übereinander liegen, entscheidet die Höhe
    pub fn place(&self, p: Vec3) -> Option<Place> {
        let q = Vec2::new(p.x, p.z);
        let far = |i: u16| {
            let s = &self.list[i as usize * EACH];
            let high = ((s.p.y - p.y).abs() - 3.0).max(0.0);
            Vec2::new(s.p.x, s.p.z).distance_squared(q) + high * high * 40.0
        };
        let best = self.grid.near(p.x, p.z).iter().min_by(|a, b| far(**a).total_cmp(&far(**b)))?;
        let at = self.drop(q, *best as f32 * EACH as f32 * self.step);
        if !self.desc.closed && (at.s <= 0.0 || at.s >= self.len) {
            // Vor dem Anfang und hinter dem Ende einer Etappe
            let c = self.at(at.s);
            if (q - Vec2::new(c.p.x, c.p.z)).dot(c.t).abs() > 0.05 {
                return None;
            }
        }
        Some(at)
    }
    /// Alle Teile der Straße um eine Stelle, die nicht aneinander hängen
    pub(super) fn places(&self, x: f32, z: f32) -> Vec<Place> {
        let q = Vec2::new(x, z);
        let far = |i: u16| {
            let s = &self.list[i as usize * EACH];
            Vec2::new(s.p.x, s.p.z).distance_squared(q)
        };
        let mut near = self.grid.near(x, z).to_vec();
        near.sort_by(|a, b| far(*a).total_cmp(&far(*b)));
        let mut out: Vec<Place> = vec![];
        for i in near {
            let s = i as f32 * EACH as f32 * self.step;
            if out.iter().all(|o| self.gap(o.s, s).abs() > 45.0) {
                let at = self.drop(q, s);
                // Außen an einer Kurve sind weitere Stationen nah, ohne dass es dort noch ein Lot gibt
                let c = self.at(at.s);
                if out.is_empty() || (q - Vec2::new(c.p.x, c.p.z)).dot(c.t).abs() < 0.3 {
                    out.push(at);
                }
            }
            if out.len() == 3 {
                break;
            }
        }
        out
    }
}
