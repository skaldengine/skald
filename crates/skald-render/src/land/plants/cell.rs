//! Ein Stück Land mit seinen Pflanzen, so weit die CPU es kennen muss: wo es liegt und wie viele darauf stehen.
use super::{Key, RINGS, Sown};
use crate::fields::{Sort, uneven};
use glam::Vec3;

pub(super) struct Cell {
    /// Bild, in dem es zuletzt gebraucht wurde
    pub seen: u64,
    /// Etwas davon wirft einen Schatten
    pub rt: bool,
    mid: Vec3,
    radius: f32,
    /// Je Sorte: Sichtweite, Zahl
    kinds: Vec<(f32, f32)>,
}
impl Cell {
    pub fn new(k: Key, sown: &Sown, sorts: &[Sort], seen: u64) -> Self {
        let y = sown.seeds.iter().map(|s| s.pos[1]);
        let (lo, hi) = y.fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
        let (lo, hi) = if lo > hi { (0.0, 0.0) } else { (lo, hi) };
        let (edge, at) = (RINGS[k.ring as usize].0, k.lo());
        let half = Vec3::new(edge, hi - lo, edge) * 0.5;
        let mut kinds: Vec<(f32, f32)> = sorts.iter().map(|s| (s.far * (1.0 - uneven(s.far) * 0.5), 0.0)).collect();
        sown.seeds.iter().for_each(|s| kinds[s.kind as usize].1 += 1.0);
        kinds.retain(|k| k.1 > 0.0);
        Self { seen, rt: sown.rt, mid: Vec3::new(at.x, lo, at.y) + half, radius: half.length(), kinds }
    }
}
/// Bis zu welchem Teil ihrer Sichtweite Pflanzen stehen dürfen, damit es nicht mehr als `most` werden. Aus den Stücken
/// geschätzt statt gezählt, dann ändert es sich stetig. `share`: wie viele je Entfernung überhaupt stehen
pub(super) fn limit<'a>(
    cells: impl Iterator<Item = &'a Cell>,
    eye: Vec3,
    most: f32,
    share: impl Fn(f32) -> f32,
) -> f32 {
    const N: usize = 64;
    let mut bins = [0f32; N];
    for c in cells {
        let (d, r) = (c.mid.distance(eye), c.radius);
        for (far, count) in &c.kinds {
            let (a, b) = (((d - r) / far).max(0.0), (d + r) / far);
            let (i, j) = ((a * N as f32) as usize, (b * N as f32) as usize);
            let each = count / (j - i + 1) as f32;
            for (k, bin) in bins.iter_mut().enumerate().take(j + 1).skip(i) {
                *bin += each * share(k as f32 / N as f32);
            }
        }
    }
    let mut sum = 0.0;
    for (k, b) in bins.iter().enumerate() {
        if sum + b > most {
            return ((k as f32 + (most - sum) / b) / N as f32).max(1e-3);
        }
        sum += b;
    }
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::Seed;
    use glam::{Quat, Vec2};
    fn sort() -> Sort {
        Sort { model: "fir".into(), far: 300.0, detail: 1.0, wind: true, rt: true, grass: false, reach: 1.0 }
    }
    fn at(k: Key, i: usize) -> Vec2 {
        k.lo() + Vec2::new((i * 37 % 64) as f32, (i * 11 % 64) as f32)
    }
    fn sown(k: Key, count: usize) -> Sown {
        let one = |i: usize| Seed::new(Vec3::new(at(k, i).x, 0.0, at(k, i).y), Quat::IDENTITY, 1.0, 0, 0.5);
        Sown { seeds: (0..count).map(one).collect(), rt: true }
    }
    #[test]
    fn the_limit_keeps_the_number() {
        let keys: Vec<Key> = (-6..6).flat_map(|x| (-6..6).map(move |z| Key { ring: 2, x, z })).collect();
        let all: Vec<Cell> = keys.iter().map(|k| Cell::new(*k, &sown(*k, 100), &[sort()], 0)).collect();
        let eye = Vec3::ZERO;
        assert_eq!(limit(all.iter(), eye, 20_000.0, |_| 1.0), 1.0);
        let l = limit(all.iter(), eye, 3000.0, |_| 1.0);
        let near = |k: &Key| (0..100).filter(|i| at(*k, *i).length() < l * 300.0 * 0.85).count();
        let n: usize = keys.iter().map(near).sum();
        assert!((2400..3600).contains(&n), "{n} with {l}");
    }
    #[test]
    fn nothing_grows_here() {
        let k = Key { ring: 1, x: -3, z: 2 };
        let c = Cell::new(k, &sown(k, 0), &[sort()], 7);
        assert!(c.kinds.is_empty() && c.mid.y == 0.0);
        assert_eq!(limit([c].iter(), Vec3::ZERO, 1.0, |_| 1.0), 1.0);
    }
    #[test]
    fn a_place_knows_its_cell() {
        let k = Key::at(3, Vec2::new(-1.0, 129.0));
        assert_eq!(k, Key { ring: 3, x: -1, z: 1 });
        assert_ne!(k.number(), Key { ring: 3, x: 1, z: -1 }.number());
    }
}
