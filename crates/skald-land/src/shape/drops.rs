//! Einzelne Tropfen: Jeder läuft bergab, nimmt Erde mit, wo er schnell ist, und lässt sie liegen, wo er langsam wird.
//! Macht Rinnen an Hängen und Schuttfächer an ihrem Fuß. Läuft auf allen Kernen und kommt doch immer gleich heraus:
//! Gleichzeitig arbeitet nur, was sich nicht berühren kann.
use crate::{field::Field, noise};
use glam::Vec2;
use rayon::prelude::*;

/// Kante eines Blocks und wie weit ein Tropfen ihn verlassen kann, in Punkten
const BLOCK: usize = 64;
const REACH: usize = 32;
const STEPS: usize = 29;

pub struct Drops<'a> {
    /// Tropfen je Punkt des Rasters
    pub per_cell: f32,
    pub rock: f32,
    pub sea: f32,
    pub seed: u32,
    pub mask: Option<&'a Field>,
}
impl Drops<'_> {
    pub fn run(&self, f: &mut Field) {
        let rounds = (self.per_cell * 4.0).ceil() as usize;
        for round in 0..rounds {
            let share = self.per_cell / rounds as f32;
            let slip = [(0, 0), (32, 16), (16, 48), (48, 32)][round % 4];
            for color in 0..4 {
                let edge = BLOCK * 2;
                let first = (color % 2 * BLOCK + slip.0, color / 2 * BLOCK + slip.1);
                let starts: Vec<(isize, isize)> = (0..=f.n / edge + 1)
                    .flat_map(|j| (0..=f.n / edge + 1).map(move |i| (i, j)))
                    .map(|(i, j)| {
                        ((first.0 + i * edge) as isize - edge as isize, (first.1 + j * edge) as isize - edge as isize)
                    })
                    .filter(|(i, j)| {
                        *i + BLOCK as isize > 0 && *j + BLOCK as isize > 0 && *i < f.n as isize && *j < f.n as isize
                    })
                    .collect();
                let from: &Field = f;
                let made: Vec<_> = starts
                    .par_iter()
                    .map(|s| (*s, self.block(from, *s, share, (round * 4 + color) as u32)))
                    .collect();
                for ((x, y), v) in made {
                    write(f, x - REACH as isize, y - REACH as isize, &v);
                }
            }
        }
    }
    /// Ein Block mit seinem Rand, bearbeitet
    fn block(&self, f: &Field, (x0, y0): (isize, isize), share: f32, salt: u32) -> Vec<f32> {
        const W: usize = BLOCK + REACH * 2;
        let (ox, oy) = (x0 - REACH as isize, y0 - REACH as isize);
        let mut h: Vec<f32> =
            (0..W * W).map(|k| f.at(ox + (k % W) as isize, oy + (k / W) as isize)).collect();
        let mut dice = noise::hash(x0 as i32, y0 as i32, self.seed.wrapping_add(salt * 977));
        let count = (share * (BLOCK * BLOCK) as f32) as usize;
        for _ in 0..count {
            let p = Vec2::new(noise::next(&mut dice), noise::next(&mut dice)) * BLOCK as f32 + REACH as f32;
            let at = Vec2::new(ox as f32 + p.x, oy as f32 + p.y) * f.step + f.lo;
            let k = self.mask.map_or(1.0, |m| m.linear(at));
            if k > 0.02 && f.covers(at) {
                self.fall::<W>(&mut h, p, f.step, k);
            }
        }
        h
    }
    fn fall<const W: usize>(&self, h: &mut [f32], mut p: Vec2, step: f32, k: f32) {
        let (mut dir, mut speed, mut water, mut load) = (Vec2::ZERO, 1.0f32, 1.0f32, 0.0f32);
        let hard = 0.42 * (1.35 - self.rock.clamp(0.0, 1.0)) * k;
        for _ in 0..STEPS {
            let (y, g) = read::<W>(h, p);
            if y < self.sea {
                break;
            }
            dir = (dir * 0.12 - g * 0.88).normalize_or_zero();
            if dir == Vec2::ZERO {
                break;
            }
            let q = p + dir;
            if q.min_element() < 1.0 || q.max_element() >= W as f32 - 2.0 {
                break;
            }
            let drop = read::<W>(h, q).0 - y;
            // In Metern je Punkt gerechnet, damit es bei jedem Raster gleich aussieht
            let can = (-drop / step).max(0.012) * speed * water * step * 0.9;
            if drop > 0.0 || load > can {
                let give = if drop > 0.0 { drop.min(load) } else { (load - can) * 0.32 };
                load -= give;
                add::<W>(h, p, give);
            } else {
                let take = ((can - load) * hard).min(-drop);
                load += take;
                dig::<W>(h, p, take);
            }
            speed = (speed * speed - drop / step * 2.0).max(0.02).sqrt().min(4.0);
            water *= 0.975;
            p = q;
        }
        add::<W>(h, p, load);
    }
}
fn read<const W: usize>(h: &[f32], p: Vec2) -> (f32, Vec2) {
    let (i, j) = (p.x as usize, p.y as usize);
    let t = p - Vec2::new(i as f32, j as f32);
    let k = j * W + i;
    let (a, b, c, d) = (h[k], h[k + 1], h[k + W], h[k + W + 1]);
    let g = Vec2::new((b - a) * (1.0 - t.y) + (d - c) * t.y, (c - a) * (1.0 - t.x) + (d - b) * t.x);
    let y = (a * (1.0 - t.x) + b * t.x) * (1.0 - t.y) + (c * (1.0 - t.x) + d * t.x) * t.y;
    (y, g)
}
fn add<const W: usize>(h: &mut [f32], p: Vec2, v: f32) {
    let (i, j) = (p.x as usize, p.y as usize);
    let t = p - Vec2::new(i as f32, j as f32);
    let k = j * W + i;
    h[k] += v * (1.0 - t.x) * (1.0 - t.y);
    h[k + 1] += v * t.x * (1.0 - t.y);
    h[k + W] += v * (1.0 - t.x) * t.y;
    h[k + W + 1] += v * t.x * t.y;
}
/// Über neun Punkte verteilt graben, sonst entstehen Nadelstiche
fn dig<const W: usize>(h: &mut [f32], p: Vec2, v: f32) {
    let (i, j) = (p.x.round() as usize, p.y.round() as usize);
    const K: [f32; 9] = [0.05, 0.11, 0.05, 0.11, 0.36, 0.11, 0.05, 0.11, 0.05];
    for (n, k) in K.iter().enumerate() {
        h[(j + n / 3 - 1) * W + i + n % 3 - 1] -= v * k;
    }
}
fn write(f: &mut Field, x: isize, y: isize, v: &[f32]) {
    const W: usize = BLOCK + REACH * 2;
    let n = f.n as isize;
    for j in 0..W as isize {
        let y = y + j;
        if y < 0 || y >= n {
            continue;
        }
        let (a, b) = ((-x).max(0), (n - x).min(W as isize));
        if a < b {
            let to = (y * n + x + a) as usize;
            f.v[to..to + (b - a) as usize].copy_from_slice(&v[(j * W as isize + a) as usize..(j * W as isize + b) as usize]);
        }
    }
}
