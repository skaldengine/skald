//! Voronoi-Zellen: Keimpunkte streuen, jede Zelle ausschneiden, Getrenntes trennen.
use super::{
    BreakDesc, Dice, Pattern, Piece, Stuff, bounds,
    clay::Warp,
    cut::{Net, Plane, cut, inside},
    fine, pattern,
    solid::{Solid, warp},
    weigh,
};
use crate::make::fbm3;
use glam::{DVec3, Vec3};
use rayon::prelude::*;
use std::collections::HashMap;

/// Stücke auf die losen Teile verteilen, jedes bekommt mindestens eines
pub(super) fn share(lumps: &[Solid], pieces: usize) -> Vec<usize> {
    let v: Vec<f64> = lumps.iter().map(|s| weigh(s).0).collect();
    let (all, spare) = (v.iter().sum::<f64>().max(1e-12), pieces.saturating_sub(lumps.len()) as f64);
    v.iter().map(|x| 1 + (x / all * spare).round() as usize).collect()
}

/// Längste Seite eines Teils: so läuft bei Holz die Maserung
fn long_side(s: &Solid) -> DVec3 {
    let mid = weigh(s).1;
    let (mut c, mut all) = ([[0.0; 3]; 3], 0.0);
    for t in s {
        let (d, a) = ((t.mid() - mid).to_array(), t.area());
        all += a;
        for i in 0..3 {
            for j in 0..3 {
                c[i][j] += d[i] * d[j] * a / all.max(1e-9);
            }
        }
    }
    let mut v = DVec3::new(0.31, 0.83, 0.47);
    for _ in 0..40 {
        let a = v.to_array();
        v = DVec3::from_array(std::array::from_fn(|i| (0..3).map(|j| c[i][j] * a[j]).sum())).normalize_or(DVec3::Y);
    }
    v
}

pub(super) fn cells(s: Solid, n: usize, lump: usize, d: &BreakDesc, grade: u16) -> Vec<Piece> {
    let piece = |s: Solid, cell, grain| {
        let (volume, mid) = weigh(&s);
        Piece { s, from: (lump, cell), grain, mid, volume, grade }
    };
    if n < 2 {
        return vec![piece(s, 0, Vec3::ZERO)];
    }
    let grit = d.kind.grit();
    let mut dice = Dice::new(d.seed, lump);
    let grain = match d.grain {
        Some(g) => Vec3::from(g).as_dvec3().normalize_or(DVec3::Y),
        None if d.kind == Stuff::Wood || d.kind == Stuff::Metal => long_side(&s),
        None => DVec3::Y,
    };
    let fibre = if d.kind == Stuff::Wood { grain.as_vec3() } else { Vec3::ZERO };
    let volume = weigh(&s).0;
    // Größe eines Stücks. Dünne Schalen brechen in Scherben, die viel breiter als dick sind
    let area: f64 = s.iter().map(|t| t.area()).sum();
    let cell = (volume / n as f64).cbrt().max((area * 0.5 / n as f64).sqrt() * 0.8);
    let w = Warp {
        grain,
        stretch: grit.stretch as f64,
        amount: grit.warp * d.rough * cell as f32,
        waves: grit.waves / cell as f32,
        seed: d.seed + 31 * lump as u32,
    };
    let sites = match d.pattern() {
        Pattern::Cells => sites(&s, n, &mut dice, cell as f32, grit.mixed, d.seed),
        Pattern::Star => pattern::star(&s, n, &mut dice),
        Pattern::Crumbs => pattern::crumbs(&s, n, &mut dice),
    };
    // Glatte Kanten einer Scheibe brauchen keine zusätzlichen Ecken
    let even = d.sheet > 0.0 && w.amount == 0.0;
    let mut s = if even { s } else { fine(s, cell / (grit.stretch as f64).sqrt().min(1.2)) };
    warp(&mut s, &w);
    let sites: Vec<DVec3> = sites.into_iter().map(|p| w.there(p)).collect();
    let cells: Vec<Solid> = (0..sites.len()).into_par_iter().map(|i| one(&s, &sites, i, &w)).collect();
    cells
        .into_iter()
        .enumerate()
        .flat_map(|(k, s)| split(s).into_iter().map(move |s| (k, s)))
        .map(|(k, s)| piece(s, k, fibre))
        .collect()
}

/// Keime im Festen. Wo das Rauschen hoch ist, liegen sie dichter: große Brocken neben kleinen Splittern
fn sites(s: &Solid, n: usize, dice: &mut Dice, cell: f32, mixed: f32, seed: u32) -> Vec<DVec3> {
    let (lo, hi) = bounds(s);
    let like = |p: DVec3| {
        let x = fbm3(p.as_vec3() / (cell * 3.0), 2, seed + 91);
        1.0 - mixed + mixed * ((x - 0.3) * 2.5).clamp(0.0, 1.0).powi(2)
    };
    let (mut out, mut sum) = (vec![], vec![0.0]);
    for t in s {
        sum.push(sum.last().unwrap() + t.area());
    }
    let coarse: Solid = s.iter().step_by((s.len() / 3000).max(1)).copied().collect();
    let whole = coarse.len() == s.len();
    for k in 0..n * 60 {
        if out.len() == n {
            break;
        }
        let r = DVec3::new(dice.next(), dice.next(), dice.next());
        // Zuerst im Innern suchen, an dünnen Schalen lieber von der Oberfläche aus
        let p = if whole && k < n * 20 {
            let p = lo + (hi - lo) * r;
            if !inside(p.as_vec3(), s) {
                continue;
            }
            p
        } else {
            let x = r.x * sum.last().unwrap();
            let t = &s[(sum.partition_point(|a| *a <= x) - 1).min(s.len() - 1)];
            let (a, b) = if r.y + r.z > 1.0 { (1.0 - r.y, 1.0 - r.z) } else { (r.y, r.z) };
            let n = (t.v[1].o - t.v[0].o).cross(t.v[2].o - t.v[0].o).normalize_or_zero();
            t.v[0].o + (t.v[1].o - t.v[0].o) * a + (t.v[2].o - t.v[0].o) * b - n * 0.004
        };
        if dice.next() < like(p) as f64 {
            out.push(p);
        }
    }
    out
}

fn one(s: &Solid, sites: &[DVec3], i: usize, w: &Warp) -> Solid {
    let me = sites[i];
    let mut near: Vec<(f64, usize)> =
        sites.iter().enumerate().filter(|(j, _)| *j != i).map(|(j, p)| (p.distance(me), j)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let typical = near.get(near.len().min(6).saturating_sub(1)).map_or(1.0, |n| n.0);
    let net = Net { mid: me, far: typical * 2.2, step: (typical * 0.16).max(0.003) };
    let mut s = s.clone();
    for (dist, j) in near {
        let reach = s.iter().flat_map(|t| &t.v).map(|c| c.p.distance(me)).fold(0.0, f64::max);
        if s.is_empty() || dist * 0.5 > reach {
            break;
        }
        let n = (sites[j] - me) / dist.max(1e-9);
        s = cut(s, &Plane { n, d: n.dot((sites[j] + me) * 0.5), face: j as i32 }, w, &net);
    }
    s
}

/// Eine Zelle kann mehrere getrennte Stücke enthalten, etwa zwei Beine eines Stuhls
fn split(s: Solid) -> Vec<Solid> {
    let mut id = HashMap::new();
    let mut up: Vec<usize> = vec![];
    fn root(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    let key = |p: DVec3| (p * 2e4).round().to_array().map(|x| x as i64);
    let mut of = vec![];
    for t in &s {
        let k = t.v.map(|c| {
            *id.entry(key(c.o)).or_insert_with(|| {
                up.push(up.len());
                up.len() - 1
            })
        });
        for b in [k[1], k[2]] {
            let (a, b) = (root(&mut up, k[0]), root(&mut up, b));
            up[a] = b;
        }
        of.push(k[0]);
    }
    let mut slot: HashMap<usize, usize> = HashMap::new();
    let mut out: Vec<Solid> = vec![];
    for (t, k) in s.into_iter().zip(of) {
        let r = root(&mut up, k);
        let n = *slot.entry(r).or_insert_with(|| {
            out.push(vec![]);
            out.len() - 1
        });
        out[n].push(t);
    }
    // Was in einem anderen steckt (Nägel im Brett), gehört dazu, und Krümel halten am nächsten großen Teil
    let all: f64 = out.iter().map(|s| weigh(s).0).sum();
    out.sort_by(|a, b| weigh(b).0.total_cmp(&weigh(a).0));
    let mut big: Vec<Solid> = vec![];
    let mut boxes = vec![];
    for s in out {
        let (lo, hi) = bounds(&s);
        let inside = |(l, h): &(_, _)| lo.cmpge(*l - 1e-3).all() && hi.cmple(*h + 1e-3).all();
        let mid = (lo + hi) * 0.5;
        let far = |(l, h): &(_, _)| mid.clamp(*l, *h).distance_squared(mid);
        let host = boxes.iter().position(inside).or_else(|| {
            let near = || (0..boxes.len()).min_by(|a, b| far(&boxes[*a]).total_cmp(&far(&boxes[*b])));
            if weigh(&s).0 > all * 5e-4 { None } else { near() }
        });
        match host {
            Some(k) => big[k].extend(s),
            None => {
                big.push(s);
                boxes.push((lo, hi));
            }
        }
    }
    big
}
