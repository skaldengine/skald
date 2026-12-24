//! Entfernungen zum Ziel wie eine Wellenfront: Sie läuft um Hindernisse herum und ist in jede Richtung gleich schnell.
//! Fast Marching mit Eimern statt einem Haufen (Yatziv u. a. 2006), dadurch wächst der Aufwand nur mit der Fläche.
use crate::ground::Ground;
use glam::Vec2;
use skald_work::gather;

const FAR: f32 = 1e9;
/// Kein Weg
const STAY: u8 = 255;

#[derive(Clone, Debug, Default)]
pub struct Field {
    pub ground: Option<Ground>,
    /// Richtung je Zelle in 1/254 des Kreises
    dirs: Vec<u8>,
    /// Entfernung in Metern, als halbe Meter
    far: Vec<u16>,
}
/// Tempo je Zelle: 0 = versperrt, sonst 0,1 bis 1
pub fn open(steep: &[f32], walk: &[f32]) -> Vec<f32> {
    let one = |(s, w): (&f32, &f32)| if *w == 0.0 { 0.0 } else { (1.0 - s / 90.0).max(0.1) };
    gather(steep.len(), 16_384, |r, out| out.extend(steep[r.clone()].iter().zip(&walk[r]).map(one)))
}
impl Field {
    /// `goals`: Zellen, zu denen es hingeht
    pub fn new(g: &Ground, open: &[f32], goals: &[u32]) -> Self {
        let far = spread(g, open, goals);
        let dirs = gather(g.cells(), 4096, |r, out| out.extend(r.map(|c| dir_of(g, &far, c))));
        let far =
            far.iter().map(|d| if *d >= FAR { u16::MAX } else { (d * g.cell * 2.0).min(65000.0) as u16 }).collect();
        Self { ground: Some(*g), dirs, far }
    }
    /// Meter bis zum Ziel, `None` = kein Weg
    pub fn far(&self, p: Vec2) -> Option<f32> {
        let g = self.ground?;
        let d = self.far[g.at(p.x, p.y)];
        (d != u16::MAX).then_some(d as f32 * 0.5)
    }
    pub fn dir(&self, p: Vec2) -> Vec2 {
        let Some(g) = self.ground else { return Vec2::ZERO };
        let q = (p - g.from) / g.cell - 0.5;
        let (i, j) = (q.x.floor(), q.y.floor());
        let (u, w) = (q.x - i, q.y - j);
        let mut sum = Vec2::ZERO;
        for (di, dj, k) in [(0, 0, (1.0 - u) * (1.0 - w)), (1, 0, u * (1.0 - w)), (0, 1, (1.0 - u) * w), (1, 1, u * w)]
        {
            let (x, z) = (i as i32 + di, j as i32 + dj);
            if x < 0 || z < 0 || x >= g.w as i32 || z >= g.h as i32 {
                continue;
            }
            let d = self.dirs[z as usize * g.w + x as usize];
            if d != STAY {
                sum += crate::exact::dir(d as f32 * (std::f32::consts::TAU / 254.0)) * k;
            }
        }
        sum.normalize_or_zero()
    }
    pub fn bytes(&self) -> usize {
        self.dirs.len() * 3
    }
}
/// Entfernung in Zellen
fn spread(g: &Ground, open: &[f32], goals: &[u32]) -> Vec<f32> {
    let mut far = vec![FAR; g.cells()];
    let mut done = vec![false; g.cells()];
    // Ein Eimer fasst eine halbe Zelle Weg. Weiter als 1 / 0,1 Zellen springt keine Front, also genügt ein Ring
    const RING: usize = 64;
    let mut ring: Vec<Vec<u32>> = vec![vec![]; RING];
    for c in goals.iter().filter(|c| open[**c as usize] > 0.0) {
        far[*c as usize] = 0.0;
        ring[0].push(*c);
    }
    let (mut at, mut empty) = (0usize, 0);
    while empty < RING {
        let now = std::mem::take(&mut ring[at % RING]);
        empty = if now.is_empty() { empty + 1 } else { 0 };
        for c in now {
            if std::mem::replace(&mut done[c as usize], true) {
                continue;
            }
            let (i, j) = (c as usize % g.w, c as usize / g.w);
            for (di, dj) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (x, z) = (i as i32 + di, j as i32 + dj);
                if x < 0 || z < 0 || x >= g.w as i32 || z >= g.h as i32 {
                    continue;
                }
                let n = z as usize * g.w + x as usize;
                if done[n] || open[n] <= 0.0 {
                    continue;
                }
                let d = eikonal(g, &far, x as usize, z as usize, 1.0 / open[n]);
                if d < far[n] - 1e-4 {
                    far[n] = d;
                    ring[((d * 2.0) as usize).max(at) % RING].push(n as u32);
                }
            }
        }
        // Wer in denselben Eimer nachrückt, kommt gleich noch dran
        if ring[at % RING].is_empty() {
            at += 1;
        }
    }
    far
}
/// Neue Entfernung aus den kleinsten Nachbarn beider Achsen: |∇d| = cost
fn eikonal(g: &Ground, far: &[f32], x: usize, z: usize, cost: f32) -> f32 {
    let at = |x: usize, z: usize| far[z * g.w + x];
    let a = (if x > 0 { at(x - 1, z) } else { FAR }).min(if x + 1 < g.w { at(x + 1, z) } else { FAR });
    let b = (if z > 0 { at(x, z - 1) } else { FAR }).min(if z + 1 < g.h { at(x, z + 1) } else { FAR });
    let (lo, hi) = (a.min(b), a.max(b));
    if hi - lo >= cost { lo + cost } else { (lo + hi + (2.0 * cost * cost - (hi - lo) * (hi - lo)).sqrt()) * 0.5 }
}
/// Richtung des steilsten Abstiegs, versperrte Nachbarn stoßen nicht an
fn dir_of(g: &Ground, far: &[f32], c: usize) -> u8 {
    let own = far[c];
    if own >= FAR || own == 0.0 {
        return STAY;
    }
    let (i, j) = ((c % g.w) as i32, (c / g.w) as i32);
    let at = |di: i32, dj: i32| {
        let (x, z) = (i + di, j + dj);
        if x < 0 || z < 0 || x >= g.w as i32 || z >= g.h as i32 { FAR } else { far[z as usize * g.w + x as usize] }
    };
    // Je Achse die Seite, die näher ans Ziel führt
    let axis = |a: f32, b: f32| {
        if a.min(b) >= own {
            0.0
        } else if a < b {
            a - own
        } else {
            own - b
        }
    };
    let v = Vec2::new(axis(at(-1, 0), at(1, 0)), axis(at(0, -1), at(0, 1)));
    if v == Vec2::ZERO {
        return STAY;
    }
    let turn = crate::exact::atan2(v.y, v.x) / std::f32::consts::TAU;
    ((turn.rem_euclid(1.0) * 254.0).round() as i32 % 254) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn straight_and_around_a_wall() {
        let g = Ground::new([0.0, 0.0, 200.0, 200.0], 2.0);
        let mut o = vec![1.0; g.cells()];
        let goal = [g.at(150.0, 100.0) as u32];
        let f = Field::new(&g, &o, &goal);
        // Schräg wie gerade: kein Weg entlang der Achsen
        let p = Vec2::new(40.0, 47.0);
        let want = (Vec2::new(151.0, 101.0) - p).normalize();
        assert!(f.dir(p).dot(want) > 0.995, "{:?} {want}", f.dir(p));
        assert!((f.far(p).unwrap() - 123.4).abs() < 4.0, "{:?}", f.far(p));
        // Eine Mauer mit einer Lücke bei z = 20
        (0..100).filter(|j| *j != 10 && *j != 11).for_each(|j| o[j * g.w + 50] = 0.0);
        let f = Field::new(&g, &o, &goal);
        let mut p = Vec2::new(40.0, 160.0);
        for _ in 0..600 {
            p += f.dir(p) * 1.0;
            assert!(o[g.at(p.x, p.y)] > 0.0, "ran into the wall at {p}");
        }
        assert!(p.distance(Vec2::new(151.0, 101.0)) < 4.0, "{p}");
    }
    #[test]
    fn nobody_leaves_a_closed_yard() {
        let g = Ground::new([0.0, 0.0, 40.0, 40.0], 2.0);
        let mut o = vec![1.0; g.cells()];
        (0..20).for_each(|j| o[j * g.w + 10] = 0.0);
        let f = Field::new(&g, &o, &[g.at(35.0, 5.0) as u32]);
        assert_eq!((f.dir(Vec2::new(5.0, 5.0)), f.far(Vec2::new(5.0, 5.0))), (Vec2::ZERO, None));
    }
}
