//! Wo welche Dinge stehen: Für jeden Mitspieler zählt nur, was in seiner Nähe ist, auch wenn die Welt voll ist. Jede
//! Sorte hat ihr eigenes Gitter, dessen Felder so groß sind wie ihre halbe Reichweite.
use glam::Vec3;
use std::collections::HashMap;

type At = (i32, i32);
#[derive(Clone)]
pub(super) struct Grid {
    /// Kantenlänge eines Felds. Unendlich: Was überall zu sehen ist, steht in einem einzigen
    size: f32,
    range: f32,
    cells: HashMap<At, Vec<u16>>,
}
impl Grid {
    /// `range`: Meter, 0 = überall
    pub fn new(range: f32) -> Self {
        let size = if range > 0.0 { (range * 0.5).max(4.0) } else { f32::INFINITY };
        Self { size, range, cells: HashMap::new() }
    }
    pub fn cell(&self, p: Vec3) -> At {
        ((p.x / self.size).floor() as i32, (p.z / self.size).floor() as i32)
    }
    pub fn add(&mut self, id: u16, at: At) {
        self.cells.entry(at).or_default().push(id);
    }
    pub fn remove(&mut self, id: u16, at: At) {
        let Some(c) = self.cells.get_mut(&at) else { return };
        if let Some(k) = c.iter().position(|i| *i == id) {
            c.swap_remove(k);
        }
        if c.is_empty() {
            self.cells.remove(&at);
        }
    }
    /// Alles, was höchstens die Reichweite entfernt sein kann, und etwas mehr
    pub fn near(&self, eye: Vec3, f: &mut dyn FnMut(u16)) {
        let r = if self.range > 0.0 { Vec3::splat(self.range) } else { Vec3::ZERO };
        let (a, b) = (self.cell(eye - r), self.cell(eye + r));
        let many = |a: i32, b: i32| (b as i64 - a as i64 + 1) as usize;
        if self.cells.len() <= many(a.0, b.0).saturating_mul(many(a.1, b.1)) {
            // Wenige belegte Felder: Nachsehen kostet weniger als Suchen
            let inside = |k: &At| (a.0..=b.0).contains(&k.0) && (a.1..=b.1).contains(&k.1);
            self.cells.iter().filter(|c| inside(c.0)).flat_map(|c| c.1).for_each(|id| f(*id));
            return;
        }
        for x in a.0..=b.0 {
            for z in a.1..=b.1 {
                self.cells.get(&(x, z)).into_iter().flatten().for_each(|id| f(*id));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::line::Dice;
    #[test]
    fn nobody_near_is_missed() {
        let mut d = Dice(4);
        for (range, wide) in [(50.0, 2000.0), (50.0, 90.0), (0.0, 500.0), (3.0, 100.0)] {
            let mut g = Grid::new(range);
            let at = |d: &mut Dice| {
                let f = |d: &mut Dice| ((d.unit() - 0.5) * wide) as f32;
                Vec3::new(f(d), f(d) * 0.01, f(d))
            };
            let mut all: Vec<Vec3> = (0..700).map(|_| at(&mut d)).collect();
            all.iter().enumerate().for_each(|(k, p)| g.add(k as u16, g.cell(*p)));
            for _ in 0..300 {
                let k = d.below(700) as usize;
                let new = at(&mut d);
                g.remove(k as u16, g.cell(all[k]));
                g.add(k as u16, g.cell(new));
                all[k] = new;
                let eye = at(&mut d);
                let mut got = vec![];
                g.near(eye, &mut |id| got.push(id as usize));
                got.sort();
                let len = got.len();
                got.dedup();
                assert_eq!(got.len(), len);
                let must = (0..700).filter(|k| range <= 0.0 || all[*k].distance(eye) < range);
                assert!(must.into_iter().all(|k| got.binary_search(&k).is_ok()));
            }
        }
        // Auch weit draußen und mit kaputten Orten
        let g = Grid::new(100.0);
        g.near(Vec3::splat(f32::MAX), &mut |_| {});
        g.near(Vec3::NAN, &mut |_| {});
    }
}
