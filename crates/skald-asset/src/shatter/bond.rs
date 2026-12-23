//! Wer an wem hält: gemeinsame Bruchflächen, bei losen Teilen Flächen, die sich fast berühren.
use super::{Bond, Piece, bounds};
use glam::DVec3;
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
struct Sum {
    area: f64,
    at: DVec3,
    dir: DVec3,
}
impl Sum {
    fn add(&mut self, area: f64, at: DVec3, dir: DVec3) {
        self.area += area;
        self.at += at * area;
        self.dir += dir * area;
    }
}

pub(super) fn bonds(all: &[Piece], gap: f64) -> Vec<Bond> {
    let mut sum: BTreeMap<(usize, usize), Sum> = BTreeMap::new();
    let mut of: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (i, p) in all.iter().enumerate() {
        of.entry(p.from).or_default().push(i);
    }
    for (i, p) in all.iter().enumerate() {
        for t in p.s.iter().filter(|t| t.face >= 0) {
            let Some(there) = of.get(&(p.from.0, t.face as usize)) else { continue };
            let m = t.mid();
            let near = there.iter().min_by(|a, b| {
                let far = |k: usize| {
                    let (lo, hi) = bounds(&all[k].s);
                    m.distance_squared(m.clamp(lo, hi)) + m.distance_squared(all[k].mid) * 1e-3
                };
                if there.len() == 1 { std::cmp::Ordering::Equal } else { far(**a).total_cmp(&far(**b)) }
            });
            let j = *near.unwrap();
            // Jede Fläche kommt von beiden Seiten vor und schaut von ihrem Stück weg
            let n = (t.v[1].o - t.v[0].o).cross(t.v[2].o - t.v[0].o).normalize_or_zero();
            sum.entry((i.min(j), i.max(j))).or_default().add(t.area() * 0.5, m, n * side(i, j));
        }
    }
    touching(all, gap, &mut sum);
    let bond = |((a, b), s): ((usize, usize), Sum)| Bond {
        a: a as u32,
        b: b as u32,
        area: s.area as f32,
        at: (s.at / s.area.max(1e-12)).as_vec3(),
        dir: s.dir.as_vec3().normalize_or((all[b].mid - all[a].mid).as_vec3().normalize_or(glam::Vec3::Y)),
        // Zwei Bretter sind verleimt oder genagelt, dort läuft keine Faser durch
        grain: if all[a].from.0 == all[b].from.0 { all[a].grain } else { glam::Vec3::ZERO },
    };
    sum.into_iter().filter(|(_, s)| s.area > 1e-7).map(bond).collect()
}
fn side(i: usize, j: usize) -> f64 {
    if i < j { 1.0 } else { -1.0 }
}

/// Lose Teile: Proben auf den Oberflächen, die einer Probe eines anderen Teils nah genug kommen
fn touching(all: &[Piece], gap: f64, sum: &mut BTreeMap<(usize, usize), Sum>) {
    if all.iter().all(|p| p.from.0 == 0) {
        return;
    }
    let area: f64 = all.iter().flat_map(|p| &p.s).filter(|t| t.face < 0).map(|t| t.area()).sum();
    let step = (area / (all.len() * 260) as f64).sqrt().max(gap * 0.5).max(1e-3);
    let mut dots: Vec<(DVec3, DVec3, usize, f64)> = vec![];
    for (i, p) in all.iter().enumerate() {
        for t in p.s.iter().filter(|t| t.face < 0) {
            let (a, u, v) = (t.v[0].o, t.v[1].o - t.v[0].o, t.v[2].o - t.v[0].o);
            let k = (u.length().max(v.length()).max((u - v).length()) / step).ceil().clamp(1.0, 400.0) as usize;
            let (n, share) = (u.cross(v).normalize_or_zero(), t.area() / (k * k) as f64);
            for x in 0..k {
                for y in 0..k - x {
                    let mut put = |d: f64| {
                        let q = a + u * ((x as f64 + d) / k as f64) + v * ((y as f64 + d) / k as f64);
                        dots.push((q, n, i, share));
                    };
                    put(1.0 / 3.0);
                    if x + y + 1 < k {
                        put(2.0 / 3.0);
                    }
                }
            }
        }
    }
    let reach = gap + step * 0.75;
    let cell = |p: DVec3| (p / reach).floor().to_array().map(|x| x as i32);
    let mut grid: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
    for (k, d) in dots.iter().enumerate() {
        grid.entry(cell(d.0)).or_default().push(k as u32);
    }
    for (p, n, i, share) in &dots {
        let c = cell(*p);
        let mut seen: Vec<usize> = vec![];
        for k in 0..27 {
            let at = [c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1];
            for q in grid.get(&at).into_iter().flatten() {
                let (q, m, j, _) = &dots[*q as usize];
                let to = *q - *p;
                // Nur Flächen, die sich ansehen, und deren Abstand quer zur Fläche klein ist
                let facing = n.dot(*m) < -0.5 && to.dot(*n).abs() < gap;
                if all[*j].from.0 != all[*i].from.0 && facing && to.length() < reach && !seen.contains(j) {
                    seen.push(*j);
                    sum.entry((*i.min(j), *i.max(j))).or_default().add(share * 0.5, *p, *n * side(*i, *j));
                }
            }
        }
    }
}
